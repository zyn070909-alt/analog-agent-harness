import json, tempfile, unittest
from pathlib import Path
from unittest.mock import patch
from . import adapter


class Adapter(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = r = Path(tmp.name)
        (r / "data").mkdir()
        self.view = dict(task_slug="synthetic", prompt="2+2?", figures=["example.png"])
        (r / "data/tasks.jsonl").write_text(
            json.dumps(
                dict(
                    **self.view,
                    golden_path="answer",
                    rubric_path="criteria",
                    golden_solution="private"
                )
            )
        )
        self.args = [
            "--razavi-dir",
            str(r),
            "--output",
            str(r),
            "--trace-dir",
            str(r / "traces"),
            "--solver",
            "mock",
        ]

    def test_isolation(self):
        with patch.object(adapter, "invoke", return_value="4") as call:
            self.assertEqual(adapter.main(self.args)["scored"], 0)
            call.assert_called_once_with("mock", self.view)
        self.assertNotIn("private", next((self.root / "traces").glob("*")).read_text())

    def test_grading(self):
        (self.root / "answer").write_text("4")
        (self.root / "criteria").write_text("synthetic")
        with patch.object(adapter, "invoke", side_effect=["4", "0.75"]) as call:
            self.assertEqual(
                adapter.main(self.args + ["--grader", "judge"])["avg_score"], 0.75
            )
            self.assertEqual(call.call_args[0][1]["rubric"], "synthetic")

    def test_escape(self):
        with self.assertRaises(ValueError):
            adapter.grade(self.root, dict(golden_path="../outside"), "4", None)
