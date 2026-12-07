"""Planned installed-client resume journey; gated on the live fixture.

The row requires the installed native client to select an older context
from two contexts after a client and backend restart, with prior turns
visible and reaching the model context, and with foreign contexts,
unsupported profiles and incomplete history refused without a
fresh-context fallback. A wire fixture cannot close this row; no
qualification job yet provides the backend restart. The pinned release
advertises no history extension and refuses continuation, so the test
asserts the honest refusal and fails — prompting the row to be bound —
if a release starts serving durable contexts.
"""

import os
from collections.abc import Iterator

import pytest

from tests.live_sandbox import Sandbox, require_live, running_sandbox
from tests.test_native_live_sandbox import completed_headless, native

pytestmark = pytest.mark.skipif(
    not os.environ.get("TUI_NATIVE_TEST_BINARY"),
    reason="Requires an explicitly built native executable",
)


@pytest.fixture(scope="module")
def sandbox(tmp_path_factory: pytest.TempPathFactory) -> Iterator[Sandbox]:
    require_live()
    with running_sandbox(tmp_path_factory.mktemp("history-resume")) as running:
        yield running


@pytest.mark.spec("TUIG-RUNTIME-R012.3.2.2")
def test_installed_client_resumes_selected_context_after_restart(
    sandbox: Sandbox,
) -> None:
    card = sandbox.get("/.well-known/agent-card.json")
    advertised = [item["uri"] for item in card["capabilities"].get("extensions", [])]
    assert not advertised, "bind R012.3.2.2 to a served resume proof"
    result, _nonce = completed_headless(sandbox)
    context = next(
        line.removeprefix("Context ID: ")
        for line in result.stdout.splitlines()
        if line.startswith("Context ID: ")
    )
    resumed = native(
        "--headless", "--prompt", "again", "--continue", context, sandbox=sandbox
    )
    assert resumed.returncode != 0
    assert "Durable context continuation is unavailable" in resumed.stderr
    assert "Task ID" not in resumed.stdout
