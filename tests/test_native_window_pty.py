"""The window of the compiled program in a real terminal, at a stand-in Arbora."""

import base64
import os
import re
import time
from pathlib import Path

import pytest

from tests.native_terminal import NativeTerminal, StandInArbora, termios, window

ROOT = Path(__file__).parents[1]
SOURCE = ROOT / "native" / "tuig" / "src"

pytestmark = pytest.mark.skipif(
    not os.environ.get("TUI_NATIVE_TEST_BINARY"),
    reason="Set TUI_NATIVE_TEST_BINARY to an explicitly built native executable",
)

CODE = "```python\ndef total(cart):\n    return sum(cart)\n```\n"


def echo(arbora: StandInArbora, session: str, text: str) -> None:
    arbora.text(session, f"# Answer\n\nYou said **{text}**.\n\n{CODE}")


def hold(arbora: StandInArbora, session: str, text: str) -> None:
    arbora.text(session, f"Working on {text}")
    arbora.stopped.wait(timeout=30)


def colours(terminal: NativeTerminal) -> set[str]:
    screen = terminal.screen
    cells = [cell for row in screen.buffer.values() for cell in row.values()]
    return {cell.fg for cell in cells if cell.data.strip()} | {cell.bg for cell in cells}


@pytest.mark.spec("TUIG-RUNTIME-R012.1.3", "TUIG-RUNTIME-R029")
def test_a_draft_is_kept_and_sent_once_as_it_was_written() -> None:
    with window(echo) as (terminal, arbora):
        terminal.send(b"\r")
        terminal.send("café".encode())
        terminal.wait_until(lambda: "café" in terminal.shown())
        terminal.send(b"\x1b[200~\r\nsecond line\x1b[201~")
        terminal.wait_until(lambda: "second line" in terminal.shown())
        assert arbora.messages() == [], "a pasted line break sends nothing"
        # Another tab does not cost the draft.
        terminal.send(b"\x14")
        terminal.wait_until(lambda: "second line" not in terminal.shown())
        terminal.send(b"\x1b1")
        terminal.wait_until(lambda: "second line" in terminal.shown())
        terminal.send(b"\r\r\r")
        terminal.wait_until(
            lambda: "You said café" in terminal.shown() and " ready " in terminal.shown()
        )
        assert arbora.messages() == ["café\nsecond line"]
        terminal.quit()
        assert all(caller is None for _, _, caller in arbora.requests)


@pytest.mark.spec("TUIG-RUNTIME-R012.1.3")
@pytest.mark.parametrize("paste", [b"\x1b[31mq\r", b"\x03x\r"])
def test_a_paste_controls_nothing(paste: bytes) -> None:
    with window(echo) as (terminal, arbora):
        terminal.send(b"\x1b[200~" + paste + b"\x1b[201~")
        terminal.send(b"still here")
        terminal.wait_until(lambda: "still here" in terminal.shown())
        assert terminal.process.poll() is None
        assert arbora.messages() == []
        terminal.send(b"\r")
        terminal.wait_until(lambda: len(arbora.messages()) == 1)
        assert "\x1b" not in arbora.messages()[0] and "\x03" not in arbora.messages()[0]


@pytest.mark.spec("TUIG-RUNTIME-R034.1")
def test_a_turn_is_stopped_and_the_next_one_goes_on() -> None:
    with window(hold) as (terminal, arbora):
        terminal.send(b"a long task\r")
        terminal.wait_until(lambda: "Working on a long task" in terminal.shown())
        assert " works " in terminal.shown()
        terminal.send(b"\x1b")
        terminal.wait_until(lambda: " ready " in terminal.shown())
        cancels = [f for f in arbora.frames if f.get("method") == "session/cancel"]
        assert len(cancels) == 1
        terminal.send(b"another\r")
        terminal.wait_until(lambda: "Working on another" in terminal.shown())
        terminal.send(b"\x03\x03")
        assert terminal.process.wait(timeout=10) == 0
        assert termios.tcgetattr(terminal.master) == terminal.original_terminal


@pytest.mark.spec("TUIG-RUNTIME-R029")
def test_a_cut_connection_comes_back_with_the_conversation() -> None:
    with window(hold) as (terminal, arbora):
        terminal.send(b"a task\r")
        terminal.wait_until(lambda: "Working on a task" in terminal.shown())
        arbora.cut()
        terminal.wait_until(lambda: "What was said before." in terminal.shown())
        assert "Working on a task" not in terminal.shown()
        assert arbora.messages() == ["a task"], "nothing is sent a second time"
        loads = [f for f in arbora.frames if f.get("method") == "session/load"]
        assert loads[0]["params"]["sessionId"] == "s1"
        terminal.quit()


