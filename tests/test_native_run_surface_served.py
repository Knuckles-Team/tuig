"""The compiled terminal renders the served run surface through its real client."""

import json
import os
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

import pytest

from tests.test_native_public_details_pty import NativeTerminal

pytestmark = [
    pytest.mark.spec("TUIG-RUNTIME-R010.6"),
    pytest.mark.skipif(
        not os.environ.get("TUI_NATIVE_TEST_BINARY"),
        reason="Set TUI_NATIVE_TEST_BINARY to an explicitly built native executable",
    ),
]

TASK_ID = "work-item:" + "b" * 64
RUN_ID = "run-surface"
DIGEST = "run-surface-fixture"

PLAN = {
    "availability": "available",
    "snapshot": {
        "run_id": RUN_ID,
        "revision": 7,
        "observed_at": "2020-01-01T00:00:00Z",
        "expires_at": "2099-01-01T00:00:00Z",
        "items": [
            {"text": "inspect the served surface", "status": "in_progress"},
            {"text": "compare the rendered fields", "status": "pending"},
        ],
    },
}

SUMMARY = {
    "availability": "available",
    "run_id": RUN_ID,
    "peak_context_tokens": 44,
    "context_budget_tokens": 128000,
    "cost_usd": 0.25,
    "termination_reason": "final_answer",
    "harness_config_ref": "decision-9",
    "harness_config": {
        "context_policy": "recorded-policy",
        "plan_scaffold": "recorded-scaffold",
        "action_space": "recorded-actions",
    },
    "current_plan": PLAN,
}

TASK = {
    "kind": "task",
    "id": TASK_ID,
    "contextId": "context-surface",
    "status": {"state": "completed"},
    "metadata": {"arbora": {"runId": RUN_ID}},
    "artifacts": [{"parts": [{"kind": "text", "text": "Served answer"}]}],
}


@pytest.mark.spec("TUIG-RUNTIME-R010.6")
def test_run_surface_end_to_end() -> None:
    requests: list[tuple[str, dict[str, Any] | None, str | None]] = []
    state = {"refuse": False}

    class Handler(BaseHTTPRequestHandler):
        def respond(self, body: dict[str, Any], status: int = 200) -> None:
            raw = json.dumps(body).encode()
            self.send_response(status)
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def do_GET(self) -> None:
            requests.append((self.path, None, self.headers.get("Authorization")))
            self.respond(
                {
                    "api_version": "v1",
                    "registry_digest": DIGEST,
                    "ops": [{"id": "runs.get"}],
                }
            )

        def do_POST(self) -> None:
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            requests.append((self.path, body, self.headers.get("Authorization")))
            if self.path == "/a2a":
                self.respond({"jsonrpc": "2.0", "id": body["id"], "result": TASK})
            elif self.path == "/api/v1/ops/runs.get":
                if state["refuse"]:
                    self.respond({"error": "denied"}, status=403)
                else:
                    self.respond(
                        {
                            "ok": True,
                            "meta": {
                                "api_version": "v1",
                                "registry_digest": DIGEST,
                            },
                            "result": {"value": SUMMARY},
                        }
                    )
            else:
                self.respond({"error": "not served"}, status=404)

        def log_message(self, fmt: str, *args: Any) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    serving = threading.Thread(target=server.serve_forever, daemon=True)
    serving.start()
    terminal = NativeTerminal(server, requests, task_id=TASK_ID, bearer_token="fixture-token")
    try:
        terminal.wait_until(lambda: f"Task ID: {TASK_ID}" in terminal.shown())

        # The production UI reads every field through the served operation.
        terminal.send(b"i")
        terminal.wait_until(
            lambda: (
                "Run inspector (read-only)" in terminal.shown()
                and "Peak context tokens: 44" in terminal.shown()
                and "Context budget tokens: 128000" in terminal.shown()
                and "Per-run cost (USD): 0.25" in terminal.shown()
                and "Termination reason: Final answer" in terminal.shown()
                and "decision-9" in terminal.shown()
                and "recorded-policy" in terminal.shown()
                and "Current plan revision: 7" in terminal.shown()
                and "[in_progress] inspect the served surface" in terminal.shown()
                and "[pending] compare the rendered fields" in terminal.shown()
            )
        )

        # A denied read after success clears every prior protected value and
        # the UI stays responsive without fabricated data. The refresh clears
        # the panel immediately and then re-reads, so wait for the denied
        # read itself to reach the gateway before leaving the panel.
        state["refuse"] = True
        terminal.send(b"r")
        terminal.wait_until(lambda: "Run inspector unavailable" in terminal.shown())
        terminal.wait_until(
            lambda: sum(
                1
                for path, body, _ in requests
                if path == "/api/v1/ops/runs.get" and body
            )
            == 2
        )
        shown = terminal.shown()
        assert "Peak context tokens: 44" not in shown
        assert "Current plan revision: 7" not in shown
        assert "[in_progress] inspect the served surface" not in shown
        assert "decision-9" not in shown

        terminal.send(b"\x1b")
        terminal.wait_until(lambda: f"Task ID: {TASK_ID}" in terminal.shown())
        terminal.quit()
    finally:
        terminal.close()
        server.shutdown()
        serving.join(timeout=5)
        server.server_close()

    rpc = [body for path, body, _ in requests if path == "/a2a" and body]
    assert len(rpc) == 1 and rpc[0]["method"] == "tasks/get"
    reads = [
        body
        for path, body, _ in requests
        if path == "/api/v1/ops/runs.get" and body
    ]
    assert len(reads) == 2
    assert all(
        body == {"run_id": RUN_ID, "task_id": TASK_ID} for body in reads
    )
    # Every operation dispatch was preceded by its registry read and carried
    # the caller credential; no other operation was contacted.
    paths = [path for path, _, _ in requests]
    assert paths.count("/api/v1/registry") >= 2
    for index, (path, body, auth) in enumerate(requests):
        if body is not None and path.startswith("/api/v1/ops/"):
            assert any(
                earlier == "/api/v1/registry" for earlier in paths[:index]
            ), "operation without a registry read"
        if path.startswith("/api/v1/ops/") or path == "/a2a":
            assert auth == "Bearer fixture-token"
    assert not {path for path, _, _ in requests} - {
        "/api/v1/registry",
        "/a2a",
        "/api/v1/ops/runs.get",
    }
