import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
import paper_repro


class KeyFileTests(unittest.TestCase):
    def test_openai_content_reads_key_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            key_path = tmp / "deepseek.key"
            key_path.write_text("sk-test12345678901234567890", encoding="utf-8")
            config = {
                "endpoint": "https://example.com/chat/completions",
                "model": "test-model",
                "api_key_file": str(key_path),
            }
            class Response:
                def __enter__(self): return self
                def __exit__(self, *args): return False
                def read(self): return json.dumps({"choices": [{"message": {"content": "{\"action\":\"stop\"}"}}]}).encode("utf-8")
            with patch.object(paper_repro.urllib.request, "urlopen", return_value=Response()) as call:
                content = paper_repro.openai_content(config, "return json", 10)
            self.assertEqual(content, "{\"action\":\"stop\"}")
            self.assertEqual(call.call_args.args[0].headers["Authorization"], "Bearer sk-test12345678901234567890")


if __name__ == "__main__":
    unittest.main()