"""Planned served execution-explorer journeys; gated on the live fixture.

The nested explorer rows require a real nested producer (parent, child and
grandchild executions with fan-out and an explicit fan-in) plus targeted
child controls. The pinned release serves no nested producer graph, so each
test asserts the honest unavailable state and fails — prompting the row to
be bound to a served journey — if a release starts serving one. A tree
drawn from fabricated events is not producer proof, so these rows stay
open until the served acceptance exists.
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
    with running_sandbox(tmp_path_factory.mktemp("explorer-served")) as running:
        yield running


@pytest.mark.spec("TUIG-RUNTIME-R010.14")
def test_nested_graph_journey(sandbox: Sandbox) -> None:
    """The release serves no nested producer; the journey binds when one arrives."""
    task_id, _nonce = completed_task(sandbox)
    served = sandbox.post(
        "/api/v1/ops/runs.execution_graph",
        {"run_id": task_id, "schema_version": "arbora-execution-graph-v1"},
    )["result"]["value"]
    assert served["availability"] == "unavailable" and served["snapshot"] is None, (
        "bind R010.14 to a served nested-graph journey: real parent/child/"
        "grandchild executions through Agent Utilities, fan-out/fan-in, "
        "reconnect, concurrent branches, cancellation and two-principal "
        "isolation, recorded with producer and consumer revisions"
    )


@pytest.mark.spec("TUIG-RUNTIME-R012.9")
def test_targeted_child_controls(sandbox: Sandbox) -> None:
    """Targeted child interaction stays an honest refusal until served."""
    controlled = {
        operation
        for operation in sandbox.operations()
        if operation.startswith(("runs.message", "runs.continue", "runs.child"))
    }
    assert not controlled, (
        "bind R012.9 to a served targeted-child journey: intended-child "
        "delivery without parent/sibling effects, terminal continuation, "
        "cancellation acknowledgement, race handling and zero unauthorized "
        "effects"
    )
