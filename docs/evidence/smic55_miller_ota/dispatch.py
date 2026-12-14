"""Drive the existing ic-agent IPC tool dispatcher from deterministic function requests."""
import http.server
import json
import os
import pathlib
import re
import subprocess
import sys
import threading

root = pathlib.Path(__file__).resolve().parent
binary = pathlib.Path(os.environ.get('MILLER_IC_AGENT', root/'build/target/debug/ic-agent'))
name, args_path, receipt_path = sys.argv[1:]
arguments = json.loads(pathlib.Path(args_path).read_text())

class Handler(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        request = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
        observations = [m for m in request['messages'] if m['role'] == 'tool']
        if observations:
            message = {'role': 'assistant', 'content': 'Recorded tool receipt.'}
            receipt = json.loads(observations[-1]['content'])
            pathlib.Path(receipt_path).write_text(json.dumps(receipt, indent=2)+'\n')
        else:
            assert name in {tool['function']['name'] for tool in request['tools']}
            message = {'role': 'assistant', 'tool_calls': [{'id': 'requested-tool',
                'type': 'function', 'function': {'name': name, 'arguments': json.dumps(arguments)}}]}
        body = json.dumps({'choices': [{'message': message, 'finish_reason': 'stop'}]}).encode()
        self.send_response(200)
        self.send_header('Content-Type','application/json')
        self.send_header('Content-Length',str(len(body)))
        self.end_headers()
        self.wfile.write(body)

with http.server.HTTPServer(('127.0.0.1',0),Handler) as server:
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    env = {**os.environ, 'IC_AGENT_BASE_URL':f'http://127.0.0.1:{server.server_port}',
           'IC_AGENT_MODEL':'local-tool-dispatch', 'IC_AGENT_API_KEY':'',
           'XDG_STATE_HOME':str(root/'state')}
    try:
        run = subprocess.run([str(binary),'--project',str(root.parent)], env=env,
                       input='Run the requested tool and archive its receipt.\n',
                       text=True, timeout=600, check=True, capture_output=True)
        session = re.search(r"^Session ([0-9-]+)$", run.stderr, re.M)[1]
        saved = json.loads((root/"state/ic-agent/sessions"/session/"observation-000001.json").read_text())
        wrapped = json.loads(pathlib.Path(receipt_path).read_text())
        wrapped["detail"] = {"receipt": saved}
        wrapped["session_id"] = session
        pathlib.Path(receipt_path).write_text(json.dumps(wrapped, indent=2)+"\n")
        print(session, name, saved["status"])
    finally:
        server.shutdown()
