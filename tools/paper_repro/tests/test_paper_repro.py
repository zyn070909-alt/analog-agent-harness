import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from types import SimpleNamespace


ROOT = Path(__file__).resolve().parents[1]
REPO_ROOT = ROOT.parents[1]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(REPO_ROOT / "tools" / "repro"))
import paper_repro
import repro_cli


EVIDENCE = ROOT / "examples" / "tc2_stage.evidence.json"
SPEC_TEMPLATE = ROOT / "examples" / "tc2_stage.base_spec.json"
FIXTURE = ROOT / "examples" / "tc2_stage.extraction.fixture.json"
BUILDER = ROOT / "examples" / "mock_template_builder.py"
FALLBACK_BUILDER = ROOT / "examples" / "fallback_template_builder.py"
LAB_CONFIG = ROOT / "examples" / "lab_config.example.json"
BASELINE = REPO_ROOT / "tools" / "repro" / "examples" / "metrics_baseline.json"


def quiet_extract(self, task_dir, evidence=EVIDENCE, fixture=FIXTURE):
    args = SimpleNamespace(
        evidence=str(evidence),
        spec_template=str(SPEC_TEMPLATE),
        runs_dir=str(self.root / "runs"),
        task_dir=str(task_dir),
        llm_provider="fixture",
        llm_fixture=str(fixture),
        llm_config=None,
        llm_timeout_s=30,
    )
    with redirect_stdout(io.StringIO()):
        code = paper_repro.extract_task(args)
    return code


