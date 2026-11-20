"""Offline contract and two-round integration checks; no Spectre or API calls."""
import json
import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from contextlib import redirect_stdout

SOURCE = Path(__file__).resolve().parents[1]

FAKE_RUNNER = '''import json, os, pathlib, sys
p=pathlib.Path(__file__).resolve().parent
count_file=p/'count.txt'
count=int(count_file.read_text())+1 if count_file.exists() else 1
count_file.write_text(str(count))
if os.environ.get('FAIL_ON') == str(count):
 (p/'run_manifest.json').write_text(json.dumps({'status':'failed','steps':{'simulation':{'return_code':7}}}))
 sys.exit(7)
params=json.loads((p/'parameters.json').read_text())
metrics={'gain_db_1hz':110.0,'ugf_hz':float(count*1_000_000),'phase_at_ugf_deg':-110.0,'pm_deg':70.0,'irn_10hz_v_sqrt_hz':1e-6}
(p/'metrics.json').write_text(json.dumps({'design_variables':{'Ib':float(params['Ib'][:-1])*1e-6,'Cc':float(params['Cc'][:-1])*1e-12,'Rz':float(params['Rz'])},'metrics':metrics}))
(p/'run_manifest.json').write_text(json.dumps({'status':'success','result_freshness':{'status':'success'},'parameter_consistency':{'status':'success'},'steps':{name:{'status':'success','return_code':0} for name in ('update_params','simulation','extract_metrics')}}))
'''

