"""The canopy palette is reproducible from the design-token package."""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path

import pytest

ROOT = Path(__file__).parents[1]
GENERATOR_PATH = ROOT / "scripts" / "gen_theme_tokens.py"
PAYLOAD_PATH = ROOT / "vendor" / "design-tokens" / "tokens.terminal.json"
MODULE_PATH = ROOT / "native" / "tuig" / "src" / "theme_tokens.rs"


def _generator():
    spec = importlib.util.spec_from_file_location("gen_theme_tokens", GENERATOR_PATH)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.mark.spec("TUIG-RUNTIME-R008.4")
def test_theme_tokens_match_generated_output() -> None:
    """The checked-in module must be byte-identical to generator output."""
    assert MODULE_PATH.read_text(encoding="utf-8") == _generator().render()


@pytest.mark.spec("TUIG-RUNTIME-R008.4")
def test_hand_edited_constant_is_detected() -> None:
    """Changing a generated constant makes the checked-in module stale."""
    current = MODULE_PATH.read_text(encoding="utf-8")
    edited = current.replace("0xf1f5eb", "0x000000", 1)
    assert edited != _generator().render()


@pytest.mark.spec("TUIG-RUNTIME-R008.4")
def test_canopy_constants_are_the_package_dark_values() -> None:
    """The constants read the package's dark-theme values, derived as declared."""
    module = _generator()
    payload = json.loads(PAYLOAD_PATH.read_text(encoding="utf-8"))
    rendered = module.render(payload)
    for name, (role, _summary) in module.CANOPY_TOKENS.items():
        expected = f"pub const {name}: u32 = {module.dark_value(payload, role)};"
        assert expected in rendered
    assert payload["foreground"]["dark"] == "#f1f5eb"
    assert payload["background"]["dark"] == "#121c17"
    assert payload["chart-1"]["dark"] == "#adc99f"
