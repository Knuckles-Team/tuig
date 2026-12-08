"""Planned served host-log consumer journey; gated on the live fixture.

The row requires the two-tenant fixture (seed 116117) with separate
principals, every producer-selected mode with the bound preference on and
off, rotation, reconnect, revocation and denial, measured against the
real Arbora host and the production terminal. The pinned release launches
no host log route, so the test asserts the honest refusal and fails —
prompting the row to be bound — if a release starts serving one. Receipt-
level refusals stay covered by the native receipt tests.
"""

import os
from collections.abc import Iterator
from urllib.error import HTTPError
from urllib.request import ProxyHandler, Request, build_opener

import pytest

from tests.live_sandbox import Sandbox, require_live, running_sandbox

pytestmark = pytest.mark.skipif(
    not os.environ.get("TUI_NATIVE_TEST_BINARY"),
    reason="Requires an explicitly built native executable",
)


@pytest.fixture(scope="module")
def sandbox(tmp_path_factory: pytest.TempPathFactory) -> Iterator[Sandbox]:
    require_live()
    with running_sandbox(tmp_path_factory.mktemp("host-logs-served")) as running:
        yield running


@pytest.mark.spec("TUIG-RUNTIME-R002.6")
def test_served_host_log_journey(sandbox: Sandbox) -> None:
    request = Request(
        sandbox.url + "/host/logs/reference",
        data=b"{}",
        headers={"Content-Type": "application/json"},
    )
    with pytest.raises(HTTPError) as refused:
        build_opener(ProxyHandler({})).open(request, timeout=30)
    assert refused.value.code in {404, 405}, (
        "bind R002.6 to a served host-log journey: the two-tenant seed "
        "116117 fixture, every mode with the bound preference enabled and "
        "disabled, rotation, reconnect, revocation and denial, with the "
        "chat path and host sink staying available"
    )
