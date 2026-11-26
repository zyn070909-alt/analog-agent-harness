import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / 'summarize_runs.py'
spec = importlib.util.spec_from_file_location('summarize_runs', SCRIPT)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class RunSummaryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.task = self.root / 'task'
        self.task.mkdir()
        self.write('task_record.json', {'status': 'completed', 'stages': {'simulation': {'status': 'success', 'return_code': 0}}})
        self.write('run_result.json', {'status': 'ok', 'runner_return_code': 0})
        self.write('comparison.json', {'overall_pass': True, 'metrics': [{'metric': 'gain_db', 'status': 'PASS', 'candidate': 5}]})
        self.calls = [{'kind': 'simulation', 'provider': 'spectre', 'return_code': 0, 'success': True},
                      {'kind': 'llm', 'phase': 'extraction', 'provider': 'fixture', 'fixture_used': True, 'return_code': 0, 'success': True}]
        self.write('calls.json', self.calls)
        self.entry = {'case_id': 'diode_load_cs_4_3_1', 'path': str(self.task), 'recorded_commit': 'a'*40}

    def write(self, name, value):
        (self.task / name).write_text(json.dumps(value))

    def summary(self):
        return module.summarize(self.entry, 'a'*40, self.root)

    def test_fixture_regression_is_not_real_ai(self):
        row = self.summary()
        self.assertEqual(row['verdict'], 'PASS')
        self.assertFalse(row['real_ai_extraction_recorded'])

    def test_archive_does_not_count_as_current(self):
        self.entry['scope'] = 'archived'
        output = self.root / 'summary'
        result = module.write_reports({'expected_commit': 'a'*40, 'tasks': [self.entry]}, self.root/'manifest.json', output)
        self.assertEqual(result['tasks'][0]['verdict'], 'ARCHIVED_PASS')
        self.assertFalse(result['three_current_regressions_pass'])

    def test_missing_ledger_is_unverified(self):
        (self.task/'calls.json').unlink()
        self.assertEqual(self.summary()['verdict'], 'UNVERIFIED')

    def test_version_mismatch_is_unverified(self):
        self.entry['recorded_commit'] = 'b'*40
        self.assertEqual(self.summary()['verdict'], 'UNVERIFIED')

    def test_failed_comparison_is_fail(self):
        self.write('comparison.json', {'overall_pass': False, 'metrics': []})
        self.assertEqual(self.summary()['verdict'], 'FAIL')

    def test_five_metric_case_cannot_pass_on_one_metric(self):
        self.entry['case_id'] = 'tc2_stage'
        self.assertEqual(self.summary()['verdict'], 'UNVERIFIED')

    def test_failed_api_attempt_is_counted(self):
        self.calls.insert(0, {'kind': 'llm', 'phase': 'extraction', 'provider': 'openai_compatible', 'return_code': 1, 'success': False})
        self.write('calls.json', self.calls)
        self.assertEqual(self.summary()['failed_calls'], 1)
        self.assertEqual(self.summary()['llm_calls'], 2)

    def test_real_ai_flag_requires_successful_nonfixture_extraction(self):
        self.calls[1].update(provider='openai_compatible', fixture_used=False)
        self.write('calls.json', self.calls)
        self.assertTrue(self.summary()['real_ai_extraction_recorded'])

    def test_nonfinite_metric_cannot_pass(self):
        self.write('comparison.json', {'overall_pass': True, 'metrics': [{'metric': 'gain_db', 'status': 'PASS', 'candidate': float('nan')}]})
        self.assertEqual(self.summary()['verdict'], 'UNVERIFIED')
