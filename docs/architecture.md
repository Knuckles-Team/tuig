# Architecture

`tuig` is the sole Rust/Ratatui frontend. Tokio owns asynchronous requests;
Ratatui renders presentation state. Interactive and headless commands share
`ArboraClient`, task correlation, authentication and response validation.

```text
tuig -> Arbora A2A task submission and observation
     -> Arbora served operations for run inspection and logs
Arbora -> agent runtime, authorization and durable state
```

The current implementation uses A2A and served HTTP operations, not a remote
Agent Client Protocol endpoint. A future ACP connection requires a producer
contract and qualification; it is not enabled by renaming the CLI.

The terminal does not own agent decisions, model execution or tool effects.
Arbora is the one door: it handles admission, authentication and served operations.
Meristem runs the agent loop and Medulla holds the facts; Tuig reaches neither directly.
Unknown submission outcomes are not automatically replayed. Headless execution
never approves or cancels tasks. Interactive remote cancellation requires an
explicit confirmation. Existing credentials and authorization remain enforced.

The Python/Textual runtime has been removed. Native interactive composition,
streaming, approval attachment and durable resume remain open requirements,
not features supplied by a second frontend.

## Module organization

The library crate `tuig_native` declares one public module per responsibility in
`native/tuig/src/lib.rs`. The binary in `native/tuig/src/main.rs` owns the command
line and the terminal views.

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
| `host_effects` | Approved host writes and commands, typed refusals and session records |
| `host_router` | Routes the agent's client-capability requests through containment and approval, and answers each over the wire |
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
| `task_history` | Paged task history reads |
| `task_output` | Task output extraction and bounds |
| `task_stream` | Task observation transport |
| `terminal_event` | Terminal event model |
| `tls` | TLS client configuration: provider, bundled roots and operator CA |
| `turn_usage` | Turn usage accounting |
| `workstream` | Workstream attach, exit checkpoint and detach for a coding session |
| `work` | State, keys and drawing of the work screen |
| `world_command` | `/world` door parsing into the served world operations, with closed local refusals |
| `world_view` | Text-first rendering of one served world envelope |

The binary in `main.rs` declares these private modules.

| Module | Responsibility |
|---|---|
| `cli` | Argument processing |
| `composer` | Task composition input |
| `headless` | Unary prompt and observation without a terminal |
| `host_log_view` | Host log pane |
| `inspector_view` | Run inspector pane |
| `local_runtime` | Explicit local ACP runtime launch |
| `local_terminal` | Opens the terminal of the work screen and gives it back |
| `local_work` | Runs the work screen with the local backend |
| `presentation` | Palettes, viewports and drawing helpers |
| `public_details_view` | Collapsed public details pane |
| `session` | Interactive session state and event loop |
| `spatial_graph` | Read-only spatial execution graph |
| `task_history_view` | Paged task history pane |
| `theme_tokens` | Generated canopy palette constants from the design token package |
