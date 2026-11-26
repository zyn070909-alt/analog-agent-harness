import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
import export_sanitized_evidence as exporter


class SanitizedEvidenceTests(unittest.TestCase):
    def make_task(self, root, name, with_diagnosis=False):
        task = root / name
        (task / "llm").mkdir(parents=True)
        (task / "run").mkdir()
        (task / "output").mkdir()
        (task / "llm" / "openai_last_message.json").write_text("{}", encoding="utf-8")
        (task / "run" / "run_result.json").write_text(
            json.dumps({"status": "ok", "runner_return_code": 0, "metrics": {"gain_db_1hz": 40}}),
            encoding="utf-8",
        )
        (task / "output" / "comparison.json").write_text(
            json.dumps({"status": "PASS", "overall_pass": True}),
            encoding="utf-8",
        )
        diagnosis = {}
        if with_diagnosis:
            diagnosis = {
                "status": "success",
                "checkpoint_id": "checkpoint-1",
                "diff": {"before": {"Cc": "1.2"}, "after": {"Cc": 1.2e-12}},
            }
            (task / "diagnosis").mkdir()
            (task / "diagnosis" / "error.json").write_text(
                json.dumps({"field": "bias.Cc", "target": "/home/private/parameters.json"}),
                encoding="utf-8",
            )
            (task / "diagnosis" / "action.json").write_text(
                json.dumps({"action": "restore_confirmed_field", "field": "bias.Cc"}),
                encoding="utf-8",
            )
            checkpoint = task / "diagnosis" / "checkpoints" / "checkpoint-1" / "circuit-interface"
            (checkpoint / "netlist").mkdir(parents=True)
            (checkpoint / "netlist" / "input.scs").write_text("private netlist", encoding="utf-8")
        record = {
            "task_id": name,
            "case_id": name,
            "status": "completed",
            "builder": {"path": "/home/private/build.py"},
            "baseline": "/home/private/baseline.json",
            "diagnosis": diagnosis,
            "stages": {
                "llm_extraction": {
                    "return_code": 0,
                    "artifacts": [{"path": "llm/openai_last_message.json"}],
                },
                "simulation": {
                    "return_code": 0,
                    "command": ["/opt/python", "/home/private/run.py"],
                },
            },
        }
        (task / "task_record.json").write_text(json.dumps(record), encoding="utf-8")
        return task

    def test_export_redacts_paths_and_omits_netlist_contents(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            normal = self.make_task(root, "normal")
            cc = self.make_task(root, "cc", with_diagnosis=True)
            miller = self.make_task(root, "miller")
            output = root / "export"

            with redirect_stdout(io.StringIO()):
                code = exporter.main([
                    "--normal-task", str(normal),
                    "--cc-task", str(cc),
                    "--miller-task", str(miller),
                    "--output", str(output),
                ])

            self.assertEqual(code, 0)
            task_record = (output / "normal_tc2" / "task_record.json").read_text(encoding="utf-8")
            self.assertNotIn("/home/private", task_record)
            self.assertIn("<REDACTED_PATH>", task_record)
            calls = json.loads((output / "normal_tc2" / "calls.json").read_text(encoding="utf-8"))
            self.assertEqual(calls["llm"]["provider"], "openai_compatible")
            self.assertEqual(calls["runner"]["return_code"], 0)
            self.assertTrue((output / "cc_error" / "diagnosis" / "action.json").is_file())
            self.assertTrue((output / "cc_error" / "diagnosis" / "checkpoint_manifest.json").is_file())
            self.assertFalse((output / "cc_error" / "diagnosis" / "netlist" / "input.scs").exists())
            self.assertTrue((output / "SHA256SUMS.txt").is_file())

    def test_embedded_absolute_paths_are_redacted(self):
        value = "failed under /home/project/SMIC/model.lib and C:\\lab\\run.py"
        redacted = exporter.sanitize_string(value)
        self.assertNotIn("/home/project", redacted)
        self.assertNotIn("C:\\lab", redacted)
        self.assertEqual(redacted.count("<REDACTED_PATH>"), 2)


if __name__ == "__main__":
    unittest.main()
