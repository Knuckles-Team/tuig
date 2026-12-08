"""Full presentation qualification against the compiled binary.

The row retains full served parity and release performance receipts, so
this journey qualifies the compiled terminal itself: the keyboard-only
path, confirmation focus restoration, the NO_COLOR contract against the
registered theme, and a screen that never animates without input.
"""

import json
import os
import threading
import time
from collections.abc import Iterator
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

import pytest

from tests.test_native_public_details_pty import NativeTerminal

pytestmark = [
    pytest.mark.spec("TUIG-RUNTIME-R008.2.3.2.2.2.2.2"),
    pytest.mark.skipif(
        not os.environ.get("TUI_NATIVE_TEST_BINARY"),
        reason="Set TUI_NATIVE_TEST_BINARY to the current compiled executable",
    ),
]


def painted_cells(terminal: NativeTerminal) -> set[tuple[Any, Any]]:
    """The foreground/background pairs the renderer actually painted."""
    return {
        (cell.fg, cell.bg)
        for line in terminal.screen.buffer.values()
        for cell in line.values()
        if cell.fg not in (None, "default") or cell.bg not in (None, "default")
    }


@contextmanager
def presentation_server() -> Iterator[
    tuple[ThreadingHTTPServer, list[tuple[str, dict[str, Any] | None, str | None]]]
]:
    requests: list[tuple[str, dict[str, Any] | None, str | None]] = []
    state = {"canceled": False}

    class Handler(BaseHTTPRequestHandler):
        def respond(self, value: dict[str, Any], status: int = 200) -> None:
            payload = json.dumps(value).encode()
            self.send_response(status)
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            try:
                self.wfile.write(payload)
            except (BrokenPipeError, ConnectionResetError):
                pass

        def do_GET(self) -> None:
            requests.append((self.path, None, self.headers.get("Authorization")))
            self.respond({"name": "Presentation fixture"})

        def do_POST(self) -> None:
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            requests.append((self.path, body, self.headers.get("Authorization")))
            method = body.get("method")
            if method == "tasks/cancel":
                state["canceled"] = True
                rendered = "canceled"
            elif method == "message/send":
                rendered = "submitted"
            else:
                rendered = "canceled" if state["canceled"] else "working"
            task: dict[str, Any] = {
                "kind": "task",
                "id": "presentation-task",
                "contextId": "presentation-context",
                "metadata": {"arbora": {"runId": "presentation-run"}},
                "status": {"state": rendered},
            }
            if rendered == "working":
                task["artifacts"] = [
                    {"parts": [{"kind": "text", "text": "Presentation answer"}]}
                ]
            self.respond({"jsonrpc": "2.0", "id": body["id"], "result": task})

        def log_message(self, *_args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield server, requests
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)


def cancels(requests: list[tuple[str, dict[str, Any] | None, str | None]]) -> int:
    return sum(
        1
        for _, body, _ in requests
        if body is not None and body.get("method") == "tasks/cancel"
    )


def test_full_presentation_qualification() -> None:
    with presentation_server() as (server, requests):
        dark = NativeTerminal(server, requests, task_id=None)
        try:
            dark.wait_until(lambda: "Compose one task" in dark.shown())
            # NO_COLOR: the registered theme paints nothing.
            assert not painted_cells(dark)

            # Keyboard parity: the whole journey runs on the keyboard.
            dark.send("presentation draft λ".encode())
            dark.wait_until(lambda: "presentation draft λ" in dark.shown())
            dark.send(b"\x1b")
            dark.wait_until(lambda: "Compose one task" not in dark.shown())
            dark.send(b"p")
            dark.wait_until(lambda: "Compose one task" in dark.shown())
            assert "presentation draft λ" in dark.shown()
            dark.send(b"\r")
            dark.wait_until(lambda: "State: working" in dark.shown())

            # Confirmation focus restoration: dismissing the confirmation
            # returns keyboard control to the task view, which reopens it.
            dark.send(b"x")
            dark.wait_until(lambda: "Cancel selected remote task?" in dark.shown())
            dark.send(b"n")
            dark.wait_until(lambda: "Cancel selected remote task?" not in dark.shown())
            assert "State: working" in dark.shown()
            assert cancels(requests) == 0, "a dismissal must not cancel"
            dark.send(b"x")
            dark.wait_until(lambda: "Cancel selected remote task?" in dark.shown())
            dark.send(b"y")
            dark.wait_until(lambda: "State: canceled" in dark.shown())
            assert cancels(requests) == 1

            # Reduced motion: without input the screen never animates.
            # The cancel's final frame (a detail focus request revealing
            # its region) may still land, so wait for two consecutive
            # identical samples before the quiet check; a real animation
            # keeps changing and still fails the final assertion.
            previous = dark.shown()
            for _ in range(4):
                deadline = time.monotonic() + 0.25
                dark.wait_until(lambda: time.monotonic() >= deadline)
                current = dark.shown()
                if current == previous:
                    break
                previous = current
            quiet = time.monotonic() + 1.0
            dark.wait_until(lambda: time.monotonic() >= quiet)
            assert dark.shown() == previous, "the screen animated without input"
            dark.quit()
        finally:
            dark.close()

        # The same content renders with theme colors once NO_COLOR is unset.
        bright = NativeTerminal(server, requests, task_id=None, no_color=False)
        try:
            bright.wait_until(lambda: "Compose one task" in bright.shown())
            assert painted_cells(bright), "the registered theme must paint"
            assert "Compose one task" in bright.shown()
            # The composer is modal: 'q' would type into it, so review the
            # session view first and quit from there.
            bright.send(b"\x1b")
            bright.wait_until(lambda: "Compose one task" not in bright.shown())
            bright.quit()
        finally:
            bright.close()
