"""R013.2: the compiled binary through a PTY shows a served harness checkpoint."""

import json
import os
import sys
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

import pytest

from tests.test_native_public_details_pty import NativeTerminal

pytestmark = [
    pytest.mark.spec("TUIG-RUNTIME-R013", "TUIG-RUNTIME-R013.2"),
    pytest.mark.skipif(
        not os.environ.get("TUI_NATIVE_TEST_BINARY"),
        reason="Requires compiled native executable",
    ),
]

BACKEND = r"""
import json, sys
def send(value):
    print(json.dumps({"jsonrpc": "2.0", **value}), flush=True)
for line in sys.stdin:
    message = json.loads(line)
    method = message["method"]
    if method == "initialize":
        send({"id": message["id"], "result": {"protocolVersion": 1}})
    elif method == "session/new":
        send({"id": message["id"], "result": {"sessionId": "workstream-session"}})
    elif method == "session/close":
        send({"id": message["id"], "result": {}})
        break
"""

# One checkpoint left by another coding harness, served as the attach context.
CHECKPOINT = "claude-code checkpoint: parser refactor landed; 3 files changed."
DIGEST = "workstream-pty-fixture"
OPERATIONS = ("workstream.attach", "workstream.checkpoint", "workstream.detach")


@pytest.fixture
def workstream_terminal(tmp_path, monkeypatch):
    backend = tmp_path / "bin" / "arbora-acp"
    backend.parent.mkdir()
    backend.write_text(f"#!{sys.executable}\n{BACKEND}")
    backend.chmod(0o700)
    root = tmp_path / "project"
    root.mkdir()
    monkeypatch.setenv(
        "PATH", f"{backend.parent}{os.pathsep}{os.environ.get('PATH', '')}"
    )
    monkeypatch.setenv("AGENT_WORKSTREAM", "1")
    calls: list[tuple[str, str, dict[str, Any] | None]] = []

    class Handler(BaseHTTPRequestHandler):
        """The controlled gateway: it serves the workstream operations only."""

        def log_message(self, fmt, *args):
            pass

        def respond(self, body):
            raw = json.dumps(body).encode()
            self.send_response(200)
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def do_GET(self):
            calls.append(("GET", self.path, None))
            if self.path == "/api/v1/registry":
                self.respond(
                    {
                        "api_version": "v1",
                        "registry_digest": DIGEST,
                        "ops": [{"id": operation} for operation in OPERATIONS],
                    }
                )
            else:
                self.respond({"error": "not served"})

        def do_POST(self):
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            calls.append(("POST", self.path, body))
            if self.path == "/api/v1/ops/workstream.attach":
                value = {"context": CHECKPOINT}
            elif self.path.startswith("/api/v1/ops/workstream."):
                value = {}
            else:
                self.respond({"ok": False, "error": "not served"})
                return
            self.respond(
                {
                    "ok": True,
                    "meta": {"api_version": "v1", "registry_digest": DIGEST},
                    "result": {"value": value},
                }
            )

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    serving = threading.Thread(target=server.serve_forever, daemon=True)
    serving.start()
    terminal = NativeTerminal(
        server,
        [],
        task_id=None,
        arguments=(
            "--local-runtime",
            "--local-model",
            "test:model",
            "--workspace-root",
            str(root),
        ),
    )
    try:
        terminal.wait_until(lambda: " ready " in terminal.shown())
        yield terminal, calls, root
    finally:
        if terminal.process.poll() is None:
            terminal.send(b"\x03")
            terminal.process.wait(timeout=10)
        terminal.close()
        server.shutdown()
        serving.join(timeout=5)
        server.server_close()


@pytest.mark.spec("TUIG-RUNTIME-R013.2")
def test_pty_session_shows_a_harness_checkpoint_and_records_exit(workstream_terminal):
    terminal, calls, root = workstream_terminal
    # The screen shows the served checkpoint before the first prompt.
    terminal.wait_until(lambda: CHECKPOINT in terminal.shown())
    assert CHECKPOINT in terminal.shown()
    assert "This conversation is not kept after you leave." in terminal.shown()

    terminal.send(b"\x03")
    assert terminal.process.wait(timeout=10) == 0
    termios = pytest.importorskip("termios")
    assert termios.tcgetattr(terminal.master) == terminal.original_terminal

    posts = [(path, body) for (method, path, body) in calls if method == "POST"]
    assert [path for path, _ in posts] == [
        "/api/v1/ops/workstream.attach",
        "/api/v1/ops/workstream.checkpoint",
        "/api/v1/ops/workstream.detach",
    ]
    attach, checkpoint, detach = (body for _, body in posts)
    assert attach["harness"] == "tuig"
    assert attach["workspace_root"] == str(root)
    session_id = attach["harness_session_id"]
    assert len(session_id) == 32
    assert all(character in "0123456789abcdef" for character in session_id)
    # One exit checkpoint and one detach, bound to the same session identity.
    assert checkpoint["trigger"] == "exit"
    assert checkpoint["summary"] == "Terminal session ended."
    assert checkpoint["run_ids"] == []
    assert checkpoint["harness_session_id"] == session_id
    assert detach["harness_session_id"] == session_id
    # The terminal reached the controlled gateway alone: every operation
    # preceded by its registry read and nothing else contacted.
    gets = [path for (method, path, _) in calls if method == "GET"]
    assert gets == ["/api/v1/registry"] * 3
