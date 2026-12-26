import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

from razavi_adapter import adapter, endpoint


class EndpointTest(unittest.TestCase):
    def test_isolated_passes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            args = SimpleNamespace(razavi_dir=root, output=root, trace_dir=root / "traces",
                                   model="fixture", workers=1, text_only=False, mode="prepare")
            (root / "data").mkdir()
            source = root / "data/tasks.jsonl"
            row = dict(task_slug="demo", prompt="question", figures=["demo.png"],
                       golden_solution="private")
            source.write_text(json.dumps(row))
            endpoint.run(args, adapter.solver_view)
            self.assertNotIn("private", (root / "projection.json").read_text())
            source.unlink()
            (root / "demo.png").write_bytes(b"synthetic")
            args.mode = "solve"
            with patch.object(endpoint, "chat", return_value="candidate") as chat:
                endpoint.run(args, adapter.solver_view)
                parts = chat.call_args[0][1]
                self.assertEqual(parts[0]["text"], "question")
                self.assertTrue(parts[1]["image_url"]["url"].startswith("data:image/png;base64,"))
            source.write_text(json.dumps(row))
            (root / "evaluation_rubric.md").write_text("synthetic criteria")
            args.mode = "grade"
            with patch.object(endpoint, "chat", return_value="3"):
                endpoint.run(args, adapter.solver_view)
            self.assertEqual(json.loads((root / "grades/demo.json").read_text())["score"], 3)
            self.assertEqual(len(list(args.trace_dir.glob("*.json"))), 2)
