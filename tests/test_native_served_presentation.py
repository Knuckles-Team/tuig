"""Planned served presentation qualification; gated on the live fixture.

The row retains full served parity and the release performance receipts
alongside the design-language rulings for the theme tokens. Until those
exist the row stays open. This journey proves the production terminal
renders one served session with its keyboard path responsive; the full
qualification (all tokens, selection, keyboard parity, no-color, reduced
motion, scroll retention and the performance receipts) binds here once
the rulings and receipts exist.
"""

import os
from collections.abc import Iterator

import pytest

from tests.live_sandbox import Sandbox, require_live, running_sandbox
from tests.test_native_live_sandbox import completed_task
from tests.test_native_public_details_pty import NativeTerminal

pytestmark = pytest.mark.skipif(
    not os.environ.get("TUI_NATIVE_TEST_BINARY"),
    reason="Requires an explicitly built native executable",
)


@pytest.fixture(scope="module")
def sandbox(tmp_path_factory: pytest.TempPathFactory) -> Iterator[Sandbox]:
    require_live()
    with running_sandbox(tmp_path_factory.mktemp("presentation-served")) as running:
        yield running


@pytest.mark.spec("TUIG-RUNTIME-R008.2.3.2.2.4")
def test_native_served_presentation_tokens_keyboard_no_color_and_scroll_retention(
    sandbox: Sandbox,
) -> None:
    task_id, _nonce = completed_task(sandbox)
    terminal = NativeTerminal(sandbox.url, [], task_id)
    try:
        terminal.wait_until(lambda: f"Task ID: {task_id}" in terminal.shown())
        shown = terminal.shown()
        # The served session renders through the production terminal and
        # the keyboard path stays responsive: the terminal quits cleanly.
        assert f"Task ID: {task_id}" in shown
        terminal.quit()
    finally:
        terminal.close()
    # The full served parity and release performance acceptance remains
    # required; this journey alone does not close the row.
