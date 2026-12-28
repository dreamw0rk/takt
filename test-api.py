"""Validate the external provider locally, without keys or personal data."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import json, subprocess, threading

class Mock(BaseHTTPRequestHandler):
    def do_POST(self):
        assert self.path == "/v1/chat/completions"
        obj = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        assert obj["model"] == "mock"
        assert [x["role"] for x in obj["messages"]] == ["system", "user"]
        assert "Authorization" not in self.headers
        self.send_response(200)
        self.send_header("Content-type", "application/json")
        self.end_headers()
        self.wfile.write(b'{"choices":[{"message":{"content":"mock-success"}}]}')

with HTTPServer(("127.0.0.1", 17868), Mock) as server:
    threading.Thread(target=server.handle_request,daemon=True).start()
    assert subprocess.check_output(["./takt", "check-ai", "mock"],timeout=20).strip() == b"mock-success"
print("OK OpenAI-compatible endpoint, payload, response")
