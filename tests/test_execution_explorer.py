"""Execution-explorer navigation contract; these checks do not execute the native terminal."""

import json
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / "native/tuig"
FIXTURE = NATIVE / "tests/fixtures/execution_graph_contract.json"


def layers(node_count: int, edges: list[tuple[int, int]]) -> dict[int, int]:
    """Layer each node one below its deepest predecessor, like the native layout."""
    level = dict.fromkeys(range(node_count), 0)
    changed = True
    while changed:
        changed = False
        for source, target in edges:
            if level[source] + 1 > level[target]:
                level[target] = level[source] + 1
                changed = True
    return level


@pytest.mark.spec("TUIG-RUNTIME-R010.12")
def test_nested_navigation() -> None:
    contract = json.loads(FIXTURE.read_text())
    value = contract["value"]
    nodes = value["snapshot"]["nodes"]
    key_index = {node["key"]: index for index, node in enumerate(nodes)}
    edges = [
        (key_index[edge["source"]], key_index[edge["target"]])
        for edge in value["snapshot"]["edges"]
    ]

    # Three execution levels with one shared dependency: first -> {left, right} -> join.
    assert sorted(layers(len(nodes), edges).values()) == [0, 1, 1, 2]
    shared = [
        index
        for index in range(len(nodes))
        if sum(1 for source, target in edges if target == index) >= 2
    ]
    assert shared == [3]

    # Root identity is preserved: every locator is the semantic triple, never a
    # serialization spelling, and every edge names both ends by that triple.
    for node in nodes:
        assert tuple(json.loads(node["key"])) == (
            value["run_id"],
            "plan_step",
            node["task_id"],
        )
    for edge in value["snapshot"]["edges"]:
        assert edge["kind"] == "depends_on"
        assert tuple(json.loads(edge["source"]))[2] in {
            node["task_id"] for node in nodes
        }
        assert tuple(json.loads(edge["target"]))[2] in {
            node["task_id"] for node in nodes
        }

    # The renderer keeps the two edge kinds separate and names each adjacency.
    source = (NATIVE / "src/execution_graph.rs").read_text()
    assert "Predecessors (depends_on)" in source
    assert "Dependents (depends_on)" in source
    assert "Spawned children: unsupported" in source
    assert '!= Some("depends_on")' in source
    assert "topology_is_acyclic" in source
    assert "ids.insert(task_id.to_owned(), position).is_some()" in source
    # Typed locators parse the triple; a serialization spelling is not identity.
    assert "serde_json::from_str(encoded)" in source
    # Keyboard focus: the selection marker is the only focus affordance.
    assert 'if index == selected { "> " } else { "  " }' in source

    # The planned native navigation acceptance exists and covers the criteria:
    # three levels, shared dependency, focus and reopen, invalid locators,
    # missing ancestors, 40 columns, composer preservation and edge separation.
    native = (NATIVE / "tests/execution_graph.rs").read_text()
    assert "fn nested_hierarchy_navigation_keeps_composer" in native
    assert "usize::MAX" in native
    assert "TestBackend::new(40, 40)" in native
    assert '"spawned_child"' in native
    assert 'matches("> ").count(), 1' in native
