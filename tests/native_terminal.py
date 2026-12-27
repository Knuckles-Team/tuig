"""The compiled program in a real terminal, and a stand-in Arbora for it to work with."""

import codecs
import json
import os
import queue
import select
import signal
import subprocess
import threading
import time
from collections import deque
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

import pytest

pty = pytest.importorskip("pty")
termios = pytest.importorskip("termios")
pyte = pytest.importorskip("pyte")


class NativeTerminal:
    """Drive the real executable through a PTY and inspect its rendered cells."""

    def __init__(
        self,
        server: ThreadingHTTPServer | str,
        requests: list[tuple[str, dict[str, Any] | None, str | None]],
        task_id: str | None = None,
        *,
        no_color: bool = True,
        size: tuple[int, int] = (40, 100),
        arguments: tuple[str, ...] = (),
        bearer_token: str | None = None,
    ) -> None:
        self.requests = requests
        self.raw = b""
        self.trace: deque[tuple[str, object]] = deque(maxlen=64)
        self.master, slave = pty.openpty()
        termios.tcsetwinsize(slave, size)
        self.original_terminal = termios.tcgetattr(slave)
        environment = {
            **os.environ,
            "TERM": "xterm-256color",
            "NO_COLOR": "1" if no_color else "",
            "AGENT_URL": (
                server if isinstance(server, str)
                else f"http://127.0.0.1:{server.server_port}"
            ),
            "AGENT_AUTH_MODE": "bearer" if bearer_token is not None else "none",
            "HTTP_PROXY": "http://127.0.0.1:1",
            "HTTPS_PROXY": "http://127.0.0.1:1",
        }
        environment.pop("AGENT_BEARER_TOKEN", None)
        if bearer_token is not None:
            environment["AGENT_BEARER_TOKEN"] = bearer_token
            environment["NO_PROXY"] = "localhost,127.0.0.1,::1"
            environment["no_proxy"] = "localhost,127.0.0.1,::1"
        environment.pop("AGENT_TASK_ID", None)
        if task_id is not None:
            environment["AGENT_TASK_ID"] = task_id
        try:
            self.process = subprocess.Popen(
                [os.environ["TUI_NATIVE_TEST_BINARY"], *arguments],
                stdin=slave,
                stdout=slave,
                stderr=slave,
                env=environment,
            )
        finally:
            os.close(slave)
        self.screen = pyte.Screen(size[1], size[0])
        self.stream = pyte.Stream(self.screen)
        self.decoder = codecs.getincrementaldecoder("utf-8")("replace")

    def shown(self) -> str:
        return "\n".join(self.screen.display)

    def send(self, keys: bytes) -> None:
        self.trace.append(("send", keys))
        assert os.write(self.master, keys) == len(keys), "Incomplete PTY input write"

    @contextmanager
    def stopped(self) -> Iterator[None]:
        """Queue concurrent readiness without letting the child drain either input."""
        self.trace.append(("stop", self.process.pid))
        os.kill(self.process.pid, signal.SIGSTOP)
        try:

            def child_stopped() -> bool:
                pid, status = os.waitpid(self.process.pid, os.WUNTRACED | os.WNOHANG)
                return pid == self.process.pid and os.WIFSTOPPED(status)

            self.wait_until(child_stopped)
            yield
        finally:
            self.trace.append(("continue", self.process.pid))
            try:
                os.kill(self.process.pid, signal.SIGCONT)
            except ProcessLookupError:
                pass

    def wait_for(self, text: str) -> None:
        self.wait_until(lambda: text in self.shown())

    def wait_without(self, text: str) -> None:
        self.wait_until(lambda: text not in self.shown())

    def wait_until(self, predicate: Callable[[], bool]) -> None:
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            if predicate():
                return
            if self.process.poll() is not None:
                pytest.fail(f"Native process exited early: {self.process.returncode}")
            if select.select([self.master], [], [], 0.05)[0]:
                raw = os.read(self.master, 65536)
                self.raw = (self.raw + raw)[-262144:]
                self.trace.append(("read", raw[-4096:]))
                if b"\x1b[6n" in raw:
                    self.send(b"\x1b[1;1R")
                self.stream.feed(self.decoder.decode(raw))
        pytest.fail(
            f"Terminal expectation timed out:\n{self.shown()}"
            f"\nRequests: {self.requests}"
            f"\nPTY events: {list(self.trace)}"
        )

    def resize(self, rows: int, columns: int, *, wait_for_frame: bool = True) -> None:
        self.trace.append(("resize", (rows, columns)))
        self.screen.resize(lines=rows, columns=columns)
        # pyte clips the old frame; without it, a rule over the width is from a new one.
        self.screen.erase_in_display(2)
        termios.tcsetwinsize(self.master, (rows, columns))
        os.kill(self.process.pid, signal.SIGWINCH)
        if not wait_for_frame:
            return
        self.wait_until(lambda: "\u2500" * columns in self.screen.display)

    def quit(self) -> None:
        """Leave when no turn runs, where one Ctrl+C is enough."""
        self.wait_until(lambda: " ready " in self.shown())
        self.send(b"\x03")
        assert self.process.wait(timeout=10) == 0
        assert termios.tcgetattr(self.master) == self.original_terminal

    def close(self) -> None:
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait(timeout=5)
        os.close(self.master)


