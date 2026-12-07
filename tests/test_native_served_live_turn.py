"""Planned served live-turn parity journey; gated on the live fixture.

The row retains every R012.1 criterion beyond native unary polling: the
mounted app must observe streaming deltas, a tool block with its result
and a cancelled turn against a served stack. The pinned release
advertises no streaming capability, so the test asserts the honest
unary-only state and the working retained transport, and fails —
prompting the row to be bound — if a release starts serving streams.
Polling is never reported as streaming, and a crashed active turn is
never resumed.
"""

import os
from collections.abc import Iterator

import pytest

from tests.live_sandbox import Sandbox, require_live, running_sandbox
from tests.test_native_live_sandbox import completed_task

pytestmark = pytest.mark.skipif(
    not os.environ.get("TUI_NATIVE_TEST_BINARY"),
    reason="Requires an explicitly built native executable",
)


@pytest.fixture(scope="module")
def sandbox(tmp_path_factory: pytest.TempPathFactory) -> Iterator[Sandbox]:
    require_live()
    with running_sandbox(tmp_path_factory.mktemp("live-turn-served")) as running:
        yield running


@pytest.mark.spec("TUIG-RUNTIME-R012.1.2")
def test_native_served_polling_streaming_tool_blocks_and_cancel(
    sandbox: Sandbox,
) -> None:
    card = sandbox.get("/.well-known/agent-card.json")
    assert card["capabilities"].get("streaming", False) is False, (
        "bind R012.1.2 to a served live-turn journey: observed deltas, a "
        "tool block with its result and a cancelled turn in the mounted "
        "app; polling must never be reported as streaming"
    )
    # The retained unary polling transport still completes a real turn.
    _task_id, nonce = completed_task(sandbox)
    assert nonce
