# Tuig

Tuig is the Rust/Ratatui terminal frontend for Arbora. The PyPI distribution
and the command are both `tuig`. There is no Python/Textual frontend.

Start `tuig` in a folder and work on it with the agent of your Arbora: live text, diffs,
commands and questions, in several tabs. Tuig reaches the ecosystem only through Arbora.
Set `AGENT_URL` and run `tuig --sign-in` to connect.

Headless mode prints without a window. It never approves or cancels a task.

See [start](start.md), [architecture](architecture.md), [configuration](configuration.md)
and [current status](status.md).
