import io
import json
import sys
import tempfile
import unittest
import unittest.mock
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
        validation = json.loads(
            (task / "diagnosis" / "validation_result.json").read_text(encoding="utf-8")
        )
        self.assertEqual(validation["decision"], "PASS")
        self.assertTrue(validation["after"]["readback_ok"])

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


    def _diagnosis_evidence_index(self):
        packet = paper_repro.load_json(ROOT / "examples" / "tc2_stage.evidence.json")
        return paper_repro.validate_evidence_package(packet)

    def _cc_action(self, evidence_ids):
        return {
            "action": "restore_confirmed_field",
            "field": "bias.Cc",
            "value": "1.2p",
            "unit": "F",
            "evidence_ids": evidence_ids,
            "reason": "test",
        }

    def test_forged_diagnosis_evidence_id_is_rejected(self):
        spec = paper_repro.load_json(ROOT / "examples" / "tc2_stage.base_spec.json")
        spec["bias"]["Cc"] = {"value": "1.2p", "unit": "F", "confirmed": True}
        with self.assertRaises(v02.CaseConfigError) as raised:
            v02.apply_diagnosis_action(
                self._cc_action(["FORGED"]),
                spec,
                ["bias.Cc"],
                self._diagnosis_evidence_index(),
            )
        self.assertIn("not found", str(raised.exception))

    def test_diagnosis_evidence_must_support_repaired_field(self):
        spec = paper_repro.load_json(ROOT / "examples" / "tc2_stage.base_spec.json")
        spec["bias"]["Cc"] = {"value": "1.2p", "unit": "F", "confirmed": True}
        with self.assertRaises(v02.CaseConfigError) as raised:
            v02.apply_diagnosis_action(
                self._cc_action(["E004"]),
                spec,
                ["bias.Cc"],
                self._diagnosis_evidence_index(),
            )
        self.assertIn("does not support", str(raised.exception))

    def test_diagnosis_requires_nonempty_evidence_ids(self):
        spec = paper_repro.load_json(ROOT / "examples" / "tc2_stage.base_spec.json")
        spec["bias"]["Cc"] = {"value": "1.2p", "unit": "F", "confirmed": True}
        with self.assertRaises(v02.CaseConfigError) as raised:
            v02.apply_diagnosis_action(
                self._cc_action([]),
                spec,
                ["bias.Cc"],
                self._diagnosis_evidence_index(),
            )
        self.assertIn("requires evidence_ids", str(raised.exception))

    def _budget_task(self, simulations, max_simulations):
        task = self.root / ("budget_%s_%s" % (simulations, max_simulations))
        task.mkdir()
        builder = task / "builder.py"
        lab = task / "lab_config.json"
        baseline = task / "baseline.json"
        confirmation = task / "review" / "confirmation.json"
        confirmation.parent.mkdir()
        for path in (builder, lab, baseline, confirmation):
            path.write_text("{}", encoding="utf-8")
        state = {
            "task_id": task.name,
            "task_record_version": "0.2",
            "case_id": "tc2_stage",
            "status": "needs_review",
            "current_stage": "needs_review_or_confirmation",
            "spec_version": "1.1",
            "model": {"name": "test", "corner": "tt", "confirmed": True},
            "builder": {"path": str(builder), "template_root": None, "case_config": "input/case_config.json"},
            "baseline": str(baseline),
            "budgets": {
                "max_diagnosis_rounds": 0,
                "max_repair_attempts": 0,
                "max_total_simulations": max_simulations,
            },
            "budget_usage": {
                "diagnosis_rounds": 0,
                "repair_attempts": 0,
                "simulations": simulations,
            },
            "checkpoints": [],
            "diagnosis": {},
            "stages": {},
            "overall_status": "needs_review",
            "stop_reason": "human_confirmation_required",
            "case": {
                "case_id": "tc2_stage",
                "builder": {"path": str(builder), "template_root": None},
                "lab_config": str(lab),
                "baseline": str(baseline),
                "budgets": {
                    "max_diagnosis_rounds": 0,
                    "max_repair_attempts": 0,
                    "max_total_simulations": max_simulations,
                },
                "diagnosis": {},
            },
        }
        (task / "state.json").write_text(json.dumps(state, ensure_ascii=False, indent=2), encoding="utf-8")
        args = SimpleNamespace(task_dir=str(task), confirmation=str(confirmation), run_timeout_s=60)
        return task, args

    def test_simulation_budget_exhausted_does_not_call_runner(self):
        task, args = self._budget_task(simulations=1, max_simulations=1)
        with unittest.mock.patch.object(v02.core, "continue_task") as continue_task:
            with redirect_stdout(io.StringIO()):
                code = v02.continue_case(args)
        self.assertEqual(code, 3)
        continue_task.assert_not_called()
        state = json.loads((task / "state.json").read_text(encoding="utf-8"))
        self.assertEqual(state["stop_reason"], "simulation_budget_exhausted")
        self.assertEqual(state["budget_usage"]["simulations"], 1)

    def test_failed_runner_call_is_counted(self):
        task, args = self._budget_task(simulations=0, max_simulations=2)

        def fake_continue(continue_args, post_build_hook=None):
            state = json.loads((task / "state.json").read_text(encoding="utf-8"))
            state["overall_status"] = "failed"
            state["stop_reason"] = "simulation_or_measurement_failed"
            state["stages"]["simulation"] = {"status": "failed"}
            (task / "state.json").write_text(
                json.dumps(state, ensure_ascii=False, indent=2), encoding="utf-8"
            )
            return 3

        with unittest.mock.patch.object(v02.core, "continue_task", side_effect=fake_continue):
            code = v02.continue_case(args)
        self.assertEqual(code, 3)
        state = json.loads((task / "state.json").read_text(encoding="utf-8"))
        self.assertEqual(state["budget_usage"]["simulations"], 1)


if __name__ == "__main__":
    unittest.main()