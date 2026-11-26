import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / 'prepare_lab.py'
import sys
sys.path.insert(0, str(SCRIPT.parent))
module_spec = importlib.util.spec_from_file_location('prepare_lab', SCRIPT)
module = importlib.util.module_from_spec(module_spec)
module_spec.loader.exec_module(module)


class PrepareLabTests(unittest.TestCase):
    def test_missing_paths_rejected_without_creating_output(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            config = root / 'paths.json'
            config.write_text(json.dumps({'output_dir': str(root / 'output')}))
            with self.assertRaises(ValueError):
                module.prepare(config, ['tc2_stage'])
            self.assertFalse((root / 'output').exists())

    def test_three_cases_prepared_without_running_tasks(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            def put(name, value):
                path = root / name
                path.write_text(json.dumps(value))
                return str(path)
            netlist = root / 'input.scs'
            netlist.write_text('// configuration preparation fixture only\n')
            net_hash = hashlib.sha256(netlist.read_bytes()).hexdigest()
            output = root / 'private-runs'
            config = {
                'output_dir': str(output),
                'llm_config': put('llm.json', {'endpoint': 'https://example.invalid/v1/chat/completions', 'model': 'fixture', 'api_key_env': 'UNSET_TEST_KEY'}),
                'tc2_lab_config': put('tc2.json', {'template_root': str(root)}),
                'tc2_baseline': put('baseline.json', {'metrics': {}}),
                'miller_lab_config': put('miller.json', {'template_root': str(root), 'netlist_filename': netlist.name, 'netlist_sha256': net_hash}),
                'cs_lab_config': put('cs.json', {'netlist_path': str(netlist), 'netlist_sha256': net_hash, 'slurm_node': 'test'}),
            }
            path = Path(put('paths.json', config))
            module.prepare(path, ['tc2_stage', 'miller_4_3_2', 'diode_load_cs_4_3_1'])
            self.assertFalse((output / 'tasks').exists())
            cs = json.loads((output / 'diode_load_cs_4_3_1.json').read_text())
            self.assertNotIn('review_only', cs)
            self.assertEqual(json.loads(Path(cs['measurement_definition']).read_text())['input_node'], 'net2')
            manifest = json.loads((output / 'input_manifest.json').read_text())
            self.assertEqual(manifest['execution_status'], 'NOT_RUN')
            self.assertIn('--llm-provider openai', (output / 'RUNBOOK.md').read_text())
            with self.assertRaises(ValueError):
                module.prepare(path, ['tc2_stage'])