class HarnessChecks(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root=Path(self.tmp.name)
        self.harness=self.root/'harness'
        shutil.copytree(SOURCE,self.harness,ignore=shutil.ignore_patterns('__pycache__','harness_runs','harness_state.json','llm_config.json'))
        self.circuit=self.root/'circuit-interface'
        self.circuit.mkdir()
        (self.circuit/'run_once.py').write_text(FAKE_RUNNER)
        (self.circuit/'parameters.json').write_text(json.dumps({'Ib':'1.2u','Cc':'3p','Rz':'650'}))
        self.config=json.loads((self.harness/'harness_config.json').read_text())
        self.config['optimizer']['trials_per_round']=1
        self.config['max_rounds']=2
        self.write_config()

    def write_config(self):
        (self.harness/'harness_config.json').write_text(json.dumps(self.config))

    def command(self,*args,env=None):
        return subprocess.run([sys.executable,*map(str,args)],cwd=self.harness,capture_output=True,text=True,env=env)

    def adapter(self,raw):
        path=self.root/'response.txt'; path.write_text(raw)
        return self.command(self.harness/'llm_adapter.py','--response-file',path,
                            '--input',self.harness/'harness_input.json',
                            '--output',self.harness/'llm_test_output.json')

    def test_llm_validation_scenarios(self):
        self.assertEqual(self.adapter('{"action":"stop"}').returncode,0)
        self.assertEqual(self.adapter('{"action":"optimize","parameters":{"Ib":"1.2u","Cc":"3p","Rz":"650"}}').returncode,0)
        for bad in ('not json','', '{"action":"optimize"}', '{"action":"wait"}', '{"action":"stop","parameters":{}}'):
            self.assertNotEqual(self.adapter(bad).returncode,0,bad)
            self.assertFalse((self.harness/'llm_test_output.json').exists())
        llm_cfg=self.harness/'llm_config.json'
        llm_cfg.write_text(json.dumps({'provider':'openai_compatible','endpoint':'https://example.com/v1/chat/completions','model':'test','api_key_env':'UNSET_TEST_KEY'}))
        r=self.command(self.harness/'llm_adapter.py','--config',llm_cfg)
        self.assertNotEqual(r.returncode,0)
        self.assertIn('缺少 API key',r.stderr)

    def test_deepseek_request_contract(self):
        sys.path.insert(0,str(SOURCE))
        try:
            import llm_adapter
            config=json.loads((SOURCE/'llm_config.example.json').read_text())
            captured={}
            class FakeResponse:
                def __enter__(self): return self
                def __exit__(self,*args): pass
                def read(self): return b'{"choices":[{"message":{"content":"{\\"action\\":\\"stop\\"}"}}]}'
            def fake_open(request,timeout):
                captured.update(json.loads(request.data),timeout=timeout)
                return FakeResponse()
            with patch.dict(os.environ,{'DEEPSEEK_API_KEY':'test-only-placeholder'}), patch.object(llm_adapter.urllib.request,'urlopen',fake_open):
                response=llm_adapter.call_llm('Return JSON',config,1)
            self.assertEqual(json.loads(response)['action'],'stop')
            self.assertEqual(captured['model'],'deepseek-flash')
            self.assertEqual(captured['response_format'],{'type':'json_object'})
            self.assertEqual(captured['thinking'],{'type':'disabled'})
        finally:
            sys.path.remove(str(SOURCE))

    def test_interactive_key_is_only_passed_to_child_process(self):
        sys.path.insert(0,str(SOURCE))
        try:
            import verify_ai
            class Completed:
                returncode=0
            with patch.dict(os.environ,{'DEEPSEEK_API_KEY':''}), \
                 patch.object(verify_ai.getpass,'getpass',return_value='test-only-placeholder'), \
                 patch.object(verify_ai.subprocess,'run',return_value=Completed()) as run:
                with redirect_stdout(io.StringIO()):
                    self.assertEqual(verify_ai.main(),0)
            self.assertEqual(run.call_args.kwargs['env']['DEEPSEEK_API_KEY'],'test-only-placeholder')
            self.assertFalse((SOURCE/'llm_config.json').exists())
        finally:
            sys.path.remove(str(SOURCE))

    def test_two_rounds_use_fresh_metrics(self):
        actions=[{'action':'optimize','parameters':{'Ib':'1.2u','Cc':'3p','Rz':'650'}},
                 {'action':'optimize','parameters':{'Ib':'1.3u','Cc':'3p','Rz':'650'}}]
        (self.harness/'llm_config.json').write_text(json.dumps({'provider':'mock_sequence','responses':actions}))
        r=self.command(self.harness/'harness_controller.py')
        self.assertEqual(r.returncode,0,r.stderr)
        runs=self.harness/'harness_runs'
        first=json.loads((runs/'round_0001/round.json').read_text())
        second_input=json.loads((runs/'round_0002/harness_input.json').read_text())
        second=json.loads((runs/'round_0002/round.json').read_text())
        state=json.loads((self.harness/'harness_state.json').read_text())
        self.assertEqual(second_input['current_metrics'],first['metrics'])
        self.assertEqual(second['metrics']['ugf_hz'],2_000_000)
        self.assertEqual(state['stop_reason'],'max_rounds')
        self.assertEqual((self.circuit/'count.txt').read_text(),'2')
        self.assertEqual(len(state['history']),2)

    def test_stop_and_invalid_action(self):
        action=self.root/'action.json'; action.write_text('{"action":"stop"}')
        r=self.command(self.harness/'harness_controller.py','--action-file',action)
        self.assertEqual(r.returncode,0,r.stderr)
        state=json.loads((self.harness/'harness_state.json').read_text())
        self.assertEqual(state['stop_reason'],'llm_stop')
        self.assertFalse((self.circuit/'count.txt').exists())
        (self.harness/'harness_state.json').unlink()
        shutil.rmtree(self.harness/'harness_runs')
        action.write_text('{"action":"bad"}')
        r=self.command(self.harness/'harness_controller.py','--action-file',action)
        self.assertNotEqual(r.returncode,0)
        record=json.loads((self.harness/'harness_runs/round_0001/round.json').read_text())
        self.assertEqual(record['status'],'failed')

    def test_llm_stop_and_second_trial_failure(self):
        (self.harness/'llm_config.json').write_text(json.dumps({'provider':'mock_sequence','responses':[{'action':'stop','reason':'done'}]}))
        r=self.command(self.harness/'harness_controller.py')
        self.assertEqual(r.returncode,0,r.stderr)
        state=json.loads((self.harness/'harness_state.json').read_text())
        self.assertEqual(state['stop_reason'],'llm_stop')
        self.assertFalse((self.circuit/'count.txt').exists())
        (self.harness/'harness_state.json').unlink()
        shutil.rmtree(self.harness/'harness_runs')
        self.config['optimizer']['trials_per_round']=2
        self.config['max_rounds']=1
        self.write_config()
        (self.harness/'llm_config.json').write_text(json.dumps({'provider':'mock_sequence','responses':[{'action':'optimize','parameters':{'Ib':'1.2u','Cc':'3p','Rz':'650'}}]}))
        env=os.environ.copy(); env['FAIL_ON']='2'
        r=self.command(self.harness/'harness_controller.py',env=env)
        self.assertNotEqual(r.returncode,0)
        state=json.loads((self.harness/'harness_state.json').read_text())
        self.assertIsNone(state['current_metrics'])
        self.assertEqual(state['history'][0]['status'],'failed')

    def test_failed_run_does_not_reuse_metrics(self):
        actions=[{'action':'optimize','parameters':{'Ib':'1.2u','Cc':'3p','Rz':'650'}},
                 {'action':'optimize','parameters':{'Ib':'1.3u','Cc':'3p','Rz':'650'}}]
        (self.harness/'llm_config.json').write_text(json.dumps({'provider':'mock_sequence','responses':actions}))
        env=os.environ.copy(); env['FAIL_ON']='2'
        r=self.command(self.harness/'harness_controller.py',env=env)
        self.assertNotEqual(r.returncode,0)
        state=json.loads((self.harness/'harness_state.json').read_text())
        self.assertEqual(state['current_metrics']['ugf_hz'],1_000_000)
        self.assertEqual(state['history'][1]['status'],'failed')
        self.assertFalse((self.circuit/'metrics.json').exists())
        self.assertTrue((self.harness/'harness_runs/round_0002/round.json').exists())

    def test_consecutive_failure_stop(self):
        action={'action':'optimize','parameters':{'Ib':'1.2u','Cc':'3p','Rz':'650'}}
        (self.harness/'llm_config.json').write_text(json.dumps({'provider':'mock_sequence','responses':[action,action]}))
        env=os.environ.copy(); env['FAIL_ON']='1'
        # Make every fake call fail by replacing the runner's condition.
        runner=self.circuit/'run_once.py'; runner.write_text(runner.read_text().replace("os.environ.get('FAIL_ON') == str(count)","bool(os.environ.get('FAIL_ON'))"))
        r=self.command(self.harness/'harness_controller.py',env=env)
        self.assertNotEqual(r.returncode,0)
        state=json.loads((self.harness/'harness_state.json').read_text())
        self.assertEqual(state['stop_reason'],'consecutive_failures')
        self.assertEqual(state['completed_rounds'],2)

    def test_selected_candidate_is_materialized_when_not_last(self):
        self.config['optimizer']['trials_per_round'] = 2
        self.config['max_rounds'] = 1
        self.write_config()

        runner = self.circuit / 'run_once.py'
        fake = FAKE_RUNNER.replace(
            "'ugf_hz':float(count*1_000_000)",
            "'ugf_hz':float((3-count)*1_000_000)",
        )
        fake = fake.replace(
            "'status':'success','result_freshness'",
            "'status':'success','trial':count,'result_freshness'",
        )
        fake = fake.replace(
            "count_file.write_text(str(count))",
            "count_file.write_text(str(count))\n"
            "(p/'netlist').mkdir(exist_ok=True)\n"
            "(p/'psf_python').mkdir(exist_ok=True)\n"
            "(p/'netlist'/'input.scs').write_text('count='+str(count))\n"
            "(p/'psf_python'/'trial.txt').write_text(str(count))",
        )
        runner.write_text(fake, encoding='utf-8')

        action = self.root / 'action.json'
        action.write_text(json.dumps({
            'action': 'optimize',
            'parameters': {'Ib': '1.2u', 'Cc': '3p', 'Rz': '650'},
        }), encoding='utf-8')

        round_dir = self.root / 'round_0001'
        r = self.command(
            self.harness / 'optimizer.py',
            '--action', action,
            '--config', self.harness / 'harness_config.json',
            '--round-dir', round_dir,
            '--circuit-dir', self.circuit,
        )
        self.assertEqual(r.returncode, 0, r.stderr)

        result = json.loads((round_dir / 'optimizer_result.json').read_text())
        root_metrics = json.loads((self.circuit / 'metrics.json').read_text())
        root_manifest = json.loads((self.circuit / 'run_manifest.json').read_text())
        root_parameters = json.loads((self.circuit / 'parameters.json').read_text())
        last_metrics = json.loads((round_dir / 'trial_002' / 'metrics.json').read_text())

        self.assertEqual(result['selected_trial'], 1)
        self.assertEqual(root_metrics['metrics']['ugf_hz'], 2_000_000)
        self.assertEqual(root_manifest['trial'], 1)
        self.assertEqual(root_parameters['Ib'], '1.2u')
        root_netlist = (self.circuit / 'netlist' / 'input.scs').read_text()
        root_psf = (self.circuit / 'psf_python' / 'trial.txt').read_text()
        last_netlist = (round_dir / 'trial_002' / 'netlist' / 'input.scs').read_text()
        last_psf = (round_dir / 'trial_002' / 'psf_python' / 'trial.txt').read_text()

        self.assertEqual(root_netlist, 'count=1')
        self.assertEqual(root_psf, '1')
        self.assertEqual(last_netlist, 'count=2')
        self.assertEqual(last_psf, '2')
        self.assertEqual(last_metrics['metrics']['ugf_hz'], 1_000_000)


if __name__ == '__main__':
    unittest.main()
