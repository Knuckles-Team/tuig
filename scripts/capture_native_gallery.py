"""Capture the compiled tuig terminal; Python is development tooling only."""

import argparse
import hashlib
import json
import os
import re
import sys
import tempfile
from html import escape
from pathlib import Path
from typing import Any
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from tests.native_terminal import NativeTerminal, StandInArbora, window

GROUND, TEXT = "#121c17", "#f1f5eb"
ANSWER = """## The empty cart

`total` divides by the number of items, so an **empty cart** fails:

```python
def total(cart):
    prices = [item.price for item in cart]  # all of them
    return sum(prices) / len(cart)
```

| Cart | Now | Wanted |
|------|-----|--------|
| empty | error | 0 |
| 2 items | mean | sum |

1. Return the sum.
2. Add a test for the empty cart.
"""
MODELS = {
    "models": [
        {"id": "quick", "display_name": "The quick one", "provider": "local", "default": True},
        {"id": "deep", "display_name": "The deep one", "provider": "local", "default": False},
    ],
    "next_cursor": None,
}


def cell_color(value: str, default: str) -> str:
    if value == "default":
        return default
    if not re.fullmatch(r"[0-9a-f]{6}", value):
        raise ValueError(f"Gallery requires truecolor cells, got {value!r}")
    return "#" + value


def terminal_svg(screen, title: str) -> str:
    """Serialize actual terminal cells, including inverse selection and colors."""
    width, height = screen.columns * 9, screen.lines * 18
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" role="img">',
        f"<title>{escape(title)} — native tuig, synthetic fixture</title>",
        "<desc>Actual compiled Rust terminal output captured through a PTY. "
        "SVG cell rendering, not a desktop screenshot or live backend.</desc>",
        '<g font-family="DejaVu Sans Mono, monospace" font-size="15">',
    ]
    background = screen.buffer[0][0].bg
    background = cell_color(background, GROUND)
    parts.append(f'<rect width="{width}" height="{height}" fill="{background}"/>')
    glyphs = []
    for row in range(screen.lines):
        for column in range(screen.columns):
            cell = screen.buffer[row][column]
            fg = cell_color(cell.fg, TEXT)
            bg = cell_color(cell.bg, GROUND)
            if cell.reverse:
                fg, bg = bg, fg
            x, y = column * 9, row * 18
            if bg != background:
                parts.append(
                    f'<rect x="{x}" y="{y}" width="9" height="18" fill="{bg}"/>'
                )
            if cell.data.strip():
                weight = ' font-weight="bold"' if cell.bold else ""
                glyphs.append(
                    f'<text x="{x}" y="{y + 14}" fill="{fg}"{weight}>'
                    f"{escape(cell.data)}</text>"
                )
    return "\n".join([*parts, *glyphs, "</g>", "</svg>", ""])


def turn(arbora: StandInArbora, session: str, text: str) -> None:
    """One synthetic turn: thinking, two steps, an answer and one question."""

    def step(name: str, title: str, status: str) -> None:
        call = {"toolCallId": name, "title": title, "status": status}
        arbora.note(session, {"sessionUpdate": "tool_call", **call})

    if text != "add the test":
        step("c1", "Read cart.py", "completed")
        step("c2", "pytest tests/test_cart.py", "failed")
        arbora.text(session, ANSWER)
        return
    path = "tests/test_cart.py"
    content = "from cart import total\n\n\ndef test_empty():\n    assert total([]) == 0\n"
    about = {"arbora": {"base": None}}
    arbora.ask(
        "fs/write_text_file",
        {"sessionId": session, "path": path, "content": content, "_meta": about},
    )


def capture(binary: Path, output: Path, source_revision: str) -> dict:
    """Serve a synthetic conversation to a real, explicitly supplied binary."""
    output.mkdir(parents=True, exist_ok=True)
    receipt: dict[str, Any] = {
        "format": "native-pty-cell-svg-v1",
        "synthetic": True,
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "binary_source_revision": source_revision,
        "columns": 100,
        "rows": 40,
        "screens": [],
    }
    environment = {
        key: value for key, value in os.environ.items() if not key.startswith("AGENT_")
    }
    environment.update(
        TUI_NATIVE_TEST_BINARY=str(binary.resolve()), COLORTERM="truecolor"
    )

    def save(terminal: NativeTerminal, name: str, title: str, expected: list[str]):
        terminal.wait_until(lambda: all(text in terminal.shown() for text in expected))
        svg = terminal_svg(terminal.screen, title)
        (output / f"{name}.svg").write_text(svg)
        receipt["screens"].append(
            {
                "file": f"{name}.svg",
                "title": title,
                "sha256": hashlib.sha256(svg.encode()).hexdigest(),
                "expected_text": expected,
            }
        )

    with tempfile.TemporaryDirectory(prefix="shop-") as folder:
        shop = Path(folder) / "shop"
        shop.mkdir()
        with patch.dict(os.environ, environment, clear=True):
            for theme in ("canopy", "canopy-light"):
                os.environ["AGENT_THEME"] = theme
                with window(turn, str(shop), no_color=False) as (terminal, arbora):
                    arbora.pages["/api/v1/ops/models.list"] = arbora.value(MODELS)
                    terminal.send(b"why does the cart fail?\r")
                    terminal.wait_for(" ready ")
                    expected = ["The empty cart", "def total", "failed"]
                    save(terminal, f"conversation-{theme}", f"Conversation, {theme}", expected)
                    if theme != "canopy":
                        continue
                    terminal.send(b"/")
                    save(terminal, "actions", "Every action by name", ["/sessions"])
                    terminal.send(b"\x1b")
                    terminal.wait_without("/sessions")
                    terminal.send(b"\x7f")
                    terminal.send(b"\x1bOR")
                    save(terminal, "models", "Choice of a model", ["The quick one"])
                    terminal.send(b"\x1b")
                    terminal.wait_without("The quick one")
                    terminal.send(b"add the test\r")
                    save(terminal, "question", "A change waits for its yes", ["assert total"])
    (output / "manifest.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--source-revision", required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "docs/assets/native")
    args = parser.parse_args()
    if not re.fullmatch(r"[0-9a-f]{40}", args.source_revision):
        parser.error("--source-revision must be the binary source commit SHA")
    capture(args.binary, args.output, args.source_revision)


if __name__ == "__main__":
    main()
