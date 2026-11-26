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
import experiment_support
import closed_loop_eval
import paper_repro
import v02


class V03ExperimentTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)

    def make_model_fixture(self, workdir=None):
        model_root = self.root / "pdk"
        model_root.mkdir()
        model_file = model_root / "models" / "spectre" / "smic11mmrf_1233.lib"
        model_file.parent.mkdir(parents=True)
        model_file.write_text("// model\n", encoding="utf-8")
        workdir = Path(workdir) if workdir is not None else self.root
        netlist = workdir / "netlist" / "input.scs"
        netlist.parent.mkdir(parents=True)
        netlist.write_text(
            'include "%s" section=tt\n' % model_file,
            encoding="utf-8",
        )
        lab = {
            "model_root": str(model_root),
            "model_library": "smic11mmrf_1233",
            "corner_section": "tt",
            "allowed_model_paths": [
                {"id": "smic110_tt_models", "path": str(model_file)},
            ],
        }
        lab_path = self.root / "lab_config.json"
        lab_path.write_text(json.dumps(lab, indent=2), encoding="utf-8")
        return netlist, lab, lab_path

    def test_model_reference_validation_injection_and_repair(self):
        netlist, lab, _ = self.make_model_fixture()
        valid = experiment_support.validate_model_references(netlist, lab)
        self.assertEqual(valid["status"], "PASS")
        fault = experiment_support.inject_model_path_fault(
            netlist, lab, "/invalid/model.lib"
        )
        self.assertEqual(fault["validation"]["status"], "FAIL")
        repaired = experiment_support.repair_model_reference(
            netlist, lab, "smic110_tt_models"
        )
        self.assertEqual(repaired["validation"]["status"], "PASS")
        self.assertEqual(
            experiment_support.validate_model_references(netlist, lab)["status"],
            "PASS",
        )

    def test_model_reference_action_rejects_unlisted_path_id(self):
        with self.assertRaises(v02.CaseConfigError) as raised:
            v02.apply_diagnosis_action(
                {"action": "restore_model_reference", "path_id": "guess"},
                {},
                [],
                allowed_model_paths=[{"id": "legal", "path": "/tmp/model.lib"}],
            )
        self.assertIn("not allowed", str(raised.exception))

    def test_model_fault_fail_closed_stops_before_llm_and_simulation(self):
        netlist, lab, lab_path = self.make_model_fixture()
        workdir = netlist.parent.parent
        task = self.root / "task_fail_closed"
        task.mkdir()
        confirmed = task / "confirmed_spec.json"
        confirmed.write_text("{}", encoding="utf-8")
        state = {
            "task_record_version": "0.2",
            "overall_status": "needs_review",
            "status": "needs_review",
            "stages": {},
            "budget_usage": {
                "diagnosis_rounds": 0,
                "repair_attempts": 0,
                "simulations": 0,
                "llm_calls": 0,
            },
        }
        case = {
            "_resolved": {"lab_config": str(lab_path)},
            "budgets": {
                "max_diagnosis_rounds": 1,
                "max_repair_attempts": 1,
                "max_total_simulations": 1,
                "max_llm_calls": 2,
            },
            "diagnosis": {
                "mode": "fail_closed",
                "provider": "fixture",
                "fault_injection": {
                    "kind": "model_reference_path",
                    "file": "netlist/input.scs",
                    "invalid_path": "/invalid/model.lib",
                },
            },
        }
        hook = v02._build_diagnosis_hook(case)
        with self.assertRaises(v02.CaseConfigError):
            hook(task, state, confirmed, {"workdir": str(workdir)})
        self.assertEqual(
            state["stop_reason"],
            "pre_simulation_validation_failed:model_reference_path",
        )
        self.assertEqual(experiment_support.summarize_calls(task)["llm"]["total"], 0)

    def test_model_fault_repair_uses_allowlist_and_records_call(self):
        workdir = self.root / "build" / "task"
        netlist, lab, lab_path = self.make_model_fixture(workdir=workdir)
        task = self.root / "task_repair"
        task.mkdir()
        confirmed = task / "confirmed_spec.json"
        confirmed.write_text("{}", encoding="utf-8")
        response = task / "response.json"
        response.write_text(
            json.dumps({
                "action": "restore_model_reference",
                "path_id": "smic110_tt_models",
                "evidence_ids": [],
                "reason": "allowlisted path",
            }),
            encoding="utf-8",
        )
        state = {
            "task_record_version": "0.2",
            "overall_status": "running",
            "status": "running",
            "stages": {},
            "budget_usage": {
                "diagnosis_rounds": 0,
                "repair_attempts": 0,
                "simulations": 0,
                "llm_calls": 0,
            },
        }
        case = {
            "_resolved": {
                "lab_config": str(lab_path),
                "diagnosis_response_file": str(response),
            },
            "budgets": {
                "max_diagnosis_rounds": 1,
                "max_repair_attempts": 1,
                "max_total_simulations": 1,
                "max_llm_calls": 2,
            },
            "diagnosis": {
                "mode": "repair_enabled",
                "provider": "fixture",
                "fault_injection": {
                    "kind": "model_reference_path",
                    "file": "netlist/input.scs",
                    "invalid_path": "/invalid/model.lib",
                },
            },
        }
        hook = v02._build_diagnosis_hook(case)
        action = hook(task, state, confirmed, {"workdir": str(workdir)})
        self.assertEqual(action["action"], "restore_model_reference")
        self.assertEqual(
            experiment_support.validate_model_references(netlist, lab)["status"],
            "PASS",
        )
        calls = experiment_support.summarize_calls(task)
        self.assertEqual(calls["llm"]["total"], 1)
        self.assertEqual(calls["llm"]["success"], 1)
        self.assertEqual(state["budget_usage"]["diagnosis_rounds"], 1)
        self.assertEqual(state["budget_usage"]["repair_attempts"], 1)

    def test_failed_diagnosis_call_is_recorded_with_return_code(self):
        task = self.root / "failed_call"
        task.mkdir()
        config = task / "llm_config.json"
        config.write_text("{}", encoding="utf-8")
        case = {
            "_resolved": {"diagnosis_llm_config": str(config)},
            "diagnosis": {"provider": "openai", "timeout_s": 1},
        }
        with unittest.mock.patch.object(
            v02.core,
            "openai_content",
            side_effect=paper_repro.PipelineError("HTTP failed", return_code=503),
        ):
            with self.assertRaises(v02.CaseConfigError):
                v02._run_diagnosis_llm("prompt", task, case)
        calls = experiment_support.read_calls(task)
        self.assertEqual(len(calls), 1)
        self.assertFalse(calls[0]["success"])
        self.assertEqual(calls[0]["return_code"], 503)

    def test_fixture_extraction_call_is_recorded(self):
        case = ROOT / "examples" / "cases" / "tc2_stage" / "case.json"
        fixture = ROOT / "examples" / "tc2_stage.extraction.fixture.json"
        task = self.root / "ledger_start"
        args = SimpleNamespace(
            case_config=str(case),
            runs_dir=str(self.root / "runs"),
            task_dir=str(task),
            confirmation=None,
            llm_provider="fixture",
            llm_fixture=str(fixture),
            llm_config=None,
            llm_timeout_s=30,
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            self.assertEqual(v02.start_case(args), 2)
        calls = experiment_support.summarize_calls(task)
        self.assertEqual(calls["llm"]["total"], 1)
        self.assertEqual(calls["llm"]["fixture"], 1)
        record = json.loads((task / "task_record.json").read_text(encoding="utf-8"))
        self.assertEqual(record["budget_usage"]["llm_calls"], 1)


    def test_cc_fail_closed_stops_before_simulation(self):
        source_case = ROOT / "examples" / "cases" / "tc2_stage" / "case_cc_error.json"
        data = json.loads(source_case.read_text(encoding="utf-8"))
        case_dir = ROOT / "examples" / "cases" / "tc2_stage"
        data["evidence_package"] = str((ROOT / "examples" / "tc2_stage.evidence.json").resolve())
        data["base_spec"] = str((ROOT / "examples" / "tc2_stage.base_spec.json").resolve())
        data["measurement_definition"] = str((case_dir / "measurement.json").resolve())
        data["lab_config"] = str((ROOT / "vm" / "lab_config.vm.example.json").resolve())
        data["baseline"] = str((ROOT.parents[1] / "tools" / "repro" / "examples" / "metrics_baseline.json").resolve())
        data["template_builder"] = {"path": str((ROOT / "examples" / "mock_template_builder.py").resolve())}
        data["diagnosis"]["mode"] = "fail_closed"
        data["budgets"]["max_llm_calls"] = 2
        case_path = self.root / "cc_fail_closed.json"
        case_path.write_text(json.dumps(data, indent=2), encoding="utf-8")
        task = self.root / "cc_fail_closed_task"
        fixture = ROOT / "examples" / "tc2_stage.extraction.fixture.json"
        start_args = SimpleNamespace(
            case_config=str(case_path),
            runs_dir=str(self.root / "runs"),
            task_dir=str(task),
            confirmation=None,
            llm_provider="fixture",
            llm_fixture=str(fixture),
            llm_config=None,
            llm_timeout_s=30,
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            self.assertEqual(v02.start_case(start_args), 2)
        template = task / "review" / "confirmation.template.json"
        confirmation = json.loads(template.read_text(encoding="utf-8"))
        confirmation["confirmer"] = "TEST"
        confirmation["confirmed_at"] = "2026-11-26T00:00:00+08:00"
        confirmation["source"] = "test"
        for item in confirmation["fields"].values():
            item["source"] = "test"
        for item in confirmation["groups"].values():
            item["source"] = "test"
        confirmation_path = task / "review" / "confirmation.json"
        confirmation_path.write_text(json.dumps(confirmation, indent=2), encoding="utf-8")
        with redirect_stdout(io.StringIO()):
            code = v02.continue_case(SimpleNamespace(
                task_dir=str(task),
                confirmation=str(confirmation_path),
                run_timeout_s=60,
            ))
        self.assertEqual(code, 2)
        record = json.loads((task / "task_record.json").read_text(encoding="utf-8"))
        self.assertEqual(record["status"], "needs_review")
        self.assertEqual(
            record["stop_reason"],
            "pre_simulation_validation_failed:parameter_value",
        )
        calls = experiment_support.summarize_calls(task)
        self.assertEqual(calls["llm"]["total"], 1)
        self.assertEqual(calls["simulation"]["total"], 0)


    def test_closed_loop_prepare_creates_six_paired_configs(self):
        model_file = self.root / "pdk" / "smic11mmrf_1233.lib"
        model_file.parent.mkdir()
        model_file.write_text("// model\n", encoding="utf-8")
        template_root = self.root / "template"
        (template_root / "netlist").mkdir(parents=True)
        (template_root / "netlist" / "input.scs").write_text(
            'include "%s" section=tt\n' % model_file,
            encoding="utf-8",
        )
        lab = {
            "template_root": str(template_root),
            "model_root": str(model_file.parent),
            "model_library": "smic11mmrf_1233",
            "corner_section": "tt",
            "allowed_model_paths": [{"id": "legal", "path": str(model_file)}],
        }
        lab_path = self.root / "lab.json"
        lab_path.write_text(json.dumps(lab), encoding="utf-8")
        fixture = ROOT / "examples" / "tc2_stage.extraction.fixture.json"
        args = SimpleNamespace(
            repo_root=str(ROOT.parents[1]),
            runs_dir=str(self.root / "runs"),
            lab_config=str(lab_path),
            llm_provider="fixture",
            llm_config=None,
            llm_fixture=str(fixture),
            evidence=None,
            base_spec=None,
            measurement=None,
            baseline=str((ROOT.parents[1] / "tools" / "repro" / "examples" / "metrics_baseline.json").resolve()),
            builder=str((ROOT / "examples" / "mock_template_builder.py").resolve()),
            llm_timeout_s=30,
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            self.assertEqual(closed_loop_eval.command_prepare(args), 0)
        manifest = json.loads((self.root / "runs" / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual(len(manifest["tasks"]), 6)
        pairs = {(item["scenario"], item["mode"]) for item in manifest["tasks"]}
        self.assertEqual(
            pairs,
            {(scenario, mode) for scenario in closed_loop_eval.SCENARIOS for mode in closed_loop_eval.MODES},
        )
        self.assertEqual(manifest["resolved_model_path_ids"], ["legal"])


    def test_closed_loop_report_and_sanitized_export(self):
        runs = self.root / "runs"
        tasks_root = runs / "tasks"
        tasks_root.mkdir(parents=True)
        manifest = {
            "runs_dir": str(runs),
            "tasks": [],
            "input_hashes": {},
        }
        for scenario in closed_loop_eval.SCENARIOS:
            for mode in closed_loop_eval.MODES:
                pair_id = "%s__%s" % (scenario, mode)
                task = tasks_root / pair_id
                task.mkdir()
                completed = scenario == "normal" or mode == "repair_enabled"
                record = {
                    "created_at": "2026-11-26T00:00:00+00:00",
                    "updated_at": "2026-11-26T00:00:10+00:00",
                    "inputs": {"evidence": {"sha256": "same"}},
                    "status": "completed" if completed else "needs_review",
                    "overall_status": "completed" if completed else "needs_review",
                    "stop_reason": "completed" if completed else "pre_simulation_validation_failed:test",
                    "diagnosis": {},
                }
                (task / "task_record.json").write_text(json.dumps(record), encoding="utf-8")
                calls = [{
                    "seq": 1,
                    "kind": "llm",
                    "phase": "extraction",
                    "provider": "openai_compatible",
                    "return_code": 0,
                    "success": True,
                    "fixture_used": False,
                }]
                if scenario != "normal" and mode == "repair_enabled":
                    calls.append({
                        "seq": 2,
                        "kind": "llm",
                        "phase": "diagnosis",
                        "provider": "openai_compatible",
                        "return_code": 0,
                        "success": True,
                        "fixture_used": False,
                    })
                if completed:
                    calls.append({
                        "seq": len(calls) + 1,
                        "kind": "simulation",
                        "phase": "simulation",
                        "provider": "spectre",
                        "return_code": 0,
                        "success": True,
                        "fixture_used": False,
                    })
                    comparison = {
                        "overall_pass": True,
                        "metrics": [{
                            "metric": "gain_db",
                            "status": "PASS",
                            "rel_error": 0.001,
                        }],
                    }
                    (task / "output").mkdir()
                    (task / "output" / "comparison.json").write_text(
                        json.dumps(comparison), encoding="utf-8"
                    )
                (task / "calls.jsonl").write_text(
                    "\n".join(json.dumps(item) for item in calls) + "\n",
                    encoding="utf-8",
                )
                manifest["tasks"].append({
                    "pair_id": pair_id,
                    "scenario": scenario,
                    "mode": mode,
                    "task_dir": str(task),
                    "human_interventions": 0,
                    "setup_confirmations": 1,
                })
        (runs / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")
        export_dir = self.root / "export"
        with redirect_stdout(io.StringIO()) as stream:
            code = closed_loop_eval.command_report(SimpleNamespace(
                runs_dir=str(runs), export_dir=str(export_dir)
            ))
        self.assertEqual(code, 0, stream.getvalue())
        checks = json.loads((runs / "checks.json").read_text(encoding="utf-8"))
        self.assertTrue(all(checks.values()))
        self.assertTrue((runs / "RESULTS.md").is_file())
        self.assertTrue((export_dir / "SHA256SUMS.txt").is_file())
        self.assertTrue((export_dir / "tasks" / "normal__fail_closed" / "calls.json").is_file())


    def test_lab_template_supplies_the_unique_model_path(self):
        netlist, lab, _ = self.make_model_fixture()
        lab.pop("allowed_model_paths")
        lab["template_root"] = str(netlist.parent.parent)
        lab_path = self.root / "lab_derived.json"
        lab_path.write_text(json.dumps(lab), encoding="utf-8")
        loaded = experiment_support.load_lab_config({
            "_resolved": {"lab_config": str(lab_path)},
        })
        allowed = experiment_support.allowed_model_paths(loaded)
        self.assertEqual(len(allowed), 1)
        self.assertEqual(allowed[0]["source"], "lab_template")


    def test_failed_diagnosis_attempt_consumes_budget(self):
        workdir = self.root / "build" / "task"
        netlist, lab, lab_path = self.make_model_fixture(workdir=workdir)
        task = self.root / "failed_budget_task"
        task.mkdir()
        confirmed = task / "confirmed_spec.json"
        confirmed.write_text("{}", encoding="utf-8")
        llm_config = task / "llm_config.json"
        llm_config.write_text("{}", encoding="utf-8")
        state = {
            "task_record_version": "0.2",
            "overall_status": "running",
            "status": "running",
            "stages": {},
            "budget_usage": {
                "diagnosis_rounds": 0,
                "repair_attempts": 0,
                "simulations": 0,
                "llm_calls": 0,
            },
        }
        case = {
            "_resolved": {
                "lab_config": str(lab_path),
                "diagnosis_llm_config": str(llm_config),
            },
            "budgets": {
                "max_diagnosis_rounds": 1,
                "max_repair_attempts": 1,
                "max_total_simulations": 1,
                "max_llm_calls": 2,
            },
            "diagnosis": {
                "mode": "repair_enabled",
                "provider": "openai",
                "timeout_s": 1,
                "fault_injection": {
                    "kind": "model_reference_path",
                    "file": "netlist/input.scs",
                    "invalid_path": "/invalid/model.lib",
                },
            },
        }
        hook = v02._build_diagnosis_hook(case)
        with unittest.mock.patch.object(
            v02.core,
            "openai_content",
            side_effect=paper_repro.PipelineError("HTTP failed", return_code=503),
        ):
            with self.assertRaises(v02.CaseConfigError):
                hook(task, state, confirmed, {"workdir": str(workdir)})
        self.assertEqual(state["budget_usage"]["llm_calls"], 1)
        self.assertEqual(state["budget_usage"]["diagnosis_rounds"], 1)
        self.assertEqual(state["budget_usage"]["repair_attempts"], 0)
        calls = experiment_support.summarize_calls(task)
        self.assertEqual(calls["llm"]["failure"], 1)


if __name__ == "__main__":
    unittest.main()
