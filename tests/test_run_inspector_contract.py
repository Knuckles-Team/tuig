"""Read-only current-plan contract parity; these checks do not execute the native terminal."""

import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / "native/tuig"


@pytest.mark.spec("TUIG-RUNTIME-R010.4")
def test_plan_read_only() -> None:
    view = (NATIVE / "src/run_inspector.rs").read_text()
    client = (NATIVE / "src/run_inspector_client.rs").read_text()

    # The plan renders as read-only text: status-labelled items in producer order.
    assert "for item in &plan.items" in view
    assert 'format!("[{status}] {}", literal(&item.text))' in view
    assert 'Block::bordered().title("Run inspector (read-only)")' in view
    # No edit control exists: the view module handles no input at all.
    assert "crossterm" not in view
    assert "KeyCode" not in view
    assert "KeyEvent" not in view

    # Every refusal state is distinct and maps to no-item rendering.
    refusal = re.search(r"enum PlanRefusal \{(.*?)\}", view, re.S)
    assert refusal is not None
    states = [name.strip() for name in refusal.group(1).split(",") if name.strip()]
    assert states == [
        "Unavailable",
        "WrongRun",
        "Expired",
        "Regressing",
        "Malformed",
    ]
    assert "fn expire_plan" in view
    assert '"Current plan: unavailable"' in view
    assert '"Current plan: available (empty)"' in view
    assert "PlanRefusal::WrongRun" in view

    # The Meristem status vocabulary is exactly pending, in_progress and done.
    assert 'PlanStatus::Pending => "pending"' in view
    assert 'PlanStatus::InProgress => "in_progress"' in view
    assert 'PlanStatus::Done => "done"' in view
    assert '"pending" => Some(PlanStatus::Pending)' in client
    assert '"in_progress" => Some(PlanStatus::InProgress)' in client
    assert '"done" => Some(PlanStatus::Done)' in client

    # The client validates identity, window and revision order before any item renders.
    assert "fn decode_snapshot_identity" in client
    assert "fn window_ok" in client
    assert "observed <= wall" in client
    assert "expires > wall" in client
    assert "PlanRefusal::Regressing" in client
    assert "PlanRefusal::Malformed" in client

    # The planned bound tests exist and carry the criteria.
    live = (NATIVE / "tests/run_inspector_live.rs").read_text()
    assert "fn live_plan_refuses_missing_stale_and_other_caller" in live
    assert "fn plan_only_reads_clear_expiry_refusal_and_preserve_empty" in client
    assert "fn current_plan_only_registry_uses_supported_contract" in client
    rendered = (NATIVE / "tests/run_inspector.rs").read_text()
    assert "fn wrong_run_stale_regressing_and_malformed_plans_disclose_no_items" in rendered
    assert "fn plan_is_ordered_and_empty_is_distinct_from_unavailable" in rendered
