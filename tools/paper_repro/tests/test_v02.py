import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
import paper_repro
import v02


class V02Tests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.case = ROOT / "examples" / "cases" / "tc2_stage" / "case.json"
        self.error_case = ROOT / "examples" / "cases" / "tc2_stage" / "case_cc_error.json"
        self.fixture = ROOT / "examples" / "tc2_stage.extraction.fixture.json"

    def start(self, case, name):
        task = self.root / name
        args = SimpleNamespace(
            case_config=str(case),
            runs_dir=str(self.root / "runs"),
            task_dir=str(task),
            confirmation=None,
            llm_provider="fixture",
            llm_fixture=str(self.fixture),
            llm_config=None,
            llm_timeout_s=30,
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            code = v02.start_case(args)
        self.assertEqual(code, 2)
        return task

    def fill_confirmation(self, task):
        template = task / "review" / "confirmation.template.json"
        data = json.loads(template.read_text(encoding="utf-8"))
        data["confirmer"] = "V0.2 TEST"
        data["confirmed_at"] = "2026-11-25T00:00:00+08:00"
        data["source"] = "v0.2 test fixture"
        for item in data["fields"].values():
            item["source"] = "v0.2 test fixture"
        for item in data["groups"].values():
            item["source"] = "v0.2 test fixture"
        path = task / "review" / "confirmation.json"
        path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        return path

    def test_case_start_creates_task_record_and_status(self):
        task = self.start(self.case, "normal")
        record = json.loads((task / "task_record.json").read_text(encoding="utf-8"))
        self.assertEqual(record["case_id"], "tc2_stage")
        self.assertEqual(record["current_stage"], "needs_review_or_confirmation")
        self.assertEqual(record["budgets"]["max_total_simulations"], 3)
        with redirect_stdout(io.StringIO()) as stream:
            self.assertEqual(v02.status_case(SimpleNamespace(task_dir=str(task))), 0)
        self.assertIn('"case_id": "tc2_stage"', stream.getvalue())

    def test_normal_case_continue_completes(self):
        task = self.start(self.case, "normal_continue")
        confirmation = self.fill_confirmation(task)
        with redirect_stdout(io.StringIO()):
            code = v02.continue_case(SimpleNamespace(task_dir=str(task), confirmation=str(confirmation), run_timeout_s=60))
        self.assertEqual(code, 0)
        record = json.loads((task / "task_record.json").read_text(encoding="utf-8"))
        self.assertEqual(record["status"], "completed")
        self.assertEqual(record["budget_usage"]["simulations"], 1)
        self.assertEqual(record["model"]["name"], "smic11mmrf_1233")

    def test_cc_error_diagnosis_records_checkpoint_and_repair(self):
        task = self.start(self.error_case, "error")
        confirmation = self.fill_confirmation(task)
        with redirect_stdout(io.StringIO()):
            code = v02.continue_case(SimpleNamespace(task_dir=str(task), confirmation=str(confirmation), run_timeout_s=60))
        self.assertEqual(code, 0)
        record = json.loads((task / "task_record.json").read_text(encoding="utf-8"))
        self.assertEqual(record["diagnosis"]["action"]["action"], "restore_confirmed_field")
        self.assertEqual(record["budget_usage"]["diagnosis_rounds"], 1)
        self.assertEqual(record["budget_usage"]["repair_attempts"], 1)
        self.assertTrue(record["checkpoints"])
        self.assertTrue((task / "diagnosis" / "error.json").is_file())
        self.assertTrue((task / "diagnosis" / "action.json").is_file())

    def test_missing_case_input_stops_before_execution(self):
        data = json.loads(self.case.read_text(encoding="utf-8"))
        data["evidence_package"] = "missing-evidence.json"
        path = self.root / "missing-case.json"
        path.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")
        with self.assertRaises(v02.CaseConfigError):
            v02.load_case_config(path)

    def test_real_llm_required_rejects_fixture_diagnosis(self):
        data = json.loads(self.error_case.read_text(encoding="utf-8"))
        data["diagnosis"]["real_llm_required"] = True
        data["diagnosis"]["provider"] = "fixture"
        path = self.root / "fixture-forbidden.json"
        path.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")
        with self.assertRaises(v02.CaseConfigError):
            v02.load_case_config(path)

    def test_second_case_config_is_independent(self):
        case_dir = self.root / "miller_second_case"
        case_dir.mkdir()
        for name in (
            "evidence.json",
            "base_spec.json",
            "measurement.json",
            "lab_config.json",
            "baseline.json",
            "build_miller_template.py",
        ):
            (case_dir / name).write_text("{}", encoding="utf-8")
        template_root = case_dir / "template"
        template_root.mkdir()

        config = {
            "schema_version": "1.0",
            "case_id": "miller_4_3_2",
            "evidence_package": "evidence.json",
            "base_spec": "base_spec.json",
            "measurement_definition": "measurement.json",
            "lab_config": "lab_config.json",
            "baseline": "baseline.json",
            "template_builder": {
                "path": "build_miller_template.py",
                "template_root": "template",
            },
            "budgets": {
                "max_diagnosis_rounds": 0,
                "max_repair_attempts": 0,
                "max_total_simulations": 1,
            },
        }
        path = case_dir / "case.json"
        path.write_text(json.dumps(config, ensure_ascii=False, indent=2), encoding="utf-8")

        case = v02.load_case_config(path)
        self.assertEqual(case["case_id"], "miller_4_3_2")
        self.assertTrue(case["_resolved"]["template_builder"].endswith("build_miller_template.py"))
        self.assertTrue(case["_resolved"]["baseline"].endswith("baseline.json"))
        self.assertNotEqual(
            case["_resolved"]["template_builder"],
            str(ROOT / "build_tc2_template.py"),
        )

    def test_diagnosis_rejects_unauthorized_field(self):
        spec = paper_repro.load_json(ROOT / "examples" / "tc2_stage.base_spec.json")
        spec["bias"]["Cc"] = {"value": "1.2p", "unit": "F", "confirmed": True}
        with self.assertRaises(v02.CaseConfigError):
            v02.apply_diagnosis_action(
                {"action": "restore_confirmed_field", "field": "bias.Rz", "value": "650", "unit": "ohm", "evidence_ids": ["M001"], "reason": "bad"},
                spec,
                ["bias.Cc"],
            )


if __name__ == "__main__":
    unittest.main()