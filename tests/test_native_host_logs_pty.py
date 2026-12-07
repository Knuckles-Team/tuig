"""The compiled terminal opens one host-log view from `l` and Ctrl+V, gated by the served receipt."""

import json
import os
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

import pytest

from tests.test_native_public_details_pty import NativeTerminal

pytestmark = [
    pytest.mark.spec("TUIG-RUNTIME-R002.4"),
    pytest.mark.skipif(
        not os.environ.get("TUI_NATIVE_TEST_BINARY"),
        reason="Set TUI_NATIVE_TEST_BINARY to an explicitly built native executable",
    ),
]

TASK_ID = "work-item:" + "c" * 64
REFUSED = "Host logs unavailable. Authenticated host access is required."
RECORD_ONE = "[1765000000.5 info host=host-1 seq=1 request=req-1] first redacted line"
RECORD_TWO = "[1765000001.5 warn host=host-1 seq=2 request=req-2] [31mliteral redacted"

# A far-future lease keeps the served binding valid for the whole journey.
EXPIRES_AT_MS = 4102444800000


def receipt(port: int, mode: str) -> dict[str, Any]:
    value: dict[str, Any] = {
        "version": 1,
        "log_ref": "opaque-log-ref",
        "host_instance": "host-1",
        "endpoint": f"http://127.0.0.1:{port}/",
        "workspace": "/fixture",
        "tenant": "tenant-1",
        "principal": "principal-1",
        "session_ref": "session-1",
        "policy_revision": "policy-1",
        "grant_revision": "grant-1",
        "expires_at_ms": EXPIRES_AT_MS,
        "interface_mode": "both",
        "web_logs": True,
        "ready": True,
        "source_generations": ["host-1"],
    }
    if mode == "web":
        value["interface_mode"] = "web"
    elif mode == "preference-false":
        value["web_logs"] = False
    elif mode == "preference-missing":
        del value["web_logs"]
    return value


BATCH = {
    "version": 2,
    "records": [
        {
            "host_instance": "host-1",
            "sequence": 1,
            "request": "req-1",
            "timestamp": 1765000000.5,
            "severity": "info",
            "message": "first redacted line",
        },
        {
            "host_instance": "host-1",
            "sequence": 2,
            "request": "req-2",
            "timestamp": 1765000001.5,
            "severity": "warn",
            "message": "\u001b[31mliteral redacted\u0007",
        },
    ],
    "gap": False,
    "cursor": None,
}


@pytest.mark.spec("TUIG-RUNTIME-R002.4")
def test_l_and_ctrl_v_open_one_log_view() -> None:
    requests: list[tuple[str, dict[str, Any] | None, str | None]] = []
    state: dict[str, Any] = {"mode": "served", "port": 0}

    class Handler(BaseHTTPRequestHandler):
        def respond(self, body: dict[str, Any], status: int = 200) -> None:
            raw = json.dumps(body).encode()
            self.send_response(status)
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def do_GET(self) -> None:
            requests.append((self.path, None, self.headers.get("Authorization")))
            self.respond({"api_version": "v1", "registry_digest": "fixture", "ops": []})

        def do_POST(self) -> None:
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            requests.append((self.path, body, self.headers.get("Authorization")))
            if self.path == "/a2a":
                self.respond(
                    {
                        "jsonrpc": "2.0",
                        "id": body["id"],
                        "result": {
                            "kind": "task",
                            "id": TASK_ID,
                            "contextId": "context-logs",
                            "status": {"state": "completed"},
                            "metadata": {"arbora": {"runId": "run-logs"}},
                            "artifacts": [
                                {"parts": [{"kind": "text", "text": "Log answer"}]}
                            ],
                        },
                    }
                )
            elif self.path == "/host/logs/reference":
                self.respond(receipt(state["port"], state["mode"]))
            elif self.path == "/host/logs/read":
                self.respond(BATCH)
            else:
                self.respond({"error": "not served"}, status=404)

        def log_message(self, fmt: str, *args: Any) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    state["port"] = server.server_port
    serving = threading.Thread(target=server.serve_forever, daemon=True)
    serving.start()
    terminal = NativeTerminal(
        server, requests, task_id=TASK_ID, bearer_token="fixture-token"
    )

    def paths() -> list[str]:
        return [path for path, _, _ in requests]

    def reads() -> list[dict[str, Any] | None]:
        return [
            body
            for path, body, _ in requests
            if path == "/host/logs/read" and body is not None
        ]

    def references() -> int:
        return paths().count("/host/logs/reference")

    try:
        terminal.wait_until(lambda: f"Task ID: {TASK_ID}" in terminal.shown())

        # `l` opens the one log view from the served receipt.
        terminal.send(b"l")
        terminal.wait_until(
            lambda: (
                "Host logs | Escape: close" in terminal.shown()
                and RECORD_ONE in terminal.shown()
            )
        )
        assert RECORD_TWO in terminal.shown(), "terminal controls are stripped, text stays literal"
        assert "\u001b" not in terminal.shown()
        assert references() == 1
        assert reads(), "the bound receipt reads its own reference"
        assert all(
            body
            == {
                "version": 2,
                "log_ref": "opaque-log-ref",
                "cursor": None,
                "limit": 128,
            }
            for body in reads()
        )
        assert all(auth == "Bearer fixture-token" for _, _, auth in requests)

        # Escape closes the same view; Ctrl+V reopens it with identical content.
        terminal.send(b"\x1b")
        terminal.wait_until(lambda: "Host logs | Escape: close" not in terminal.shown())
        terminal.send(b"\x16")
        terminal.wait_until(
            lambda: (
                "Host logs | Escape: close" in terminal.shown()
                and RECORD_ONE in terminal.shown()
                and RECORD_TWO in terminal.shown()
            )
        )
        terminal.send(b"\x1b")
        terminal.wait_until(lambda: "Host logs | Escape: close" not in terminal.shown())
        terminal.send(b"\x1b")
        terminal.wait_until(lambda: f"Task ID: {TASK_ID}" in terminal.shown())

        # A served web-only receipt, a false preference and a missing
        # preference each refuse through the real selector with zero reads.
        settled = len(reads())
        for index, mode in enumerate(("web", "preference-false", "preference-missing")):
            state["mode"] = mode
            terminal.send(b"l")
            terminal.wait_until(lambda: REFUSED in terminal.shown())
            assert reads() == reads()[:settled], "an unbound preference reads nothing"
            assert references() == 3 + index
            terminal.send(b"\x1b")
            terminal.wait_until(lambda: f"Task ID: {TASK_ID}" in terminal.shown())

        # Chat keeps working: the terminal quits cleanly after the refusals.
        terminal.quit()
    finally:
        terminal.close()
        server.shutdown()
        serving.join(timeout=5)
        server.server_close()

    rpc = [body for path, body, _ in requests if path == "/a2a" and body]
    assert len(rpc) == 1 and rpc[0]["method"] == "tasks/get"