class StandInArbora:
    """The coding door of an Arbora: HTTP requests and one stream of events per connection.

    ``turn`` runs beside the server for each message and says what the agent does.
    """

    def __init__(self, turn: Callable[["StandInArbora", str, str], None]) -> None:
        self.turn = turn
        self.requests: list[tuple[str, dict[str, Any] | None, str | None]] = []
        self.frames: list[dict[str, Any]] = []
        self.answers: queue.Queue[dict[str, Any]] = queue.Queue()
        self.streams: dict[str, queue.Queue[dict[str, Any] | None]] = {}
        self.stopped = threading.Event()
        self.pages: dict[str, dict[str, Any]] = {
            "/api/v1/ops/approvals.bypass.get": self.value({"on": False}),
        }
        door = self

        class Handler(BaseHTTPRequestHandler):
            def body(self) -> dict[str, Any] | None:
                raw = self.rfile.read(int(self.headers.get("Content-Length") or 0))
                return json.loads(raw) if raw else None

            def respond(self, status: int, value: dict[str, Any]) -> None:
                raw = json.dumps(value).encode()
                self.send_response(status)
                self.send_header("Content-Length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)

            def do_GET(self) -> None:
                events = door.streams[self.path.rsplit("/", 1)[-1]]
                self.send_response(200)
                self.send_header("Content-Type", "text/event-stream")
                self.end_headers()
                while (frame := events.get()) is not None:
                    data = f"event: message\ndata: {json.dumps(frame)}\n\n"
                    try:
                        self.wfile.write(data.encode())
                        self.wfile.flush()
                    except OSError:
                        return

            def do_DELETE(self) -> None:
                self.respond(200, {})

            def do_POST(self) -> None:
                body = self.body()
                caller = self.headers.get("Authorization")
                door.requests.append((self.path, body, caller))
                if self.path == "/api/acp/connections":
                    name = f"c{len(door.streams) + 1}"
                    door.streams[name] = queue.Queue()
                    self.respond(201, {"connectionId": name})
                elif self.path.startswith("/api/acp/connections/"):
                    self.respond(202, {})
                    assert body is not None
                    door.frame(body)
                elif self.path in door.pages:
                    self.respond(200, door.pages[self.path])
                else:
                    self.respond(404, {"error": "not served"})

            def log_message(self, *_args: object) -> None:
                pass

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()

    @staticmethod
    def value(value: dict[str, Any]) -> dict[str, Any]:
        return {"ok": True, "result": {"value": value}, "meta": {"api_version": "v1"}}

    def say(self, frame: dict[str, Any]) -> None:
        list(self.streams.values())[-1].put({"jsonrpc": "2.0", **frame})

    def note(self, session: str, update: dict[str, Any]) -> None:
        params = {"sessionId": session, "update": update}
        self.say({"method": "session/update", "params": params})

    def text(self, session: str, text: str) -> None:
        content = {"type": "text", "text": text}
        self.note(session, {"sessionUpdate": "agent_message_chunk", "content": content})

    def ask(self, method: str, params: dict[str, Any]) -> dict[str, Any]:
        """Ask the window for one step, and wait for its answer."""
        self.say({"id": 900 + self.answers.qsize(), "method": method, "params": params})
        return self.answers.get(timeout=30)

    def cut(self) -> None:
        """Break the newest connection without a word."""
        list(self.streams.values())[-1].put(None)

    def messages(self) -> list[str]:
        """Every message that a window sent, in order."""
        sent = [one for one in self.frames if one.get("method") == "session/prompt"]
        return [one["params"]["prompt"][0]["text"] for one in sent]

    def frame(self, frame: dict[str, Any]) -> None:
        self.frames.append(frame)
        method = frame.get("method")
        params = frame.get("params") or {}
        if method is None:
            self.answers.put(frame)
        elif method == "session/cancel":
            self.stopped.set()
        elif method == "session/prompt":
            self.stopped = threading.Event()
            threading.Thread(target=self.serve, args=(frame,), daemon=True).start()
        elif "id" in frame:
            sessions = sum(one.get("method") == "session/new" for one in self.frames)
            result = {
                "initialize": {"protocolVersion": 1},
                "session/new": {"sessionId": f"s{sessions}"},
            }.get(method, {})
            if method == "session/load":
                self.text(params["sessionId"], "What was said before.")
            self.say({"id": frame["id"], "result": result})

    def serve(self, frame: dict[str, Any]) -> None:
        params = frame["params"]
        self.turn(self, params["sessionId"], params["prompt"][0]["text"])
        reason = "cancelled" if self.stopped.is_set() else "end_turn"
        self.say({"id": frame["id"], "result": {"stopReason": reason}})

    def close(self) -> None:
        for events in self.streams.values():
            events.put(None)
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)


@contextmanager
def window(
    turn: Callable[[StandInArbora, str, str], None], *arguments: str, **options: Any
) -> Iterator[tuple[NativeTerminal, StandInArbora]]:
    """The compiled window at a stand-in Arbora, ready for the first message."""
    arbora = StandInArbora(turn)
    terminal = NativeTerminal(
        arbora.server, arbora.requests, arguments=arguments, **options
    )
    try:
        terminal.wait_until(lambda: " ready " in terminal.shown())
        yield terminal, arbora
    finally:
        terminal.close()
        arbora.close()
