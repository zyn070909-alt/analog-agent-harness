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


    def test_openai_content_uses_configured_ca_bundle(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            key_path = tmp / "deepseek.key"
            key_path.write_text("sk-test12345678901234567890", encoding="utf-8")
            ca_path = tmp / "lab-ca.pem"
            ca_path.write_text("dummy", encoding="utf-8")
            config = {
                "endpoint": "https://example.com/chat/completions",
                "model": "test-model",
                "api_key_file": str(key_path),
                "ca_bundle": str(ca_path),
            }

            class Response:
                def __enter__(self):
                    return self

                def __exit__(self, *args):
                    return False

                def read(self):
                    return json.dumps(
                        {"choices": [{"message": {"content": "{\"action\":\"stop\"}"}}]}
                    ).encode("utf-8")

            fake_context = object()
            with patch.object(
                paper_repro.ssl,
                "create_default_context",
                return_value=fake_context,
            ) as make_context, patch.object(
                paper_repro.urllib.request,
                "urlopen",
                return_value=Response(),
            ) as call:
                content = paper_repro.openai_content(config, "return json", 10)

            self.assertEqual(content, "{\"action\":\"stop\"}")
            make_context.assert_called_once_with(cafile=str(ca_path))
            self.assertIs(call.call_args.kwargs["context"], fake_context)
if __name__ == "__main__":
    unittest.main()