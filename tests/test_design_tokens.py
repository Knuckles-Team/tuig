"""The canopy palette is reproducible from the design-token package."""

from __future__ import annotations

import base64
import hashlib
import importlib.util
import io
import json
import re
import tarfile
from pathlib import Path

import pytest

ROOT = Path(__file__).parents[1]
GENERATOR_PATH = ROOT / "scripts" / "gen_theme_tokens.py"
LOCK_PATH = ROOT / "scripts" / "arbora-design-tokens.lock.json"
MODULE_PATH = ROOT / "native" / "tuig" / "src" / "theme_tokens.rs"
SRC_DIR = ROOT / "native" / "tuig" / "src"

# The fixture terminal payload: synthetic dark values, so the fetch and
# integrity tests run without a network call.
FIXTURE_PAYLOAD: dict = {
    "foreground": {"dark": "#101010"},
    "background": {"dark": "#202020"},
    "chart-1": {"dark": "#303030"},
}


def _generator():
    spec = importlib.util.spec_from_file_location("gen_theme_tokens", GENERATOR_PATH)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _write_fixture_tarball(path: Path) -> bytes:
    """Pack the fixture payload as package/tokens.terminal.json in a tarball."""
    buffer = io.BytesIO()
    data = json.dumps(FIXTURE_PAYLOAD).encode("utf-8")
    with tarfile.open(fileobj=buffer, mode="w:gz") as archive:
        info = tarfile.TarInfo("package/tokens.terminal.json")
        info.size = len(data)
        archive.addfile(info, io.BytesIO(data))
    blob = buffer.getvalue()
    path.write_bytes(blob)
    return blob


def _write_fixture_lock(path: Path, tarball: Path, blob: bytes) -> None:
    """Write a temporary lock whose tarball URL is the fixture file."""
    digest = base64.b64encode(hashlib.sha512(blob).digest()).decode("ascii")
    path.write_text(
        json.dumps(
            {
                "name": "@knuckles-team/arbora-design-tokens",
                "version": "0.1.0",
                "tarball": tarball.as_uri(),
                "integrity": f"sha512-{digest}",
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )


@pytest.mark.spec("TUIG-RUNTIME-R008.5")
def test_theme_tokens_match_generated_output() -> None:
    """The checked-in module must be byte-identical to generator output."""
    assert MODULE_PATH.read_text(encoding="utf-8") == _generator().render()


@pytest.mark.spec("TUIG-RUNTIME-R008.5")
def test_hand_edited_constant_is_detected() -> None:
    """Changing a generated constant makes the checked-in module stale."""
    current = MODULE_PATH.read_text(encoding="utf-8")
    edited = current.replace("0xf1f5eb", "0x000000", 1)
    assert edited != _generator().render()


@pytest.mark.spec("TUIG-RUNTIME-R008.5")
def test_canopy_constants_are_the_package_dark_values() -> None:
    """The constants read the package's dark-theme values, derived as declared."""
    module = _generator()
    payload = module.fetch_payload()
    rendered = module.render(payload)
    for name, (_summary, dark, light) in module.CANOPY_TOKENS.items():
        for prefix, role, theme in [("", dark, "dark"), ("LIGHT_", light, "light")]:
            constant = f"CANOPY_{prefix}{name}"
            value = module.role_value(payload, role, theme)
            assert f"pub const {constant}: u32 = {value};" in rendered
    assert payload["foreground"]["dark"] == "#f1f5eb"
    assert payload["background"]["dark"] == "#121c17"
    assert payload["chart-1"]["dark"] == "#adc99f"


@pytest.mark.spec("TUIG-RUNTIME-R008.5.1")
def test_no_panel_file_carries_a_raw_canopy_value() -> None:
    """Every canopy colour in the native tree is a generated constant.

    The scan reads the constants' values from the generated module itself
    and fails naming each file and line carrying one of the package's
    dark-theme values as a raw literal, hex or decimal RGB. The other
    baseline palettes are not package values and stay out of the scan.
    """
    generated = MODULE_PATH.read_text(encoding="utf-8")
    values = re.findall(r"pub const \w+: u32 = 0x([0-9a-f]{6});", generated)
    assert values, "the generated module carries no constants to scan for"
    offenders: list[str] = []
    for path in sorted(SRC_DIR.rglob("*.rs")):
        if path == MODULE_PATH:
            continue
        text = path.read_text(encoding="utf-8")
        for value in values:
            for match in re.finditer(rf"0x{value}", text, re.IGNORECASE):
                line = text.count("\n", 0, match.start()) + 1
                offenders.append(f"{path.relative_to(ROOT)}:{line}: 0x{value}")
            red = int(value[0:2], 16)
            green = int(value[2:4], 16)
            blue = int(value[4:6], 16)
            pattern = rf"rgb\(\s*{red},\s*{green},\s*{blue}\s*\)"
            for match in re.finditer(pattern, text, re.IGNORECASE):
                line = text.count("\n", 0, match.start()) + 1
                offenders.append(
                    f"{path.relative_to(ROOT)}:{line}: rgb({red}, {green}, {blue})"
                )
    assert not offenders, "raw canopy colour literals:\n" + "\n".join(offenders)


@pytest.mark.spec("TUIG-RUNTIME-R008.5")
def test_pinned_lock_names_the_published_package() -> None:
    """The committed lock pins the published package at an exact version."""
    lock = json.loads(LOCK_PATH.read_text(encoding="utf-8"))
    assert lock["name"] == "@knuckles-team/arbora-design-tokens"
    assert lock["version"] == "0.1.0"
    assert lock["integrity"].startswith("sha512-")


@pytest.mark.spec("TUIG-RUNTIME-R008.5")
def test_a_tampered_tarball_fails_the_pinned_integrity(tmp_path: Path) -> None:
    """A tarball whose bytes drift from the pin fails the download."""
    module = _generator()
    tarball = tmp_path / "arbora-design-tokens-0.1.0.tgz"
    blob = _write_fixture_tarball(tarball)
    lock = tmp_path / "arbora-design-tokens.lock.json"
    _write_fixture_lock(lock, tarball, blob)
    tampered = bytearray(blob)
    tampered[100] ^= 0xFF
    tarball.write_bytes(bytes(tampered))
    with pytest.raises(ValueError, match="pinned integrity"):
        module.fetch_payload(lock)
