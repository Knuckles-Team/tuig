"""TUIG-RUNTIME-R041: what the compiled window costs at rest and at its start."""

import os
import time
from functools import partial
from pathlib import Path

import pytest

from tests.native_terminal import NativeTerminal, StandInArbora, window

pytestmark = pytest.mark.skipif(
    not os.environ.get("TUI_NATIVE_TEST_BINARY"),
    reason="Set TUI_NATIVE_TEST_BINARY to an explicitly built native executable",
)

FIRST_FRAME_SECONDS = 0.1
MEMORY_KIB = 25 * 1024
THREADS = 6
# One hundredth of one core, measured over five seconds.
REST_SECONDS = 0.05


def answer(arbora: StandInArbora, session: str, text: str) -> None:
    arbora.text(session, f"**{text}** " + "a line of the answer\n\n" * 200)


def private_kib(pid: int) -> int:
    rows = Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines()
    return sum(int(row.split()[1]) for row in rows if row.startswith("Private_"))


def cpu_seconds(pid: int) -> float:
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


@pytest.mark.spec("TUIG-RUNTIME-R041.1")
def test_first_frame_rest_memory_and_threads(
    record_property: pytest.RecordProperty,
) -> None:
    starts = []
    for _ in range(5):
        arbora = StandInArbora(answer)
        started = time.monotonic()
        terminal = NativeTerminal(arbora.server, [])
        try:
            terminal.wait_for("\u2500" * 100)
            starts.append(time.monotonic() - started)
        finally:
            terminal.close()
            arbora.close()
    record_property("first_frame_seconds", min(starts))
    # The quickest of five is the program; the others are also the machine.
    assert min(starts) < FIRST_FRAME_SECONDS, starts
    with window(answer) as (terminal, arbora):

        def sent(count: int) -> bool:
            return len(arbora.messages()) == count

        for tab in range(1, 11):
            if tab > 1:
                terminal.send(b"\x14")
                terminal.wait_until(lambda: " ready " in terminal.shown())
            terminal.send(f"tab {tab}\r".encode())
            terminal.wait_until(partial(sent, tab))
            terminal.wait_until(
                lambda: " ready " in terminal.shown() and "a line" in terminal.shown()
            )
        pid = terminal.process.pid
        time.sleep(1)
        before, frames = cpu_seconds(pid), len(terminal.raw)
        time.sleep(5)
        spent, memory = cpu_seconds(pid) - before, private_kib(pid)
        threads = len(list(Path(f"/proc/{pid}/task").iterdir()))
        record_property("rest_cpu_seconds", spent)
        record_property("private_kib", memory)
        record_property("threads", threads)
        print(f"first {min(starts):.3f} s, rest {spent} s, {memory} KiB, {threads} threads")
        assert spent <= REST_SECONDS
        assert len(terminal.raw) == frames
        assert memory < MEMORY_KIB
        assert threads <= THREADS
        terminal.send(b"\x1b1")
        terminal.wait_until(lambda: "tab 1" in terminal.shown())
        terminal.quit()
