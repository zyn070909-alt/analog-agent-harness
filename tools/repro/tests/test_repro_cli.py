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
        self.assertTrue(any("expected current" in x for x in report["invalid"]))

    def test_extract_plateau_bw_ugf_pm_noise(self):
        result = repro_cli.extract_metrics(self.candidate, self.spec)
        self.assertEqual(result["status"], "ok")
        self.assertAlmostEqual(result["low_freq_gain_db"], 40.0, places=6)
        self.assertAlmostEqual(result["bw_3db_hz"], 1000000.0, places=6)
        self.assertAlmostEqual(result["ugf_hz"], 10000000.0, places=6)
        self.assertAlmostEqual(result["pm_deg"], 60.0, places=6)
        self.assertEqual(result["pm_source"], "ac_curve")
        self.assertEqual(result["phase_source"], "ac_curve")
        self.assertTrue(result["normalization_applied"])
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


    def test_required_main_case_fields(self):
        spec = json.loads((ROOT / 'examples' / 'tc2_stage.main_spec.json').read_text(encoding='utf-8'))
        del spec['bias']['Cc']
        del spec['bias']['Rz']
        del spec['test_conditions']['temperature_c']
        del spec['test_conditions']['load_capacitance_f']
        report = repro_cli.validate_spec(spec)
        for key in ('bias.Cc', 'bias.Rz', 'test_conditions.temperature_c', 'test_conditions.load_capacitance_f'):
            self.assertIn(key, report['missing'])

    def test_noise_unit_converted_to_si(self):
        value, unit, family = repro_cli.normalize_quantity(1000, 'nV/sqrt(Hz)')
        self.assertAlmostEqual(value, 1e-6, places=15)
        self.assertEqual(unit, 'V/sqrt(Hz)')
        self.assertEqual(family, 'noise')

    def test_main_case_is_needs_review_until_cl_and_vdd_confirmed(self):
        spec = repro_cli.load_json(ROOT / 'examples' / 'tc2_stage.main_spec.json')
        report = repro_cli.validate_spec(spec)
        self.assertEqual(report['status'], 'needs_review')
        self.assertIn('baseline_suitability_confirmed', report['unconfirmed'])

    def test_stale_metrics_are_not_accepted(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            (tmp / 'metrics.json').write_text('{"metrics":{"ugf_hz":1}}', encoding='utf-8')
            (tmp / 'run_manifest.json').write_text('{"status":"success"}', encoding='utf-8')
            runner = tmp / 'noop_runner.py'
            runner.write_text('import sys\nsys.exit(0)\n', encoding='utf-8')
            code, report = repro_cli.run_spec(ROOT / 'examples' / 'repro_spec.example.json', runner, tmp, None)
            self.assertEqual(code, 3)
            self.assertIn('did not create new', report['error'])
            self.assertTrue(Path(report['stale_outputs_backup']).exists())

    def test_spec_values_patch_netlist(self):
        spec = repro_cli.load_json(ROOT / 'examples' / 'repro_spec.example.json')
        spec['execution']['require_netlist_parameters'] = True
        spec['execution']['mapping_confirmed'] = True
        spec['execution']['netlist'] = 'netlist/input.scs'
        spec['test_conditions']['load_capacitance_f'] = {'value': '3p', 'unit': 'F', 'confirmed': True}
        spec['test_conditions']['vdd_v'] = {'value': 1.2, 'unit': 'V', 'confirmed': True}
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            (tmp / 'netlist').mkdir()
            netlist = tmp / 'netlist' / 'input.scs'
            netlist.write_text('parameters temperature=27 Ib=1u Cc=1p Rz=100\nV0 (VDD 0) vsource dc=1.0 type=dc\nV1 (ip 0) vsource dc=2.2 mag=1 type=dc\nC1 (Vout 0) capacitor c=2p\nac ac start=1 stop=1G dec=10\nnoise ( Vout 0 ) noise start=1 stop=1G dec=10 iprobe=V1\n', encoding='utf-8')
            context = repro_cli.apply_execution_spec(spec, tmp)
            text = netlist.read_text(encoding='utf-8')
            self.assertIn('temperature=27', text)
            self.assertIn('dc=1.2', text)
            self.assertIn('c=3e-12', text)
            self.assertIn('start=0.01', text)
            self.assertIn('dec=100', text)
            self.assertIn('V0.dc', context['netlist_patched'])
            self.assertIn('C1.c', context['netlist_patched'])

    def test_capacitance_with_pf_unit_writes_si(self):
        spec = repro_cli.load_json(ROOT / 'examples' / 'repro_spec.example.json')
        spec['execution']['require_netlist_parameters'] = True
        spec['execution']['mapping_confirmed'] = True
        spec['execution']['netlist'] = 'netlist/input.scs'
        spec['test_conditions']['load_capacitance_f'] = {'value': '4', 'unit': 'pF', 'confirmed': True}
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            (tmp / 'netlist').mkdir()
            netlist = tmp / 'netlist' / 'input.scs'
            netlist.write_text('parameters temperature=27 Ib=1u Cc=1p Rz=100\nV0 (VDD 0) vsource dc=1.0 type=dc\nV1 (ip 0) vsource dc=2.2 mag=1 type=dc\nC1 (Vout 0) capacitor c=2p\nac ac start=1 stop=1G dec=10\nnoise ( Vout 0 ) noise start=1 stop=1G dec=10 iprobe=V1\n', encoding='utf-8')
            repro_cli.apply_execution_spec(spec, tmp)
            text = netlist.read_text(encoding='utf-8')
            self.assertIn('c=4e-12', text)

    def test_circuit_spec_converter(self):
        source = repro_cli.load_json(ROOT / 'examples' / 'circuit_spec.example.json')
        mapping = repro_cli.load_json(ROOT / 'examples' / 'field_mapping.example.json')
        converted, info = repro_cli.convert_spec(source, mapping)
        self.assertEqual(info['missing'], [])
        self.assertEqual(converted['model']['name'], 'smic11mmrf_1233')
        self.assertEqual(converted['bias']['Cc']['value'], '3p')
        report = repro_cli.validate_spec(converted)
        self.assertEqual(report['status'], 'needs_review')

    def test_export_spectre_curves(self):
        from types import SimpleNamespace
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            psf = tmp / 'psf_python'
            psf.mkdir()
            (psf / 'ac.ac').write_text('', encoding='utf-8')
            (psf / 'noise.noise').write_text('', encoding='utf-8')
            ac_text = '"freq" 1\n"Vout" (10 0)\n"freq" 10\n"Vout" (1 0)\n'
            noise_text = '"freq" 10\n"in" 1e-6\n'
            with patch('repro_cli.subprocess.run', side_effect=[
                SimpleNamespace(returncode=0, stdout=ac_text),
                SimpleNamespace(returncode=0, stdout=noise_text),
            ]):
                curves = repro_cli.export_spectre_curves(tmp)
            self.assertEqual(len(curves['ac']), 2)
            self.assertEqual(len(curves['noise']), 1)
            self.assertEqual(curves['noise_unit'], 'V/sqrt(Hz)')

    def test_bias_written_as_normalized_si(self):
        spec = repro_cli.load_json(ROOT / 'examples' / 'repro_spec.example.json')
        spec['bias']['Ib'] = {'value': 1.2, 'unit': 'uA', 'confirmed': True}
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            repro_cli.apply_execution_spec(spec, tmp)
            params = repro_cli.load_json(tmp / 'parameters.json')
            self.assertEqual(params['Ib'], '1.2e-06')

    def test_convert_cli_output_is_spec_not_report(self):
        import io
        from contextlib import redirect_stdout
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            source = repro_cli.load_json(ROOT / 'examples' / 'circuit_spec.example.json')
            source['conditions']['vdd']['confirmed'] = True
            source['conditions']['cl']['value'] = '1p'
            source['conditions']['cl']['confirmed'] = True
            mapping = repro_cli.load_json(ROOT / 'examples' / 'field_mapping.example.json')
            mapping['defaults']['execution']['mapping_confirmed'] = True
            source_path = tmp / 'circuit_spec.json'
            mapping_path = tmp / 'mapping.json'
            output_path = tmp / 'converted_spec.json'
            report_path = tmp / 'conversion_report.json'
            source_path.write_text(json.dumps(source, ensure_ascii=False), encoding='utf-8')
            mapping_path.write_text(json.dumps(mapping, ensure_ascii=False), encoding='utf-8')
            with redirect_stdout(io.StringIO()):
                code = repro_cli.main([
                    'convert', '--input', str(source_path), '--mapping', str(mapping_path),
                    '--output', str(output_path), '--report', str(report_path),
                ])
            self.assertEqual(code, 0)
            spec = json.loads(output_path.read_text(encoding='utf-8'))
            report = json.loads(report_path.read_text(encoding='utf-8'))
            self.assertNotIn('validation', spec)
            self.assertNotIn('conversion', spec)
            self.assertEqual(repro_cli.validate_spec(spec)['status'], 'ok')
            self.assertIn('validation', report)

    def test_plateau_search_skips_initial_drift(self):
        spec = repro_cli.load_json(ROOT / 'examples' / 'repro_spec.example.json')
        ac = []
        drift = [41.0, 40.8, 40.6, 40.4, 40.2, 40.0]
        for i, gain in enumerate(drift):
            ac.append({'freq_hz': 0.01 * (2 ** i), 'gain_db': gain, 'phase_deg': -10})
        for freq in (1, 2, 5, 10, 100, 1000, 1e6, 1e7, 2e7):
            gain = 40.0 if freq <= 1000 else 37.0 if freq <= 1e6 else 0.0 if freq <= 1e7 else -6.0
            ac.append({'freq_hz': freq, 'gain_db': gain, 'phase_deg': -120.0 if freq == 1e7 else -30.0})
        data = {'ac': ac, 'noise_v_sqrt_hz': 1e-6, 'noise_unit': 'V/sqrt(Hz)', 'ac_already_normalized': True}
        result = repro_cli.extract_metrics(data, spec)
        self.assertEqual(result['status'], 'ok', result)
        self.assertAlmostEqual(result['low_freq_gain_db'], 40.0, places=6)
        self.assertGreaterEqual(result['plateau_start_hz'], 0.05)

if __name__ == "__main__":
    unittest.main()

