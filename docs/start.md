# Start

Install a qualified native wheel with `pip install tuig`, then run
`tuig --help`. Older published releases may predate the native-only cutover.

Set `AGENT_URL` to your Arbora and sign in once:

```sh
export AGENT_URL=https://arbora.example
tuig --sign-in
```

Then start `tuig` in the folder that you want to work in. The sign-in is kept in a file
that only you can read, and is renewed for you. `tuig --sign-out` removes it.

Remote access requires TLS. An Arbora on this machine without a sign-in needs none.
A script can give `AGENT_BEARER_TOKEN` in place of a sign-in.

`tuig --headless --prompt "Your task"` prints one answer without a window.
`tuig --observe-task TASK_ID` reads an existing task without new submission.
