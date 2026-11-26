import copy
import io
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
from contextlib import redirect_stdout
from types import SimpleNamespace
import unittest
from unittest.mock import patch

REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / 'tools/paper_repro'))
sys.path.insert(0, str(REPO / 'tools/stage_delivery'))
import paper_repro as core
import local_ai

CASE = REPO / 'tools/paper_repro/examples/cases/diode_load_cs_4_3_1'


class AiBoundaryTests(unittest.TestCase):
    def setUp(self):
        self.packet = core.load_json(CASE/'evidence.json')
        self.spec = core.load_json(CASE/'base_spec.json')
        self.index = core.validate_evidence_package(self.packet)

    def field(self, path='test_conditions.vdd_v', value=3.3, unit='V', ids=None):
        return {'path': path, 'value': value, 'unit': unit, 'evidence_ids': ['E003'] if ids is None else ids,
                'source_type': 'direct', 'status': 'extracted', 'note': '', 'conflicts': []}

    def extract(self, fields):
        return core.validate_extraction({'fields':fields}, self.packet, self.index, self.spec)

    def test_missing_fields_remain_review_and_unconfirmed(self):
        result = self.extract([])
        self.assertIn('dimensions.W0',result['missing'])
        candidate = core.build_candidate_spec(self.spec,result,self.packet)
        self.assertFalse(candidate['dimensions']['W0']['confirmed'])
        self.assertIsNone(candidate['dimensions']['W0'].get('value'))

    def test_wrong_unit_family_rejected(self):
        result=self.extract([self.field(unit='A')])
        self.assertTrue(result['invalid'])
        self.assertNotIn('test_conditions.vdd_v',result['fields'])

    def test_fabricated_evidence_id_rejected(self):
        result=self.extract([self.field(ids=['E999'])])
        self.assertTrue(result['invalid'])
        self.assertNotIn('test_conditions.vdd_v',result['fields'])

    def test_invented_dimension_citing_real_evidence_is_rejected(self):
        result=self.extract([self.field(path='dimensions.W0',value=2,unit='um')])
        self.assertTrue(result['invalid'])
        self.assertNotIn('dimensions.W0',result['fields'])
        candidate=core.build_candidate_spec(self.spec,result,self.packet)
        self.assertIsNone(candidate['dimensions']['W0'].get('value'))

    def test_invalid_json_stops_before_build_and_simulation(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary)
            response=root/'response.json';response.write_text('invalid JSON')
            args=SimpleNamespace(task_dir=str(root/'task'), runs_dir=str(root), evidence=str(CASE/'evidence.json'),
                spec_template=str(CASE/'base_spec.json'), llm_provider='fixture', llm_fixture=str(response),
                llm_config=None,llm_timeout_s=1)
            with patch.object(core,'run_builder',side_effect=AssertionError('must not build')) as build, redirect_stdout(io.StringIO()):
                code=core.extract_task(args)
            self.assertEqual(code,3)
            build.assert_not_called()
            state=core.load_json(root/'task/state.json')
            self.assertEqual(state['overall_status'],'failed')
            self.assertNotIn('simulation',state['stages'])

    def test_missing_local_config_records_no_attempt(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary)
            status=local_ai.validate_local(root/'output',root/'absent.json')
            self.assertEqual(status['status'],'BLOCKED')
            self.assertFalse(status['api_attempted'])
            self.assertFalse((root/'output/task').exists())

    def test_key_writer_private_and_refuses_overwrite(self):
        with tempfile.TemporaryDirectory() as temporary:
            path=Path(temporary)/'key'
            local_ai.private_write(path,'synthetic-test-only')
            self.assertEqual(path.stat().st_mode & 0o777,0o600)
            with self.assertRaises(FileExistsError):
                local_ai.private_write(path,'replacement')
