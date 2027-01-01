# Tuig

Tuig is the Rust/Ratatui terminal frontend for Arbora. The brand is pronounced
“twig” (/twɪɡ/); the command remains `tuig`. There is one executable
and one UI implementation. The former Python/Textual frontend is retired.

In this page: [Native terminal preview](#native-terminal-preview),
[Installation](#installation), [Connect](#connect),
[Current boundary](#current-boundary) and [License](#license).

**Narrated overview:** [watch the video (about a minute)](https://github.com/Knuckles-Team/tuig/releases/download/video-0.1.0/final.mp4) ·
[poster frame](https://github.com/Knuckles-Team/tuig/releases/download/video-0.1.0/poster.png)

## Native terminal preview

![Conversation in tuig with an answer as rich text, synthetic data](docs/assets/native/conversation-canopy.svg)

This capture shows the compiled Rust/Ratatui terminal with synthetic fixture data.
See [all native views and how they are made](docs/screenshots.md).

## Installation

The PyPI distribution and installed command are `tuig`.
Native wheel availability and platform qualification are release requirements.
Do not assume a published older version already includes this cutover.

```sh
pip install tuig
tuig --help
```

## Connect

Arbora, the one door to the ecosystem, runs separately. Name it with `AGENT_URL` and sign
in once with your browser. Remote access requires TLS. An Arbora on this machine that has
no sign-in needs none. Then start `tuig` in the folder that you want to work in.

```sh
export AGENT_URL=https://arbora.example
tuig --sign-in
tuig
tuig ../shop --resume                 # go on in another folder
tuig --prompt "Why does the test fail?"
tuig --headless --prompt "Summarize the project"
tuig --headless --observe-task TASK_ID
tuig --sign-out
```

The agent reads the folder without a question. Each change and each command shows what it
is and waits for your yes. `/` shows every action, `@` names a file, F1 shows every key.
See [features](docs/features.md).

Headless execution prints validated unary snapshots and polls active tasks.
It exits unsuccessfully if input, approval or authentication is required, or
if the task fails, is canceled or is rejected. It never approves or cancels a
task. Its four-hour observation bound does not stop backend work.

## Current boundary

The entry path is `native/tuig/src/main.rs`; command selection lives in
`cli.rs` and the authenticated client in `lib.rs`. Arbora runs in a separate
process and owns admission, authentication and the served operations.

The window needs a POSIX host. `tuig --local-runtime` works without a running Arbora and
forgets its conversations when you leave. The removed Python frontend is not a fallback.
`--override`, `--bg`, `--model` and `--session` are rejected. What is still open is listed
in [the runtime specification](specs/terminal-runtime/requirements.md).

See [architecture](docs/architecture.md), [configuration](docs/configuration.md)
and [development](docs/development.md). Historical Python source and screenshots
remain in git history, not in the live application.

## License

[MIT](LICENSE).
