---
name: tuig-development
description: Use when you change the tuig repository, the native Rust terminal client for Arbora. It covers setup, tests, gates and where code, specs and docs go. Not for using the terminal app, and not for any other repository.
license: MIT
metadata:
  author: Knuckles-Team
  version: '0.1.0'
---

# tuig development

## Owns and does not own

tuig owns what a person sees in the terminal: one Rust and Ratatui executable in `native/tuig`. Python is repository tooling and test harness only. Never restore Textual or a Python frontend.

tuig reads data and sends effects only through Arbora's served operations. Decisions belong to medulla, served operations and authorization to arbora. A part tuig does not own gets a row in the owner's `specs/`. Route first with the [ecosystem boundaries](https://github.com/Knuckles-Team/pipelines/blob/main/reference/ecosystem-boundaries.md).

## Setup

```bash
scripts/bootstrap.sh
```

It is idempotent. It installs uv 0.9 or newer and Python 3.14, runs `uv sync --locked --no-install-project --group test`, and installs the pre-commit and pre-push hooks. The Rust toolchain is pinned to 1.96.0 in CI.

## Run and test

```bash
uv run --frozen --no-sync pytest tests/test_docs_layout.py -q -n 4 --no-cov -p no:randomly
cargo +1.96.0 fmt --manifest-path native/tuig/Cargo.toml --check
cargo +1.96.0 test --locked --manifest-path native/tuig/Cargo.toml
cargo +1.96.0 clippy --locked --manifest-path native/tuig/Cargo.toml --all-targets -- -D warnings
```

The PTY and headless tests in `tests/test_native_*` need a compiled binary. Point `TUI_NATIVE_TEST_BINARY` at it; without it they skip. Run the targeted tests of your change and leave the full suite to CI. Do not build Rust on a shared development host.

## Gates

```bash
uvx --from pre-commit==4.6.0 pre-commit run --files $(git diff --name-only origin/main...HEAD)
uvx pre-commit run --all-files
```

The hooks are ruff, mypy, vulture, codespell, bandit, the shared `spec` group, `secrets` and pytest at push. Never bypass a gate with `--no-verify`, `SKIP=`, `noqa`, `type: ignore` or an allowlist entry.

## Delivery contract

A row is delivered when it is fully implemented, wired to its production caller, every test level its test-spec names passes, the tests are bound to the row and the gates verify it. Full flow: `AGENTS.md`.

## Where things go

- Rust source in `native/tuig/src`, Rust tests in `native/tuig/tests`.
- Python harness tests in `tests/`, bound with `@pytest.mark.spec("TUIG-RUNTIME-R...")`. Rust tests carry a `// spec: <ID>` line above them.
- Requirements in `specs/terminal-runtime`. Extend the owning row first: `git grep -n "<term>" -- specs`.
- Operator pages in `docs/`, listed in `mkdocs.yml`.
- A new root entry needs a line in `.config/repo-layout.toml`. This skill lives in `skills/tuig-development`.
- Scratch files, logs and experiments stay outside the repository.

## Usual mistakes

- Copying `uv run --frozen --no-install-project ...` from older notes. `uv run` rejects `--no-install-project`; use `--no-sync`.
- Treating the wheel as a Python package. It is binary-only, so no skill or Python code ships in it.
- Editing a version string. Use `bump-my-version` and keep `uv.lock` in the same change (`uv lock`).
- Adding a fallback to a local model, tool executor or REST route that Arbora does not serve.
- Staging with `git add -A`, using `git stash`, or editing a shared checkout. Use `git worktree add` from `origin/main` and stage explicit paths.
- Writing the `Spec:` trailer apart from `Co-Authored-By:`. They must be consecutive lines.
- Citing `TUIG-RUNTIME-R003`. It is retired.
