import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
import repro_cli


class ReproToolTests(unittest.TestCase):
    def setUp(self):
        self.spec = repro_cli.load_json(ROOT / "examples" / "repro_spec.example.json")
        self.baseline = repro_cli.load_json(ROOT / "examples" / "metrics_baseline.json")
        self.candidate = repro_cli.load_json(ROOT / "examples" / "metrics_candidate.json")

    def test_valid_spec(self):
        self.assertEqual(repro_cli.validate_spec(self.spec)["status"], "ok")

    def test_missing_sections_and_unconfirmed(self):
        spec = json.loads(json.dumps(self.spec))
        del spec["model"]
        del spec["bias"]
        spec["test_conditions"]["vdd_v"]["confirmed"] = False
        report = repro_cli.validate_spec(spec)
        self.assertEqual(report["status"], "needs_review")
        self.assertIn("model", report["missing"])
        self.assertIn("bias", report["missing"])
        self.assertIn("test_conditions.vdd_v.confirmed", report["unconfirmed"])

    def test_invalid_unit(self):
        spec = json.loads(json.dumps(self.spec))
        spec["bias"]["Ib"]["unit"] = "V"
        report = repro_cli.validate_spec(spec)
        self.assertEqual(report["status"], "needs_review")
        self.assertTrue(any("Ib unit must be current" in x for x in report["invalid"]))

    def test_extract_plateau_bw_ugf_pm_noise(self):
        result = repro_cli.extract_metrics(self.candidate, self.spec)
        self.assertEqual(result["status"], "ok")
        self.assertAlmostEqual(result["low_freq_gain_db"], 40.0, places=6)
        self.assertAlmostEqual(result["bw_3db_hz"], 1000000.0, places=6)
        self.assertAlmostEqual(result["ugf_hz"], 10000000.0, places=6)
        self.assertGreater(result["pm_deg"], 59.0)
        self.assertEqual(result["noise_unit"], "V/sqrt(Hz)")

    def test_no_3db_crossing_is_unmeasurable(self):
        data = json.loads(json.dumps(self.candidate))
        data["ac"] = [
            {"freq_hz": 1, "gain_db": 40.0, "phase_deg": -10},
            {"freq_hz": 2, "gain_db": 40.0, "phase_deg": -20},
            {"freq_hz": 10, "gain_db": 40.0, "phase_deg": -30},
        ]
        result = repro_cli.extract_metrics(data, self.spec)
        self.assertEqual(result["status"], "unmeasurable")
        self.assertTrue(result["reasons"])

    def test_compare_reports_item_failure(self):
        bad = json.loads(json.dumps(self.candidate))
        bad["metrics"]["pm_deg"] = 70.0
        report = repro_cli.compare_metrics(self.spec, self.baseline, bad)
        self.assertEqual(report["status"], "FAIL")
        self.assertTrue(any(row["metric"] == "pm_deg" and row["status"] == "FAIL" for row in report["metrics"]))

    def test_runner_integration(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, report = repro_cli.run_spec(
                ROOT / "examples" / "repro_spec.example.json",
                ROOT / "examples" / "fake_run_once.py",
                tmp,
                ROOT / "examples" / "metrics_baseline.json",
            )
            self.assertEqual(code, 0, report)
            self.assertEqual(report["status"], "ok")
            self.assertTrue(report["comparison"]["overall_pass"])


if __name__ == "__main__":
    unittest.main()