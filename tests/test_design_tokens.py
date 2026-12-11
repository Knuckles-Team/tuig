"""The canopy palette is reproducible from the design-token package."""

from __future__ import annotations

import base64
import hashlib
import importlib.util
import io
import json
import tarfile
from pathlib import Path

import pytest

ROOT = Path(__file__).parents[1]
GENERATOR_PATH = ROOT / "scripts" / "gen_theme_tokens.py"
LOCK_PATH = ROOT / "scripts" / "arbora-design-tokens.lock.json"
MODULE_PATH = ROOT / "native" / "tuig" / "src" / "theme_tokens.rs"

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
    for name, (role, _summary) in module.CANOPY_TOKENS.items():
        expected = f"pub const {name}: u32 = {module.dark_value(payload, role)};"
        assert expected in rendered
    assert payload["foreground"]["dark"] == "#f1f5eb"
    assert payload["background"]["dark"] == "#121c17"
    assert payload["chart-1"]["dark"] == "#adc99f"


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
