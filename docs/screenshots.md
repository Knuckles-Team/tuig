# Native terminal gallery

These five captures come from the compiled Rust/Ratatui `tuig` executable at 100 columns
by 40 rows. Each SVG preserves the terminal cells captured through a real pseudo-terminal
(PTY), including colors. These are generated terminal renders, not desktop screenshots.

**All data is synthetic.** A stand-in Arbora on this machine plays the conversation.
No live backend, provider, credentials, or user data is involved.

## A conversation

The words of the person, two steps and an answer with a heading, code, a table and a list.

![Conversation in the palette canopy, with synthetic data](assets/native/conversation-canopy.svg)

![The same conversation in the light palette](assets/native/conversation-canopy-light.svg)

## A question

A change shows its diff first. Nothing is chosen before the person chooses.

![A new file waits for its yes](assets/native/question.svg)

## Lists

Every action has a name and a key. The models are the ones that Arbora serves.

![Every action by its name](assets/native/actions.svg)

![Choice of a model](assets/native/models.svg)

## Refreshing the gallery

From a developer checkout with the test dependencies installed:

```bash
python scripts/capture_native_gallery.py \
  --binary /absolute/path/to/tuig \
  --source-revision <40-character-source-commit>
TUI_NATIVE_TEST_BINARY=/absolute/path/to/tuig \
  python -m pytest tests/test_native_gallery.py
```

The helper drives the actual executable, waits for each expected screen, and writes the
SVGs and their [manifest](assets/native/manifest.json) with hashes. CI validates the
hashes; it does not detect every visual change or commit new images. Commit the SVGs and
the manifest together. The README embeds one of these files, so it needs no copy.
