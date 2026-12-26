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
        self.assertEqual(len(self.tasks), 7)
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

    def test_mirror_sweep(self):
        with tempfile.TemporaryDirectory() as d:
            raw = Path(d)
            rows = [
                f'"out" {i/100}\n"VD:p" -1e-5\n"VO:p" {-1e-5 - (i-80)*1e-9 if i >= 30 else 0}'
                for i in range(121)
            ]
            (raw / "sweep.dc").write_text("HEADER\nVALUE\n" + "\n".join(rows) + "\nEND")
            m = b.mirror_metrics(raw)
            self.assertEqual(m["error_pct"], 0)
            self.assertAlmostEqual(m["rout_Mohm"], 10)
            self.assertEqual(m["compliance_v"], 0.3)

    def test_ldo_last_excursion(self):
        with tempfile.TemporaryDirectory() as d:
            raw = Path(d)
            (raw / "op.dc").write_text(
                'HEADER\nVALUE\n"VD:p" -5e-5\n"VS:p" 1e-5\n"out" 0.8\nEND'
            )
            tran = raw / "tran.tran.tran"
            body = ('HEADER\nVALUE\n"time" 1e-6\n"out" 0.8\n"time" 1.1e-6\n'
                    '"out" 0.76\n"time" 1.2e-6\n"out" 0.8\n"time" 4e-6\n')
            tran.write_text(body + '"out" 0.8\nEND')
            m = b.ldo_metrics(raw)
            self.assertAlmostEqual(m["iq_ua"], 40)
            self.assertAlmostEqual(m["ripple_mv"], 40)
            self.assertAlmostEqual(m["settling_ns"], 200)
            tran.write_text(body + '"out" 0.75\nEND')
            m = b.ldo_metrics(raw)
            self.assertIsNone(m["settling_ns"])
            self.assertLess(b.check(m, {"settling_ns": {"max": 1000}})[1], 0)
