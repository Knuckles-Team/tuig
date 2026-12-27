# Architecture

`tuig` is the sole Rust/Ratatui frontend. Tokio owns asynchronous requests;
Ratatui renders presentation state. Interactive and headless commands share
`ArboraClient`, task correlation, authentication and response validation.

```text
tuig window -> Arbora coding door (Agent Client Protocol over HTTP and events)
tuig --headless, --one-shot -> Arbora A2A task submission and observation
both -> Arbora served operations
Arbora -> agent runtime, authorization and durable state
```

One connection carries every conversation of a window. The agent works in the folder
of this machine: Arbora asks for each read, change and command, and the `folder`
module does it here after its own checks and the yes of the person. A connection that
breaks is made again, and the conversations are loaded from Arbora. A message is never
sent twice, and a yes that belonged to the old connection counts for nothing.

The terminal does not own agent decisions, model execution or tool effects.
Arbora is the one door: it handles admission, authentication and served operations.
Meristem runs the agent loop and Medulla holds the facts; Tuig reaches neither directly.
Unknown submission outcomes are not automatically replayed. Headless execution
never approves or cancels tasks. Existing credentials and authorization remain enforced.

The window draws a frame after a key, after news at most thirty times a second, and ten
times a second while a sign moves. At rest it draws nothing. What is outside of the view
keeps its height and no laid-out text.

## Module organization

The library crate `tuig_native` declares one public module per responsibility in
`native/tuig/src/lib.rs`. The binary in `native/tuig/src/main.rs` owns the command
line and the loop of the window. The colours of the palette canopy are generated into
`theme_tokens.rs` from the shared design tokens.

| Module | Responsibility |
|---|---|
| `acp` | Experimental local headless turn over an owned backend child |
| `attachment` | Bounded image attachments detected, limited and admitted through Arbora only |
| `app` | Host terminal entry points re-exported for the binary |
| `clock` | Injected time source for expiry checks |
| `coding_approval` | Approval requests, previews and fail-closed decisions |
| `correlation` | Task, context and run identity binding |
| `door` | One connection to Arbora for work in a folder, with every open conversation |
| `execution_graph` | Validated read of the run execution graph |
| `folder` | Steps in the folder: reads, search, edits and commands, with their questions |
| `host_logs` | Host launch receipts and log reads |
| `model_choice` | Model profile list, preference and displayed profile |
| `one_shot` | One-shot governed tool task request, attestation and evidence |
| `operation_command` | Served operation invocation from the command line |
| `plan_confirm` | Plan confirmation and its explicit decision |
| `public_run_events` | Public run event reads |
| `recovery` | Resume after an unknown submission outcome |
| `run_inspector` | Read-only run inspector state |
| `run_inspector_client` | Served run reads for the inspector |
| `served_command` | Slash commands that reach served operations |
| `sign_in` | The sign-in of a person with their browser, kept and renewed |
| `state_dir` | The small files that the program keeps for itself |
| `task_history` | Paged task history reads |
| `task_output` | Task output extraction and bounds |
| `task_stream` | Task observation transport |
| `terminal_event` | Terminal event model |
| `tls` | TLS client configuration: provider, bundled roots and operator CA |
| `turn_usage` | Turn usage accounting |
| `workstream` | Workstream attach, exit checkpoint and detach for a coding session |
| `work` | State, keys and drawing of the window: tabs, rich text, questions, lists |
| `world_command` | `/world` door parsing into the served world operations, with closed local refusals |
| `world_view` | Text-first rendering of one served world envelope |

The binary in `main.rs` declares these private modules.

| Module | Responsibility |
|---|---|
| `cli` | Argument processing |
| `desk` | Loop of the window: keys, news, frames, errands and signals |
| `pipe` | The same window for another program: lines of JSON instead of a screen |
| `headless` | Unary prompt and observation without a terminal |
| `launch` | What the arguments and the environment ask of a start |
| `local_runtime` | Explicit local ACP runtime launch |
| `local_terminal` | Opens the terminal of the window and gives it back |
| `local_work` | Runs the window with the local backend |
| `presentation` | The palette that the person chose |
| `remote_work` | Runs the window with a running Arbora, and the sign-in |
