import hashlib
import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
REPO_ROOT = ROOT.parents[1]
EVIDENCE = REPO_ROOT / "docs" / "reproduction" / "paper-to-repro-20261124" / "evidence"


class EvidenceHashTests(unittest.TestCase):
    def test_final_evidence_manifest_matches_files(self):
        manifest = EVIDENCE / "SHA256SUMS.txt"
        self.assertTrue(manifest.is_file())
        checked = 0
        for line in manifest.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            expected, rel = line.split("  ", 1)
            path = EVIDENCE / rel
            self.assertTrue(path.is_file(), rel)
            actual = hashlib.sha256(path.read_bytes()).hexdigest()
            self.assertEqual(actual, expected, rel)
            checked += 1
        self.assertGreater(checked, 0)

    def test_original_evidence_hashes_are_separated(self):
        path = EVIDENCE / "ORIGINAL_EVIDENCE_HASHES.json"
        self.assertTrue(path.is_file())
        data = json.loads(path.read_text(encoding="utf-8"))
        bundle = EVIDENCE / data["real_integration"]["source_bundle"]
        self.assertTrue(bundle.is_file())
        actual = hashlib.sha256(bundle.read_bytes()).hexdigest()
        self.assertEqual(actual, data["real_integration"]["source_bundle_sha256"])
        self.assertGreater(len(data["real_llm"]["files"]), 0)
        self.assertGreater(len(data["real_integration"]["members"]), 0)

    def test_evidence_text_files_use_lf(self):
        text_ext = {".json", ".md", ".txt", ".log", ".sha256"}
        for path in EVIDENCE.rglob("*"):
            if path.is_file() and path.suffix.lower() in text_ext:
                self.assertNotIn(b"\r\n", path.read_bytes(), str(path.relative_to(EVIDENCE)))


if __name__ == "__main__":
    unittest.main()