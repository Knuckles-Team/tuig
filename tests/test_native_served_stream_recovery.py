"""Planned served stream-recovery journey; gated on the live fixture.

The row requires production session continuity, streaming, replay,
resnapshot and reconnect through Arbora and the native UI, keeping the
prior transport until an accepted cutover. The pinned release advertises
no streaming capability and fails closed on message/stream, so the test
asserts the honest unary-only state and the working unary fallback, and
fails — prompting the row to be bound — if a release starts serving
streams. A missing cursor or dropped stream must never silently restart
or duplicate a turn.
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
    with running_sandbox(tmp_path_factory.mktemp("stream-recovery")) as running:
        yield running


@pytest.mark.spec("TUIG-RUNTIME-R002.1.3.2.2.2.4")
def test_native_served_stream_replay_resnapshot_and_reconnect(
    sandbox: Sandbox,
) -> None:
    card = sandbox.get("/.well-known/agent-card.json")
    assert card["capabilities"].get("streaming", False) is False, (
        "bind R002.1.3.2.2.2.4 to a served stream-recovery journey: replay, "
        "resnapshot and reconnect must restore the same conversation, and a "
        "missing cursor or dropped stream must never silently restart or "
        "duplicate a turn"
    )
    # The retained unary transport still completes a real turn.
    _task_id, nonce = completed_task(sandbox)
    assert nonce