def fill_confirmation(task_dir, source="unit-test"):
    template_path = task_dir / "review" / "confirmation.template.json"
    confirmation = json.loads(template_path.read_text(encoding="utf-8"))
    confirmation["confirmer"] = "Unit Test Confirmer"
    confirmation["confirmed_at"] = "2026-11-24T00:00:00+08:00"
    confirmation["source"] = "Automated test only; not a real human confirmation"
    for decision in confirmation["fields"].values():
        decision["source"] = source
    for decision in confirmation["groups"].values():
        decision["source"] = source
    path = task_dir / "review" / "filled_confirmation.json"
    path.write_text(json.dumps(confirmation, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return path


class PaperReproTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)

    def extract_full(self):
        task_dir = self.root / "task_full"
        code = quiet_extract(self, task_dir)
        self.assertEqual(code, 2)
        return task_dir

    def test_missing_required_evidence_stops_needs_review(self):
        evidence = json.loads(EVIDENCE.read_text(encoding="utf-8"))
        evidence["evidence"] = [item for item in evidence["evidence"] if item["evidence_id"] != "E004"]
        evidence_path = self.root / "missing.evidence.json"
        evidence_path.write_text(json.dumps(evidence, ensure_ascii=False, indent=2), encoding="utf-8")

        fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
        for item in fixture["fields"]:
            if item["evidence_ids"] == ["E004"]:
                item.update({"value": None, "unit": None, "evidence_ids": [], "source_type": "missing", "status": "needs_review"})
        fixture_path = self.root / "missing.fixture.json"
        fixture_path.write_text(json.dumps(fixture, ensure_ascii=False, indent=2), encoding="utf-8")

        task_dir = self.root / "task_missing"
        code = quiet_extract(self, task_dir, evidence_path, fixture_path)
        self.assertEqual(code, 2)
        state = json.loads((task_dir / "state.json").read_text(encoding="utf-8"))
        self.assertEqual(state["overall_status"], "needs_review")
        self.assertEqual(state["stop_reason"], "human_confirmation_required")
        extraction = json.loads((task_dir / "review" / "extraction_result.json").read_text(encoding="utf-8"))
        self.assertIn("test_conditions.load_capacitance_f", extraction["missing"])
        self.assertTrue((task_dir / "report" / "final_report.md").is_file())

    def test_hallucinated_evidence_is_rejected(self):
        fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
        fixture["fields"][0]["evidence_ids"] = ["E999"]
        fixture_path = self.root / "bad-evidence.fixture.json"
        fixture_path.write_text(json.dumps(fixture, ensure_ascii=False, indent=2), encoding="utf-8")
        task_dir = self.root / "task_bad_evidence"
        code = quiet_extract(self, task_dir, EVIDENCE, fixture_path)
        self.assertEqual(code, 2)
        extraction = json.loads((task_dir / "review" / "extraction_result.json").read_text(encoding="utf-8"))
        self.assertTrue(any("不存在的证据" in item for item in extraction["invalid"]))

    def test_confirmation_resume_build_run_and_compare(self):
        task_dir = self.extract_full()
        confirmation = fill_confirmation(task_dir)
        args = SimpleNamespace(
            task_dir=str(task_dir),
            confirmation=str(confirmation),
            builder=str(BUILDER),
            lab_config=str(LAB_CONFIG),
            baseline=str(BASELINE),
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            code = paper_repro.continue_task(args)
        self.assertEqual(code, 0)
        state = json.loads((task_dir / "state.json").read_text(encoding="utf-8"))
        self.assertEqual(state["overall_status"], "completed")
        self.assertEqual(state["workflow_mode"], "regression")
        result = json.loads((task_dir / "run" / "run_result.json").read_text(encoding="utf-8"))
        self.assertEqual(result["status"], "ok")
        self.assertTrue(result["comparison"]["overall_pass"])
        self.assertEqual(result["design_suitability_status"], "needs_review")
        self.assertTrue((task_dir / "build" / "task" / "build_manifest.json").is_file())
        self.assertTrue((task_dir / "report" / "final_report.md").is_file())
        report = (task_dir / "report" / "final_report.md").read_text(encoding="utf-8")
        self.assertIn("## 三、模板构建", report)
        self.assertIn("## 五、基准比较", report)
        self.assertIn("设计适用性", report)

    def test_stale_outputs_are_backed_up_not_reused(self):
        task_dir = self.extract_full()
        confirmation = fill_confirmation(task_dir)
        os.environ["PAPER_REPRO_SEED_STALE"] = "1"
        self.addCleanup(os.environ.pop, "PAPER_REPRO_SEED_STALE", None)
        args = SimpleNamespace(
            task_dir=str(task_dir),
            confirmation=str(confirmation),
            builder=str(BUILDER),
            lab_config=str(LAB_CONFIG),
            baseline=str(BASELINE),
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            code = paper_repro.continue_task(args)
        self.assertEqual(code, 0)
        result = json.loads((task_dir / "run" / "run_result.json").read_text(encoding="utf-8"))
        self.assertTrue(result.get("stale_outputs_backup"))

    def test_runner_without_fresh_output_fails(self):
        task_dir = self.extract_full()
        confirmation = fill_confirmation(task_dir)
        os.environ["MOCK_RUNNER_NO_OUTPUT"] = "1"
        self.addCleanup(os.environ.pop, "MOCK_RUNNER_NO_OUTPUT", None)
        args = SimpleNamespace(
            task_dir=str(task_dir),
            confirmation=str(confirmation),
            builder=str(BUILDER),
            lab_config=str(LAB_CONFIG),
            baseline=str(BASELINE),
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            code = paper_repro.continue_task(args)
        self.assertEqual(code, 3)
        state = json.loads((task_dir / "state.json").read_text(encoding="utf-8"))
        self.assertEqual(state["overall_status"], "failed")

    def test_confirmation_hash_mismatch_is_rejected(self):
        task_dir = self.extract_full()
        confirmation = fill_confirmation(task_dir)
        payload = json.loads(confirmation.read_text(encoding="utf-8"))
        payload["candidate_spec_sha256"] = "0" * 64
        confirmation.write_text(json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8")
        args = SimpleNamespace(
            task_dir=str(task_dir),
            confirmation=str(confirmation),
            builder=str(BUILDER),
            lab_config=str(LAB_CONFIG),
            baseline=str(BASELINE),
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            code = paper_repro.continue_task(args)
        self.assertEqual(code, 2)
        state = json.loads((task_dir / "state.json").read_text(encoding="utf-8"))
        self.assertEqual(state["overall_status"], "needs_review")

    def test_regression_mode_allows_known_unconfirmed_baseline(self):
        spec = repro_cli.load_json(REPO_ROOT / "tools" / "repro" / "examples" / "tc2_stage.main_spec.json")
        self.assertEqual(repro_cli.validate_spec(spec)["status"], "needs_review")
        report = repro_cli.validate_spec(spec, regression_mode=True)
        self.assertEqual(report["status"], "ok")
        self.assertTrue(report["warnings"])

    def test_llm_source_and_status_aliases_are_normalized(self):
        fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
        for item in fixture["fields"]:
            if item["path"] == "bias.Ib":
                item["source_type"] = "paper_direct"
                item["status"] = "accepted"
        fixture_path = self.root / "aliases.fixture.json"
        fixture_path.write_text(json.dumps(fixture, ensure_ascii=False, indent=2), encoding="utf-8")
        task_dir = self.root / "task_aliases"
        code = quiet_extract(self, task_dir, EVIDENCE, fixture_path)
        self.assertEqual(code, 2)
        extraction = json.loads((task_dir / "review" / "extraction_result.json").read_text(encoding="utf-8"))
        self.assertEqual(extraction["status"], "ok")
        self.assertEqual(extraction["fields"]["bias.Ib"]["source_type"], "direct")
        self.assertEqual(extraction["fields"]["bias.Ib"]["status"], "extracted")

    def test_extraction_prompt_contains_response_schema(self):
        packet = paper_repro.load_json(EVIDENCE)
        prompt = paper_repro.build_extraction_prompt(packet)
        self.assertIn('"response_schema"', prompt)
        self.assertIn('"fields"', prompt)
        self.assertIn('"schema_version"', prompt)
        self.assertIn('"needs_review"', prompt)
        self.assertIn('"extracted"', prompt)
        self.assertIn(packet["package_id"], prompt)

    def test_records_top_level_alias_is_normalized(self):
        fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
        fixture["records"] = fixture.pop("fields")
        fixture_path = self.root / "records-alias.fixture.json"
        fixture_path.write_text(json.dumps(fixture, ensure_ascii=False, indent=2), encoding="utf-8")
        task_dir = self.root / "task_records_alias"
        code = quiet_extract(self, task_dir, EVIDENCE, fixture_path)
        self.assertEqual(code, 2)
        extraction = json.loads((task_dir / "review" / "extraction_result.json").read_text(encoding="utf-8"))
        self.assertEqual(extraction["status"], "ok")

    def test_confirmed_status_alias_is_normalized(self):
        fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
        for item in fixture["fields"]:
            if item["path"] in ("bias.Ib", "bias.Cc"):
                item["status"] = "confirmed"
        fixture_path = self.root / "confirmed-status.fixture.json"
        fixture_path.write_text(json.dumps(fixture, ensure_ascii=False, indent=2), encoding="utf-8")
        task_dir = self.root / "task_confirmed_status"
        code = quiet_extract(self, task_dir, EVIDENCE, fixture_path)
        self.assertEqual(code, 2)
        extraction = json.loads((task_dir / "review" / "extraction_result.json").read_text(encoding="utf-8"))
        self.assertEqual(extraction["fields"]["bias.Ib"]["status"], "extracted")
        self.assertEqual(extraction["fields"]["bias.Cc"]["status"], "extracted")

    def test_unsupported_template_field_is_rejected(self):
        task_dir = self.extract_full()
        confirmation = fill_confirmation(task_dir)
        confirmation_doc = json.loads(confirmation.read_text(encoding="utf-8"))
        confirmation_doc["fields"]["dimensions.W1"] = {
            "decision": "set",
            "value": 24.8,
            "unit": "um",
            "source": "unit-test alternate representation",
        }
        confirmation.write_text(json.dumps(confirmation_doc, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        candidate = json.loads((task_dir / "review" / "candidate_spec.json").read_text(encoding="utf-8"))
        candidate_sha = paper_repro.sha256_file(task_dir / "review" / "candidate_spec.json")
        confirmed, _ = paper_repro.apply_confirmation(candidate, candidate_sha, confirmation_doc, task_dir)
        confirmed["unsupported_template_fields"] = ["example.unsupported"]
        spec_path = task_dir / "review" / "unsupported_spec.json"
        paper_repro.write_json(spec_path, confirmed)
        code, _ = paper_repro.run_builder(str(BUILDER), spec_path, task_dir / "build" / "unsupported", LAB_CONFIG, task_dir, 60)
        self.assertEqual(code, 2)

    def test_build_manifest_hash_mismatch_is_rejected(self):
        task_dir = self.extract_full()
        confirmation = fill_confirmation(task_dir)
        args = SimpleNamespace(
            task_dir=str(task_dir),
            confirmation=str(confirmation),
            builder=str(BUILDER),
            lab_config=str(LAB_CONFIG),
            baseline=str(BASELINE),
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            code = paper_repro.continue_task(args)
        self.assertEqual(code, 0)
        build_root = task_dir / "build" / "task"
        netlist = build_root / "circuit-interface" / "netlist" / "input.scs"
        netlist.write_text(netlist.read_text(encoding="utf-8") + "\n# tampered\n", encoding="utf-8")
        with self.assertRaises(paper_repro.PipelineError):
            paper_repro.validate_build_manifest(build_root, task_dir, task_dir / "review" / "confirmed_spec.json")

    def test_fallback_builder_writes_si_dimensions_and_strips_stale_results(self):
        task_dir = self.extract_full()
        confirmation = fill_confirmation(task_dir)
        confirmation_doc = json.loads(confirmation.read_text(encoding="utf-8"))
        confirmation_doc["fields"]["dimensions.W1"] = {
            "decision": "set",
            "value": 24.8,
            "unit": "um",
            "source": "unit-test alternate representation",
        }
        confirmation.write_text(json.dumps(confirmation_doc, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        candidate = json.loads((task_dir / "review" / "candidate_spec.json").read_text(encoding="utf-8"))
        candidate_sha = paper_repro.sha256_file(task_dir / "review" / "candidate_spec.json")
        confirmed, _ = paper_repro.apply_confirmation(candidate, candidate_sha, confirmation_doc, task_dir)
        spec_path = task_dir / "review" / "fallback_spec.json"
        paper_repro.write_json(spec_path, confirmed)

        template = self.root / "lab_template"
        (template / "netlist").mkdir(parents=True)
        (template / "psf_python").mkdir()
        (template / "psf_python" / "old.txt").write_text("old", encoding="utf-8")
        (template / "metrics.json").write_text("{}", encoding="utf-8")
        (template / "run_manifest.json").write_text("{}", encoding="utf-8")
        for name in ("run_once.py", "update_params.py", "run_simulation.py", "extract_metrics.py"):
            (template / name).write_text("#!/usr/bin/env python3\n", encoding="utf-8")
        netlist = """parameters temperature=27 W1=24.8u W2=124u L1=1u L2=1u
V0 (VDD 0) vsource dc=3.3 type=dc
V1 (ip 0) vsource dc=2.2 mag=1 type=dc
C1 (Vout 0) capacitor c=4p
ac start=0.01 stop=1G dec=100
noise start=0.01 stop=1G dec=100
include "/lab/smic11mmrf_1233/model.lib" section=tt
"""
        (template / "netlist" / "input.scs").write_text(netlist, encoding="utf-8")
        model_root = self.root / "SMIC110MMRF"
        model_root.mkdir()
        lab = {
            "lab_config_id": "test-lab",
            "template_root_id": "test-template",
            "template_root": str(template),
            "model_root": str(model_root),
            "model_library": "smic11mmrf_1233",
            "corner_section": "tt",
            "required_netlist_substrings": ["V0 (VDD 0)", "C1 (Vout 0)", "V1 (ip 0)"],
        }
        lab_path = self.root / "lab_config.json"
        lab_path.write_text(json.dumps(lab, ensure_ascii=False, indent=2), encoding="utf-8")
        build_root = task_dir / "build" / "fallback"
        code, _ = paper_repro.run_builder(str(FALLBACK_BUILDER), spec_path, build_root, lab_path, task_dir, 60)
        self.assertEqual(code, 0)
        info = paper_repro.validate_build_manifest(build_root, task_dir, spec_path)
        self.assertEqual(info["manifest"]["template_id"], "tc2_stage_existing_template")
        workdir = build_root / "circuit-interface"
        self.assertFalse((workdir / "metrics.json").exists())
        self.assertFalse((workdir / "run_manifest.json").exists())
        self.assertFalse((workdir / "psf_python").exists())
        applied = (workdir / "netlist" / "input.scs").read_text(encoding="utf-8")
        self.assertIn("W1=2.48e-05", applied)
        self.assertNotIn("W1=24.8 ", applied)

    def test_inline_ac_curve_skips_external_psf_export(self):
        task_dir = self.extract_full()
        confirmation = fill_confirmation(task_dir)
        args = SimpleNamespace(
            task_dir=str(task_dir),
            confirmation=str(confirmation),
            builder=str(BUILDER),
            lab_config=str(LAB_CONFIG),
            baseline=str(BASELINE),
            run_timeout_s=60,
        )
        with redirect_stdout(io.StringIO()):
            code = paper_repro.continue_task(args)
        self.assertEqual(code, 0)
        result = json.loads((task_dir / "run" / "run_result.json").read_text(encoding="utf-8"))
        self.assertEqual(result["metrics"]["status"], "ok")


if __name__ == "__main__":
    unittest.main()