@pytest.mark.spec("TUIG-RUNTIME-R031")
def test_a_command_waits_for_its_yes(tmp_path: Path) -> None:
    replies = []

    def run(arbora: StandInArbora, session: str, _text: str) -> None:
        command = {"sessionId": session, "command": "touch made; echo done"}
        replies.append(arbora.ask("terminal/create", command))
        # What still runs at the end of a turn is stopped, so the turn waits for it.
        made = {"sessionId": session, "terminalId": replies[0]["result"]["terminalId"]}
        replies.append(arbora.ask("terminal/wait_for_exit", made))

    with window(run, str(tmp_path)) as (terminal, _arbora):
        terminal.send(b"make it\r")
        terminal.wait_until(lambda: "touch made; echo done" in terminal.shown())
        assert not (tmp_path / "made").exists()
        # Enter alone, and a letter in the message box, are no yes.
        terminal.send(b"\r")
        terminal.send(b"y")
        terminal.wait_until(lambda: "> y" in terminal.shown() or " y" in terminal.shown())
        assert replies == []
        # A question has to be on the screen for a moment before an answer counts.
        time.sleep(0.5)
        terminal.send(b"\x7f\t")
        terminal.wait_until(lambda: "Left/Right choose" in terminal.shown())
        terminal.send(b"y")
        terminal.wait_until(lambda: " ready " in terminal.shown())
        assert (tmp_path / "made").exists()
        assert replies[1]["result"]["exitCode"] == 0


@pytest.mark.spec("TUIG-RUNTIME-R012.1.3", "TUIG-RUNTIME-R034.1")
def test_a_new_size_keeps_the_draft_and_leaving_restores_the_terminal() -> None:
    with window(echo) as (terminal, arbora):
        terminal.send("Draft λ".encode())
        terminal.wait_until(lambda: "Draft λ" in terminal.shown())
        for size in [(12, 40), (40, 100), (6, 20), (40, 100)]:
            terminal.resize(*size)
            terminal.wait_until(lambda: "Draft λ" in terminal.shown())
        terminal.send(b"\x03")
        terminal.quit()
        assert arbora.messages() == []


@pytest.mark.spec("TUIG-RUNTIME-R037.1")
def test_an_answer_is_copied_and_every_action_is_listed() -> None:
    with window(echo) as (terminal, _arbora):
        terminal.send(b"hello\r")
        terminal.wait_until(lambda: "You said hello" in terminal.shown())
        terminal.send(b"/copy\r")
        terminal.wait_until(lambda: b"\x1b]52;c;" in terminal.raw)
        found = re.search(rb"\x1b\]52;c;([A-Za-z0-9+/=]+)\x07", terminal.raw)
        assert found and b"You said **hello**" in base64.b64decode(found[1])
        terminal.send(b"/")
        terminal.wait_until(lambda: "/sessions" in terminal.shown())
        assert "/model" in terminal.shown() and "/bypass" in terminal.shown()


@pytest.mark.spec("TUIG-RUNTIME-R015.42.2", "TUIG-RUNTIME-R008.2.3.2.2.2.2.2")
def test_the_palette_follows_the_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    constants = dict(
        re.findall(
            r"pub const (\w+): u32 = 0x([0-9a-f]{6});",
            (SOURCE / "theme_tokens.rs").read_text(),
        )
    )
    ground = constants["CANOPY_BACKGROUND"]
    monkeypatch.setenv("COLORTERM", "truecolor")
    for theme, is_canopy in [("canopy", True), ("not-a-theme", True), ("nord", False)]:
        monkeypatch.setenv("AGENT_THEME", theme)
        with window(echo, no_color=False) as (terminal, _arbora):
            terminal.send(b"hi\r")
            terminal.wait_for("You said hi")
            found = colours(terminal)
            assert (ground in found) is is_canopy, (theme, found)
            assert len(found) > 6, "text, code, headings and states differ"
    with window(echo, no_color=True) as (terminal, _arbora):
        terminal.send(b"hi\r")
        terminal.wait_until(lambda: "You said hi" in terminal.shown())
        assert colours(terminal) == {"default"}


@pytest.mark.spec("TUIG-RUNTIME-R029")
def test_an_arbora_that_is_not_there_is_named() -> None:
    arbora = StandInArbora(echo)
    # A connection is refused before it is made, so there is no ready window to wait for.
    arbora.server.shutdown()
    arbora.server.server_close()
    terminal = NativeTerminal(arbora.server, [])
    try:
        terminal.wait_until(lambda: "No Arbora answers at http://" in terminal.shown())
        terminal.send(b"\x03")
        assert terminal.process.wait(timeout=10) == 0
    finally:
        terminal.close()
