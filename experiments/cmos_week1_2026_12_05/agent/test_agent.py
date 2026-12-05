import json
from pathlib import Path
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
import agent


class AgentTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name)
        self.session = self.base / 'session'
        self.session.mkdir()
        self.executor = agent.Executor(self.base, self.session)

    def test_path_escape_and_symlink(self):
        with self.assertRaises(ValueError):
            self.executor.path('../outside')
        (self.base / 'link').symlink_to('/tmp')
        with self.assertRaises(ValueError):
            self.executor.path('link/secret')
        with self.assertRaises(ValueError):
            self.executor.execute({'tool': 'write_file', 'args': {'path': 'baseline', 'content': 'bad'}}, 1)

    def test_write_read_and_failed_command(self):
        self.executor.execute({'tool': 'write_file', 'args': {'path': 'session/a', 'content': 'a\nb\nc\n'}}, 1)
        result = self.executor.execute({'tool': 'read_file', 'args': {'path': 'session/a', 'start': 2, 'lines': 1}}, 2)
        self.assertEqual(result['text'], 'b\n')
        result = self.executor.execute({'tool': 'shell', 'args': {'command': 'exit 7'}}, 3)
        self.assertEqual(result['returncode'], 7)

    def test_timeout_kills_group(self):
        result = self.executor.execute({'tool': 'shell', 'args': {'command': 'sleep 10', 'timeout': 1}}, 1)
        self.assertTrue(result['timed_out'])
        self.assertNotEqual(result['returncode'], 0)

    def test_key_not_in_child_environment(self):
        import os
        from unittest.mock import patch
        with patch.dict(os.environ, {'EDA_API_KEY': 'test-secret'}):
            result = self.executor.execute({'tool': 'shell', 'args': {'command': 'test -z "${EDA_API_KEY:-}"'}}, 1)
        self.assertEqual(result['returncode'], 0)
        self.assertNotIn('test-secret', agent.redact('Bearer test-secret', 'test-secret'))

    def state(self):
        return {'steps': 0, 'status': 'running', 'messages': [{'role': 'user', 'content': 'test'}]}

    def test_malformed_then_tool_feedback_then_finish(self):
        replies = iter(['bad JSON', json.dumps({'type': 'tool', 'tool': 'shell', 'args': {'command': 'printf verified'}}),
                        json.dumps({'type': 'finish', 'summary': '已核验', 'evidence': []})])
        state = self.state()
        agent.loop(state, self.session / 'state.json', self.executor.execute, lambda _: next(replies), 5, 1)
        self.assertEqual(state['status'], 'model_finished')
        self.assertEqual(state['steps'], 1)
        self.assertIn('verified', state['messages'][-2]['content'])
        self.assertTrue((self.session / 'REPORT.md').exists())

    def test_resume_uses_saved_observation_without_reexecuting(self):
        state = self.state()
        state['pending'] = {'index': 1, 'action': {}}
        agent.atomic(self.session / 'result_001.json', {'returncode': 0, 'output': 'previous success'})
        def ask(messages):
            self.assertIn('previous success', messages[-1]['content'])
            return json.dumps({'type': 'finish', 'summary': '恢复完成'})
        agent.loop(state, self.session / 'state.json', lambda *_: self.fail('unexpected rerun'), ask, 1, 1)
        self.assertNotIn('pending', state)

    def test_interrupted_pending_and_budget(self):
        state = self.state()
        state['pending'] = {'index': 1, 'action': {}}
        def ask(messages):
            self.assertIn('interrupted', messages[-1]['content'])
            return json.dumps({'type': 'tool', 'tool': 'shell', 'args': {'command': 'true'}})
        agent.loop(state, self.session / 'state.json', self.executor.execute, ask, 1, 1)
        self.assertEqual(state['status'], 'budget_reached')

    def test_openai_compatible_http_request(self):
        captured = {}
        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                captured['path'] = self.path
                captured['auth'] = self.headers.get('Authorization')
                captured['body'] = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
                self.send_response(200)
                self.end_headers()
                self.wfile.write(json.dumps({'choices': [{'message': {'content': '{"type":"finish","summary":"done"}'}}]}).encode())
            def log_message(self, *_):
                pass
        server = HTTPServer(('127.0.0.1', 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            result = agent.request([{'role': 'user', 'content': 'test'}],
                'http://127.0.0.1:%d/v1' % server.server_port, 'deepseek-v4.1-flash-1017', 'test-key')
            self.assertEqual(agent.parse_action(result)['type'], 'finish')
            self.assertEqual(captured['path'], '/v1/chat/completions')
            self.assertEqual(captured['auth'], 'Bearer test-key')
            self.assertEqual(captured['body']['model'], 'deepseek-v4.1-flash-1017')
        finally:
            server.shutdown()
            server.server_close()

    def test_truncation_retries_without_executing_partial_action(self):
        state = self.state()
        calls = []
        def ask(messages):
            calls.append(1)
            if len(calls) == 1:
                raise RuntimeError('模型输出被截断；本次未执行工具')
            self.assertIn('2500', messages[-1]['content'])
            return json.dumps({'type': 'finish', 'summary': '短回答完成'})
        agent.loop(state, self.session / 'state.json', lambda *_: self.fail('partial execution'), ask, 3, 1)
        self.assertEqual(state['status'], 'model_finished')
        self.assertEqual(state['steps'], 0)

    def test_repeated_truncation_stops_with_state(self):
        state = self.state()
        def ask(_):
            raise RuntimeError('模型输出被截断；本次未执行工具')
        with self.assertRaisesRegex(RuntimeError, '连续3次'):
            agent.loop(state, self.session / 'state.json', lambda *_: self.fail('partial execution'), ask, 5, 1)
        saved = json.loads((self.session / 'state.json').read_text())
        self.assertEqual(saved['truncation_retries'], 3)

    def test_context_archives_history_and_keeps_original_task(self):
        state = self.state()
        state['messages'] = [{'role': 'system', 'content': 'policy'},
                             {'role': 'user', 'content': 'original design task'}]
        state['messages'] += [{'role': 'user', 'content': 'x' * 12000} for _ in range(10)]
        self.assertTrue(agent.compact_context(state, self.session / 'state.json'))
        self.assertEqual(state['messages'][1]['content'], 'original design task')
        self.assertTrue((self.session / 'context_archive_001.json').exists())
        self.assertLess(sum(len(m['content']) for m in state['messages']), 80000)

    def fake_virtuoso(self, fail=False):
        import sys
        fake = self.session / 'fake_virtuoso'
        fake.write_text('#!' + sys.executable + '\n' + '''import sys,re,json
from pathlib import Path
wrapper=Path(sys.argv[-1]).read_text()
assert 'errset(load(' in wrapper and 'exit()' in wrapper
'''+ ('print("*Error* simulated SKILL failure")\n' if fail else '''marker=re.search(r'outfile\\(("[^"\\n]+")\\)',wrapper).group(1)
Path(json.loads(marker)).write_text('loaded')
print('mock SKILL loaded')
'''))
        fake.chmod(0o700)
        script = self.session / 'candidate.il'
        script.write_text('; fake script for executor testing\n')
        return fake, script

    def test_virtuoso_tool_guard_and_marker(self):
        import os
        from unittest.mock import patch
        fake, script = self.fake_virtuoso()
        with patch.dict(os.environ, {'EDA_VIRTUOSO': str(fake)}):
            result = self.executor.execute({'tool': 'virtuoso', 'args': {'script': str(script)}}, 1)
        self.assertTrue(result['script_loaded'])
        self.assertTrue(result['execution_ok'])

    def test_virtuoso_exit_zero_without_load_marker_fails(self):
        import os
        from unittest.mock import patch
        fake, script = self.fake_virtuoso(fail=True)
        with patch.dict(os.environ, {'EDA_VIRTUOSO': str(fake)}):
            result = self.executor.execute({'tool': 'virtuoso', 'args': {'script': str(script)}}, 1)
        self.assertEqual(result['returncode'], 0)
        self.assertFalse(result['script_loaded'])

    def test_qualification_pairs_same_gds_and_top(self):
        d = {'mode': 'drc', 'receipt': {'execution_ok': True, 'gds_sha256': 'one', 'top': 'candidate'}}
        l = {'mode': 'lvs', 'receipt': {'execution_ok': True, 'verification': 'pass', 'gds_sha256': 'two', 'top': 'candidate'}}
        state = {'verified_observations': [{'tool': 'virtuoso', 'execution_ok': True}, d, l]}
        self.assertFalse(agent.qualification(state)['workflow_evidence_complete'])
        l['receipt']['gds_sha256'] = 'one'
        self.assertTrue(agent.qualification(state)['workflow_evidence_complete'])

    def test_premature_finish_cannot_claim_workflow_complete(self):
        state = self.state()
        state['require_verification'] = True
        agent.loop(state, self.session / 'state.json', lambda *_: self.fail('no tool requested'),
                   lambda _: json.dumps({'type': 'finish', 'summary': 'claimed success'}), 4, 1)
        self.assertEqual(state['status'], 'incomplete')
        self.assertFalse(state['qualification']['workflow_evidence_complete'])

    def test_verify_tool_runs_wrapper_and_reads_real_receipt_format(self):
        import os, sys
        from unittest.mock import patch
        for name in ['drc_local_t1bnqyve', 'lvs_inv_b8tdl2s8']:
            (self.base / name).mkdir()
        (self.base / 'drc_local_t1bnqyve/run.drc').write_text(
            'LAYOUT PATH "old.gds"\nLAYOUT PRIMARY "old"\n'
            'DRC RESULTS DATABASE "old.results" ASCII\nDRC SUMMARY REPORT "old.summary" REPLACE HIER\n')
        (self.base / 'lvs_inv_b8tdl2s8/run.lvs').write_text(
            'LAYOUT PATH "old.gds"\nLAYOUT PRIMARY "old"\nSOURCE PATH "old.cdl"\nSOURCE PRIMARY "old"\n')
        fake = self.session / 'fake_calibre'
        fake.write_text('#!' + sys.executable + '\n' + r'''import sys,re
from pathlib import Path
deck=Path(sys.argv[-1]).read_text()
if '-drc' in sys.argv:
    report=re.search(r'DRC SUMMARY REPORT\s+"([^"]+)"',deck).group(1)
    Path(report).write_text('TOTAL DRC Results Generated: 52 (52)\n')
else:
    report=re.search(r'LVS REPORT\s+"([^"]+)"',deck).group(1)
    Path(report).write_text('# CORRECT #\n')
''')
        fake.chmod(0o700)
        gds = self.session / 'candidate.gds'; gds.write_bytes(b'test fixture only')
        source = self.session / 'source.cdl'; source.write_text('.SUBCKT candidate IN OUT\n.ENDS\n')
        with patch.dict(os.environ, {'EDA_CALIBRE': str(fake)}):
            drc = self.executor.execute({'tool': 'verify', 'args': {
                'mode': 'drc', 'gds': str(gds), 'top': 'candidate'}}, 1)
            lvs = self.executor.execute({'tool': 'verify', 'args': {
                'mode': 'lvs', 'gds': str(gds), 'source': str(source), 'top': 'candidate'}}, 2)
        self.assertTrue(drc['receipt']['execution_ok'])
        self.assertEqual(drc['receipt']['verification'], 'fail')
        self.assertEqual(drc['receipt']['result_count'], 52)
        self.assertEqual(lvs['receipt']['verification'], 'pass')
        self.assertEqual(drc['receipt']['gds_sha256'], lvs['receipt']['gds_sha256'])


if __name__ == '__main__':
    unittest.main()
