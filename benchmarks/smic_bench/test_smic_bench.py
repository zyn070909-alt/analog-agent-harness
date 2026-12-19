import json, tempfile, unittest
from pathlib import Path
from unittest.mock import patch
from . import run_bench as b


class Bench(unittest.TestCase):
    def setUp(self):
        self.tasks = [
            json.loads(p.read_text()) for p in (b.HERE / "tasks").glob("*.json")
        ]

    def test_decks(self):
        self.assertEqual(len(self.tasks), 4)
        for t in self.tasks:
            deck = b.deck(t)
            self.assertEqual("CC (" in deck, t["track"] == "miller2")
            self.assertIn("section=tt", deck)
            for key, limits in t["limits"].items():
                for op, x in limits.items():
                    self.assertLess(
                        b.check({key: x + (1 if op != "min" else -1)}, {key: limits})[
                            1
                        ],
                        0,
                    )

    def test_psf(self):
        with tempfile.TemporaryDirectory() as d:
            raw = Path(d)
            for file, body in [
                ("op.dc", '"VD:p" "I" -1e-5 PROP(\n)\n"out" "V" 0.6'),
                ("ac.ac", '"freq" 1\n"out" (10 0)\n"freq" 100\n"out" (0 -0.1)'),
                ("tran.tran.tran", '"out" 0\n"out" 1'),
            ]:
                (raw / file).write_text("HEADER\nVALUE\n" + body + "\nEND")
            m = b.metrics(raw)
            self.assertAlmostEqual(m["ugb_mhz"], 1e-5)
            self.assertEqual(m["pm_deg"], 135)
            self.assertEqual(m["tran_pp_v"], 1)
            self.assertEqual(m["idd_ua"], 10)

    def test_failures(self):
        with tempfile.TemporaryDirectory() as d, patch.object(
            b.subprocess, "run"
        ) as mock:
            mock.return_value.returncode = 1
            for msg, status in [
                ("failed to converge", "convergence"),
                ("missing model", "environment"),
            ]:
                mock.return_value.stdout = msg + " completes with 1 error"
                self.assertEqual(b.run(self.tasks[0], Path(d))["status"], status)
            spans = json.loads(next(Path(d).glob("*.json")).read_text())["spans"]
            self.assertEqual(spans[1]["parent_span_id"], spans[0]["span_id"])
