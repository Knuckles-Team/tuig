# TUIG-RUNTIME test specification

## Current native acceptance target

All frontend acceptance targets the Rust/Ratatui `tuig` executable. The native-only
cutover amendments and the 2026-10-27 mapping in `plan.md` supersede historical
Python/Textual implementation pointers below. Preserve their positive and negative
behavioral obligations. Historical fixture receipts remain explicitly historical;
Python may still implement test harnesses and packaging checks. Port unfulfilled
frontend cases to native contract/PTY/installed-binary tests without restoring the
removed frontend. Source fixtures alone do not establish a served journey, and
this documentation reconciliation advances no delivery state.

| Requirement | Layer and fixture | Expected positive result | Required negative proof |
|---|---|---|---|
| TUIG-RUNTIME-R001.1 | Unit command parser plus `httpx.MockTransport`; installed generated registry artifact | Known op and object params produce one versioned request with correct envelope | Empty ID, malformed JSON, array input, unknown op, missing registry file and digest mismatch make zero effect requests |
| TUIG-RUNTIME-R001.2 | Client transport with loopback and remote URLs, fake bearer | Verified caller header reaches remote Arbora only over TLS | Remote HTTP, absent/invalid bearer, credential in exception/log/snapshot all fail |
| TUIG-RUNTIME-R001.3 | A2A fake server issues a PLAN with binding and expiry. | One `/confirm` resumes exactly the issued plan. | Tampered op/input/digest/subject, expired plan and replay fail before effects. The server also rejects stale leases. |
| TUIG-RUNTIME-R001.4 | Mock error envelope, timeout, disconnect and malformed JSON. | Typed success renders and chat remains functional. | Every failure renders an error. The session stays usable and never reports success. |
| TUIG-RUNTIME-R001.5 | Pending A2A task with `input-required` and approval metadata | Pending request is displayed. No effect is asserted | `approvals.*`, fleet grant, missing signed exchange and wrong pending-call binding are refused. Enabling approval requires separate served receipt |
| TUIG-RUNTIME-R001.6 | Clean Python 3.12 base environment and supported optional-client environment | Base chat works. Compatible optional install enables `/op` | No compatible client yields clear `CLIENT_UNAVAILABLE` and no untyped fallback |
| TUIG-RUNTIME-R001.7 | Route and pilot tests | Legacy screens still render or use served replacement | No Meristem knowledge-graph import, duplicate transport or invisible command fallback |
| TUIG-RUNTIME-R001.8 | Compiled-native PTY test against a served Arbora fixture | Preapproval binding gates permission suppression and queued, running and completed states display | Missing, expired, revoked or mismatched preapproval does not bypass the permission prompt |
| TUIG-RUNTIME-R001.9 | Rust integration test over the production client configuration (`tls::client_config`) and a rustls server fixture over an in-memory duplex | The configuration lists the ML-KEM-class hybrid group first and keeps the classical groups. A hybrid-only server negotiates the hybrid group over TLS 1.3 and a classical-only server still completes | A configuration with only the bundled roots fails against the fixture root; the HTTPS-only, credential and loopback rules of TUIG-RUNTIME-R001.2 are unchanged |
| TUIG-RUNTIME-R001.10 | Rust integration test of `tls::client_config_from_pem` and `ArboraClient::with_trust` with a runtime fixture CA | A fixture CA in PEM builds a configuration that completes the R001.9 handshakes | PEM text with no certificate and a missing file refuse with their named messages |
| TUIG-RUNTIME-R011.1 | Rust unit test of CodingSessionView with each of the six capabilities and one unknown method | The view holds root, capabilities, pending request and session ID, and accepts exactly the six methods. | An unknown method maps to a typed CAPABILITY_NOT_GRANTED refusal and the view holds no policy. |
| TUIG-RUNTIME-R011.2 | Rust integration test: scripted ACP stream sends fs/read_text_file for a temp-dir file | A read inside the root returns the file text and prompts zero times. | A capability outside producer-granted scope is refused and no local policy grants it. |
| TUIG-RUNTIME-R011.3 | Rust integration test with a temp root, a parent-segment path, an absolute path and an outward symlink | A path inside the root resolves and is served. | Parent segments, absolute paths and symlinks leaving the root are refused with PATH_OUTSIDE_ROOT and zero bytes read or written. |
| TUIG-RUNTIME-R011.4 | Rust integration test: scripted write request over a temp file, approve then deny | The diff of old and new text is shown first, and approval writes the new bytes once. | A denied write leaves the file bytes unchanged and sends an APPROVAL_DENIED error. |
| TUIG-RUNTIME-R011.5 | Rust integration test: scripted terminal/create request with a marker command | Command line, working directory and danger level are displayed before approval, then the command runs once. | A denied command spawns zero processes. |
| TUIG-RUNTIME-R011.6 | Rust integration test: approved terminal/create running a multi-line then oversized output command | Output arrives in order during the run and wait_for_exit returns the exit status. | Output above the limit carries the truncation marker, and terminal/kill ends the process. |
| TUIG-RUNTIME-R011.7 | Rust integration test: restart the client against a producer fixture with durable session support | A resumed session reattaches and displays the same pending write unanswered. | Resume grants nothing and applies no change before approval. |
| TUIG-RUNTIME-R011.8 | Rust integration test: scripted ACP stream carrying one host request | A request in the stream reaches CodingSessionView exactly once. | A foreign session or duplicate request ID does not reach the view. |
| TUIG-RUNTIME-R011.9 | Rust integration test: run the binary in a temp directory against a scripted ACP backend | The default root is the current directory and session/new carries it. | An explicit root argument overrides the default. No second entry point exists. |
| TUIG-RUNTIME-R011.10 | Rust integration test: one scripted request per refusal reason | Each reason produces one JSON-RPC error response with its typed code. | Each refusal causes zero host effects, and an untrusted root opens no session. |
| TUIG-RUNTIME-R011.11 | Native integration test in native/tuig/tests/coding_session.rs driving CodingApprovalState::decide with a write request holding a secret-looking body and environment value. | DecisionRecord text names session, method, path or command digest, decision and decider. | Record text and rendered buffer must not contain file body, environment value or credential. |
| TUIG-RUNTIME-R011.12 | Native PTY test in native/tuig/tests/coding_session.rs with a temporary root and a fake gateway sending write requests. | Diff is displayed, approval writes the file inside the root. | A path outside the root is refused and no file is created outside the root. |
| TUIG-RUNTIME-R011.15 | Rust integration test: `native/tuig/tests/work_screen.rs::one_connection_keeps_conversations_apart_and_survives_unknown_news` | The step is served, asked about or refused. | Refusal CAPABILITY_NOT_GRANTED changes nothing. |
| TUIG-RUNTIME-R011.15.1 | Rust integration test: `native/tuig/tests/folder_host.rs::a_yes_is_spent_by_exactly_the_step_it_was_for`, `native/tuig/tests/folder_host.rs::an_old_or_unoffered_answer_changes_nothing`, `native/tuig/tests/folder_host.rs::stopping_a_turn_closes_its_questions_and_forgets_its_yes` | One yes leads to at most one step. | Refusal APPROVAL_DENIED changes nothing. |
| TUIG-RUNTIME-R011.15.2 | Rust integration test: `native/tuig/tests/folder_host.rs::a_file_that_changed_after_the_question_is_not_overwritten` | The file holds the new text, or its own text and a refusal. | Refusal FILE_CHANGED changes nothing. |
| TUIG-RUNTIME-R011.15.3 | Rust integration test: `native/tuig/tests/folder_host.rs::a_yes_for_the_session_covers_plain_edits_in_the_folder_only` | Only plain edits run without a question. | No other step runs. |
| TUIG-RUNTIME-R011.15.4 | Rust integration test: `native/tuig/tests/folder_host.rs::no_path_and_no_link_leads_out_of_the_folder`, `native/tuig/tests/folder_host.rs::reads_give_text_or_say_why_not` | The step stays inside the folder. | Refusal PATH_OUTSIDE_ROOT, NOT_FOUND, NOT_TEXT changes nothing. |
| TUIG-RUNTIME-R011.15.5 | Rust integration test: `native/tuig/tests/folder_host.rs::search_and_list_know_what_belongs_to_the_work` | The server gets bounded text. | Refusal PATH_OUTSIDE_ROOT, NOT_FOUND changes nothing. |
| TUIG-RUNTIME-R011.15.6 | Rust integration test: `native/tuig/tests/folder_host.rs::a_question_names_what_a_command_can_do` | Known dangers stand above the change or command. | No other step runs. |
| TUIG-RUNTIME-R011.15.7 | Rust integration test: `native/tuig/tests/work_screen.rs::one_connection_keeps_conversations_apart_and_survives_unknown_news`, `native/tuig/tests/work_screen.rs::a_yes_after_the_stop_does_nothing`, `native/tuig/tests/work_screen.rs::leaving_cancels_and_closes_even_when_nobody_reads_the_news`, `native/tuig/tests/work_screen.rs::an_answer_to_nothing_ends_the_connection_and_sends_nothing_again` | Each conversation gets its own news only. | Refusal CAPABILITY_NOT_GRANTED changes nothing. |
| TUIG-RUNTIME-R011.16 | Rust integration test: `native/tuig/tests/folder_host.rs::a_command_gives_its_last_output_and_its_end` | The server gets output and exit, and nothing stays behind. | Refusal NOT_FOUND changes nothing. |
| TUIG-RUNTIME-R011.16.1 | Rust integration test: `native/tuig/tests/folder_host.rs::a_command_gives_its_last_output_and_its_end` | The server gets the end of the output with a marker. | No other step runs. |
| TUIG-RUNTIME-R011.16.2 | Rust integration test: `native/tuig/tests/folder_host.rs::ending_a_command_ends_all_that_it_started` | No process of the group runs any longer. | No other step runs. |
| TUIG-RUNTIME-R011.17 | Rust integration test: `native/tuig/tests/work_screen.rs::a_question_hides_nothing_of_the_change` | The person reads, answers and writes on one screen. | No other step runs. |
| TUIG-RUNTIME-R011.17.1 | Rust integration test: `native/tuig/tests/work_screen.rs::typing_pasting_and_a_bare_enter_never_approve`, `native/tuig/tests/work_screen.rs::an_answer_counts_only_for_a_question_that_was_seen` | An answer is sent only for a deliberate choice. | No other step runs. |
| TUIG-RUNTIME-R011.17.2 | Rust integration test: `native/tuig/tests/work_screen.rs::a_question_hides_nothing_of_the_change` | The person can read all that a yes is for. | No other step runs. |
| TUIG-RUNTIME-R011.17.3 | Rust integration test: `native/tuig/tests/work_screen.rs::a_message_waits_for_the_end_of_the_turn`, `native/tuig/tests/work_screen.rs::a_message_has_a_byte_limit_and_is_empty_after_it_is_sent`, `native/tuig/tests/work_screen.rs::a_long_conversation_is_bounded_and_says_so` | The message starts the next turn. | No other step runs. |
| TUIG-RUNTIME-R012.5.2 | Native integration test in native/tuig/tests/file_parts.rs against a served fixture accepting file parts. | One PNG part with its media type reaches the fixture. | An oversized file is refused with zero requests. |
| TUIG-RUNTIME-R012.5.2.1 | Native integration test in native/tuig/tests/file_parts.rs: paste a PNG path, a text path, a directory and a missing path. | One pending attachment with width and height. | Each bad path yields a notice and zero attachments. |
| TUIG-RUNTIME-R012.5.2.2 | Native integration test in native/tuig/tests/file_parts.rs with a scripted clipboard. | A PNG clipboard yields one attachment. A text clipboard yields text. | An absent clipboard yields the notice. |
| TUIG-RUNTIME-R012.5.2.3 | Native integration test in native/tuig/tests/file_parts.rs against served limits. | An in-limit image sends. | An image over each limit, a count over the limit and unavailable limits make zero requests. |
| TUIG-RUNTIME-R012.5.2.4 | Native PTY test in native/tuig/tests/file_parts.rs, with and without an inline-graphics answer. | The thumbnail shows when detected. The placeholder reads `[image: name WxH size]`. | A corrupt image shows the placeholder. |
| TUIG-RUNTIME-R012.5.2.5 | Native integration test in native/tuig/tests/file_parts.rs with a served fixture and a model-endpoint listener. | The fixture receives one image part. | The model listener receives zero requests. A refusal keeps the draft. |
| TUIG-RUNTIME-R012.5.2.6 | Native end-to-end test in native/tuig/tests/file_parts.rs from the event loop to the served fixture. | The fixture records one image part with the matching digest. | Each served refusal reason shows its notice. |
| TUIG-RUNTIME-R015.1 | Python source scan of native/tuig/src/*.rs plus counterexample fixture | Every function body is within the shared line limit | A synthetic oversized function fails with its file and line |
| TUIG-RUNTIME-R015.2 | Python source scan of cli.rs and main.rs helpers plus counterexample | Argument processing stays within the shared complexity limit | A synthetic over-branched function fails |
| TUIG-RUNTIME-R015.3 | Python source scan of lib.rs and run_inspector_client.rs plus counterexample | Client methods stay within the shared complexity and responsibility limits | A synthetic over-complex method fails |
| TUIG-RUNTIME-R015.4 | Python source scan of main.rs event loop plus counterexample | Key and mouse handlers stay within the shared complexity limit | A synthetic over-complex handler fails |
| TUIG-RUNTIME-R015.6 | Python source scan of composer.rs plus counterexample | Composer methods stay within the shared complexity limit | A synthetic over-complex method fails |
| TUIG-RUNTIME-R015.7 | Python source scan of native/tuig/src/*.rs plus counterexample | No function exceeds the shared nesting depth | A synthetic deeply nested function fails |
| TUIG-RUNTIME-R015.8 | Python configuration check of ci.yml and .pre-commit-config.yaml plus counterexample | Shared gates run with rust enabled and the secret hooks present | Removing a secret hook or skipping it in skip-hooks fails |
| TUIG-RUNTIME-R015.9 | Python scan of Rust and pytest test bodies plus counterexample | Each test contains an assertion on an observable result | A synthetic test with no assertion fails |
| TUIG-RUNTIME-R015.10 | Python README parse against tuig --help output plus counterexample | Each documented command and flag is accepted by the CLI | A documented unknown flag fails |
| TUIG-RUNTIME-R015.11 | Python README parse plus counterexample | README names the Rust/Ratatui purpose and the install and help commands | A README without Installation or purpose fails |
| TUIG-RUNTIME-R015.12 | Python README parse against CLI_HELP plus counterexample | README documents interactive, --prompt, --observe-task and --headless | Removing one entry point from README fails |
| TUIG-RUNTIME-R015.13 | Python README heading and link parse plus counterexample | Each top-level section is linked from a navigation list | An unlisted section fails |
| TUIG-RUNTIME-R015.14 | Python documentation parse and lockfile check plus counterexample | Docs use --frozen and --locked and uv.lock is tracked | An unlocked command or missing lockfile fails |
| TUIG-RUNTIME-R015.15 | Python README and docs parse plus counterexample | README links the architecture page and names the native entry path and Arbora boundary | Omitting the link or boundary fails |
| TUIG-RUNTIME-R015.16 | Python README link resolution plus counterexample | Each relative README link targets an existing file | A link to a missing file fails |
| TUIG-RUNTIME-R015.17 | Python CONTRIBUTING.md parse plus counterexample | Commands match ci.yml native steps and each source-map path exists | A source-map path that does not exist fails |
| TUIG-RUNTIME-R015.18 | Python metadata and file check plus counterexample | LICENSE is tracked and pyproject, Cargo and README agree on MIT | A missing LICENSE or mismatched license fails |
| TUIG-RUNTIME-R015.19 | Python source scan of native/tuig/src/*.rs plus counterexample | Each module is within the shared line limit | A synthetic oversized module fails |
| TUIG-RUNTIME-R015.20 | Python harness reading native/tuig/src; synthetic Rust source fixture | Every impl block in the real tree is within the shared threshold. | A synthetic impl above the threshold is reported with file and type. |
| TUIG-RUNTIME-R015.21 | Python harness scanning use lines in native/tuig/src | presentation.rs imports no client or transport symbols. | A synthetic presentation module importing ArboraClient is rejected. |
| TUIG-RUNTIME-R015.22 | Python harness scanning native/tuig/src for env reads outside main.rs | Environment reads occur only in main.rs; library constructors take arguments. | A synthetic library module calling env::var is rejected. |
| TUIG-RUNTIME-R015.23 | Python harness comparing lib.rs mod list with docs/architecture.md | Every public module is named in the architecture page. | A synthetic undocumented module is reported. |
| TUIG-RUNTIME-R015.24 | Python harness reading docs/concepts.md and native/tuig/src | Each declared concept resolves to an existing source file. | A concept naming a missing file is reported. |
| TUIG-RUNTIME-R015.25 | Python harness over docs/ and native/tuig/src | No reference lacks a declaration. | A synthetic reference to an undeclared concept fails. |
| TUIG-RUNTIME-R015.26 | Python harness scanning native/tuig/tests/*.rs and tests/test_native_*.py | Every test file binds at least one existing row ID. | A synthetic test file without a binding is reported. |
| TUIG-RUNTIME-R015.27 | Python harness scanning native/tuig/src | Each function above the threshold has a spec comment naming an existing row. | A long synthetic function without a comment is reported. |
| TUIG-RUNTIME-R015.28 | Python harness invoking cargo with the CI arguments (skipped without a toolchain, reported as skipped) | Both commands exit zero on the real tree. | A synthetic warning in a temporary copy makes clippy fail. |
| TUIG-RUNTIME-R015.29.2 | Python harness running real pre-commit installs of the remaining hooks | Every remaining hook installs at its pinned SHA and executes cleanly. | A hook with a floating or altered rev is rejected. |
| TUIG-RUNTIME-R015.31 | Python harness reading pyproject.toml, native/tuig/Cargo.toml, native/tuig/Cargo.lock and uv.lock | All mirrors carry the current version. | A stale Cargo.toml version is reported. |
| TUIG-RUNTIME-R015.34 | Python harness measuring native/tuig/tests and tests | Every test file is within the threshold. | A synthetic oversized test file is reported. |
| TUIG-RUNTIME-R015.35 | Python harness counting test items | Every file is within the threshold. | A synthetic file above the threshold is reported. |
| TUIG-RUNTIME-R015.36 | Python harness checking each layer is non-empty and placed correctly | All three layers exist in their directories. | A served journey placed under native/tuig/tests is reported. |
| TUIG-RUNTIME-R015.37 | Python harness scanning native/tuig/tests for `mod support` and env isolation | Integration tests use the shared support module and clear the environment before running the binary. | A test starting the binary without clearing the environment is reported. |
| TUIG-RUNTIME-R015.38 | Python harness scanning native/tuig/tests | No test file duplicates listener setup. | A synthetic test binding TcpListener directly is reported. |
| TUIG-RUNTIME-R015.39 | Python harness scanning test bodies | Every test body contains an assertion. | A synthetic test body without an assertion is reported. |
| TUIG-RUNTIME-R015.40 | Python harness scanning assertions in native/tuig/tests and tests | Each test compares a concrete value. | A synthetic test with only is_ok() is reported. |
| `TUIG-RUNTIME-R015.41.2` | Python file scan of native/tuig/src env reads against docs/configuration.md | Every read name appears in the reference table and in help | A synthetic undocumented variable name fails the scan |
| `TUIG-RUNTIME-R015.42.1` | Rust unit test in presentation.rs plus Python docs assertion | Unknown theme name renders the tokyo-night palette; docs state the fallback | A documentation page without the fallback sentence fails |
| `TUIG-RUNTIME-R015.42.2` | PTY test with the compiled tuig binary and pyte screen capture | Named theme, unknown-name fallback and NO_COLOR values render the expected cell colors | A documentation claim naming a retired Python entry point fails |
| `TUIG-RUNTIME-R015.43` | Python parse of .env.example | Only AGENT_URL and AGENT_THEME with loopback values | Counterexamples with a credential, remote URL or shell expansion fail |
| `TUIG-RUNTIME-R015.48` | Python YAML parse of .github/workflows/ci.yml | native-checks runs cargo fmt --check and clippy with -D warnings and --locked | A copy without the clippy step or warning denial fails |
| `TUIG-RUNTIME-R015.52` | Python YAML parse of ci.yml | native-checks runs cargo test --locked and the junit no-skip assertion | A workflow lacking the test step or tolerating skips fails |
| `TUIG-RUNTIME-R015.54` | Python document check plus existing Rust coding-approval test | Assessment cites the example and the native refusal path | Assessment text claiming served approval or omitting scope fails |
| `TUIG-RUNTIME-R015.55` | Python gate-config and tree scan | Metadata, layout and public-surface hooks are configured for both stages | A config missing the public_surface table or spec hook fails |
| `TUIG-RUNTIME-R015.56` | Python gate-config and tree scan | Full tree measured against R015.1-R015.7, R015.19-R015.20 and R015.34-R015.35 | A changed-file-only baseline is rejected |
| `TUIG-RUNTIME-R015.57` | Python gate-config and tree scan | Source, secret and dependency scans are configured against Cargo.lock and uv.lock | A configuration without a dependency scan fails |
| `TUIG-RUNTIME-R015.58` | Python gate-config and tree scan | Line and branch coverage are each at least 80 percent for native and harness code | Heuristic scores or test counts are rejected as evidence |
| `TUIG-RUNTIME-R015.59` | Python gate-config and tree scan | Strict documentation build, link check and example checks pass | A broken link or stale example fails; missing checks remain open |
| `TUIG-RUNTIME-R015.60` | Python gate-config and tree scan | Presentation modules do not import transport internals; every module has a recorded responsibility | A presentation module that imports client internals fails |
| `TUIG-RUNTIME-R015.61` | Python gate-config and tree scan | Every declaration has an implementation reference and test binding | An orphan declaration or missing binding fails |
| `TUIG-RUNTIME-R015.62` | Python gate-config and tree scan | All hooks are pinned by revision and run at both stages | A skipped hook or unpinned revision fails |
| `TUIG-RUNTIME-R015.63` | Python gate-config and tree scan | Collection, execution and outcome of every test are recorded | An unexplained skip or expected failure fails |
| TUIG-RUNTIME-R015.64 | pytest reads pyproject.toml, uv.lock, Cargo.toml and Cargo.lock | every authoritative version mirror equals the current version | a drifted mirror or a stale lock fails; historical reports are ignored |
| TUIG-RUNTIME-R015.65 | pytest scans native/tuig/tests and tests for spec bindings and fixtures | every test has a binding, shared fixtures and a specific assertion | a test with only counts or no assertion on a wrong result fails |
| TUIG-RUNTIME-R015.66 | pytest parses main.rs env reads, CLI_HELP, docs/configuration.md and .env.example | each read variable is documented with its default | an undocumented or stale variable fails |
| TUIG-RUNTIME-R015.67 | pytest reads the 17-domain matrix and rows R015.55-R015.66 | every domain and every row has passing evidence | one failed or missing domain fails acceptance; no averaging |
| TUIG-RUNTIME-R015.68 | pytest parses the domain matrix in test-spec.md | seventeen separate receipts list completed checks and remaining gaps | an omitted domain or a bare grade fails |
| TUIG-RUNTIME-R015.69 | pytest reads the finding inventory and the current scan output | each stable identifier has resolution evidence | closure inferred from a count fails |
| TUIG-RUNTIME-R015.70 | pytest installs the built wheel outside the checkout and runs `tuig --help` plus a loopback unary task | the installed command prints help and completes one task | a checkout-relative or missing binary fails |
| TUIG-RUNTIME-R015.71 | pytest launches the installed command against a loopback HTTP fixture with denied and empty responses | an authenticated empty read is reported as empty | a denied request is never shown as empty |
| TUIG-RUNTIME-R012.3.2.2 | pytest drives the installed client against a served stack restarted between turns, with two stored contexts | the selected older context shows prior turns and the model receives them | foreign context, unsupported profile or incomplete history is refused with no fresh-context fallback |
| TUIG-RUNTIME-R002.1.3.2.2.2.4 | pytest drives the compiled native UI against a served Arbora stack with stream, drop and reconnect | session continuity, replay, resnapshot and reconnect restore the same conversation | a missing cursor or dropped stream never silently restarts or duplicates a turn |
| TUIG-RUNTIME-R008.2.3.2.2.4 | pytest drives the compiled native UI over a PTY against a served stack, with and without NO_COLOR | all tokens, selection and keyboard actions work and scroll position is retained | no-color output carries no color escapes; reduced motion shows no animation |
| TUIG-RUNTIME-R012.6.2 | cargo integration test in native/tuig/tests/turn_usage.rs with a loopback served usage.read fixture | turn and session tokens and cost render with labels | a refused or missing value shows unavailable, never zero |
| TUIG-RUNTIME-R012.1.2 | pytest drives the compiled native UI against a served stack through polling, streaming, tool blocks and cancel | a live turn streams, shows tool blocks and cancels on request | polling is never reported as streaming; a crashed active turn is not resumed |
| TUIG-RUNTIME-R008.2.3.2.2.2.2.2.2 | Compiled-binary PTY test with loopback task fixture, both color modes | Keyboard-only navigation, confirmation activation and composer focus restoration succeed | Mouse-only paths, color escapes under no-color and lost composer text fail the case |
| TUIG-RUNTIME-R012.3.1.1 | Native integration test against a loopback HTTP fixture serving tasks/list pages | Previous page reuses its original cursor and shows only the current page | Duplicate input, late completions and failed reads leave no stale rows or replies |
| TUIG-RUNTIME-R010.12.2 | Native integration test with three-level graph fixtures at 40 columns | Separate spawned_child and depends_on edges, breadcrumbs and adjacency lists are keyboard reachable | Invalid locators and missing ancestors refuse; the composer target never changes |
| TUIG-RUNTIME-R016 | Compiled native binary captured by `scripts/capture_native_gallery.py`; `tests/test_native_gallery.py` | Committed SVG assets match fixture digests and carry a synthetic label | An unsafe SVG, a stale digest or a missing provenance label fails |
| TUIG-RUNTIME-R008.3.2 | Compiled PTY in both color modes (`tests/test_native_window_pty.py`) and presentation unit tests | Canopy theme, navigation, search and contrast pass in color and no-color modes | A skipped optional test or a collection-only run cannot close the row |
| TUIG-RUNTIME-R008.5 | Unit tests comparing `native/tuig/src/theme_tokens.rs` with generator output from the pinned downloaded package payload, sampling that payload | The canopy constants equal the package's dark-theme values; the pin names the published package; a hand-edited constant fails the bound test | A stale generated module fails `--check` naming the file |
| TUIG-RUNTIME-R008.5.1 | Source-tree scan over every `native/tuig/src/*.rs` except the generated `theme_tokens.rs`; the scan reads the constants' values from the module itself and fails on any package value appearing as a hex or decimal-RGB literal elsewhere | Every canopy colour a panel paints resolves to a generated constant; the scan finds no raw package-value literal | A hex or decimal-RGB package value in any panel file fails the scan naming the file and line |
| TUIG-RUNTIME-R008.6 | Native buffer tests render every view at TestBackend widths 40, 100 and 320 columns | At each width every view draws without panic, the borders paint at the area edges and the canopy constants still paint | A width at which a view panics, loses its borders or overflows the area fails the test |

## Integration and acceptance receipts

1. Build and install wheels from pinned public revisions of this TUI and Arbora. Verify the generated operation registry is packaged, not only importable from a source checkout.
2. Use a reproducible local Arbora service fixture to prove discovery, authenticated invocation, PLAN confirmation, error envelope and read-only chat continuity. A contributor must be able to run this without an organization network.
3. Run command, client and component tests, type/lint checks and package metadata checks. Run the CI matrix on supported Python versions. Capture exact public commit/check links in `status.json`.
4. Separately prove the served human-to-WorkItem approval binding before enabling approval routes. A pending task display is not an approval receipt.
5. Run configured CCCC, `jscpd` and Dupehound ecosystem checks if installed. They are currently absent from this repository's tracked configuration. Record that as an acceptance gap until thresholds and commands are published. Review KISS against the reuse table in `plan.md`.

No manual-only proof substitutes for the negative tests. If a live identity provider is unavailable, keep approval disabled and acceptance pending. Baseline tests must not require private infrastructure.

## Operator documentation and installed-entry receipt

R015.11, R015.14 and R015.17 now have installation instructions and a contributor guide.
The guide identifies tools, executable commands and source responsibilities.
Documentation contracts reject five installation mutations and three contributor-guide mutations.
Both positive documentation contracts fail against the unchanged main documentation at 612446cb.
A real `uv sync --frozen --offline` rejects a checkout without its lockfile.

On GR1080, Python 3.14.7 and uv 0.12.21 ran these documented commands successfully:

- `uv sync --frozen`
- `uv run --frozen tuig --help`
- `uv sync --frozen --extra test`
- `uv run --frozen --extra test pytest tests/test_source_quality.py -q`: 7 passed.

The commands used an isolated copy of tracked source and an external environment.
A wheel built with `uv build --wheel` was installed into a separate environment using exported lock constraints.
With TUI_TEST_INSTALLED_ENV set to that environment, R015.70's installed-entry test passed.
It runs outside the checkout, verifies installed metadata and import location, then invokes the real console script.
Help and invalid arguments make no recorded fixture GET or POST requests.
A valid headless prompt sends one message/send and renders the loopback fixture response.
The fixture is not an installed Arbora service and does not qualify authenticated denial or empty results.
Without TUI_TEST_INSTALLED_ENV, this test skips; that skip is not installed-entry proof.

The combined operator-documentation, installed-entry, source-quality, CLI-documentation and docs-layout suite passed 40 tests.
No runtime behavior, package version or dependency changed. R015.10 and R015.12 full documentation accuracy remain open.
Version-analysis requirements, R015.71 installed served behavior, native and release performance acceptance remain open.

## README navigation and architecture receipt

R015.13 adds navigation to every top-level README section. The existing native usage note now belongs to Usage, not License.
R015.15 explains the Python entry paths, shared client, A2A task flow and separate Arbora process.
Source links identify the entry module, application, headless driver, client, screens, widgets and separate Rust implementation.
Both documentation contracts reject the unchanged README at d6fb8293 because the required sections are absent.
Four navigation counterexamples reject missing, stale and duplicate targets.
Five architecture counterexamples reject wrong process boundaries, transport, source paths and implementation claims.
The source check confirms both Python consumers call the shared client factory.

On GR1080 with Python 3.14.7, this focused suite passed 54 tests:

```bash
python -m pytest tests/test_readme_navigation.py tests/test_operator_documentation.py tests/test_import_guard.py tests/test_cli_documentation.py tests/test_headless.py -q
```

Existing subprocess import guards verify that application and headless imports do not load the heavy backend.
The headless import guard also rejects a Textual import. Existing parser and headless tests cover dispatch, rendering and authentication.
These checks support the architecture explanation; they do not qualify all advertised features or full native parity.
R015.16 already has detailed-documentation links and receives no new completion credit.
R015.10 and R015.12 remain open. Other feature claims and the detailed architecture page still need a separate audit.
The exact-main qualification receipt from PR 137 remains the broad-suite baseline; this batch does not rerun that suite.
Its coroutine-finalization warning remains unresolved. Live-service, installed-service and release-performance acceptance remain open.

## Environment inventory receipt

R015.41.2 adds missing native task controls, terminal detection and shell selection to the configuration reference.
It documents all 24 dynamic schema aliases, exact-key precedence, empty values, coercion and expansion behavior.
The source audit covers direct Python getenv/environ reads and native env::var reads throughout both implementations.
Dynamic key lookups remain explicit; arbitrary inherited subprocess and dependency variables are not terminal configuration keys.
The inventory rejects unchanged documentation at bb988ba2, three new undocumented read patterns and three documentation mutations.

On GR1080 with Python 3.14.7, the following focused suite passed 79 tests:

```bash
python -m pytest tests/test_environment_inventory.py tests/test_notifications.py tests/test_cli_documentation.py -q
```

Tests exercise each uppercase schema alias, lowercase precedence, empty overrides, boolean and integer conversion, and literal environment strings.
A file-backed test proves environment, local TOML, global JSON and schema precedence, including removal of the environment override.
Existing notification and CLI tests support terminal detection and directory behavior.
No settings behavior, credential policy, native code or dependency changed.
This receipt documents lookup support; it does not prove that every setting changes runtime behavior.
Native source reads were audited against existing code. The exact-main receipt from PR 137 remains the broad Python/native baseline.
Its coroutine-finalization warning remains unresolved. Installed-service, live-service and release qualification remain open.

## Shared fixture settings isolation receipt

R015.37 repairs the shared pytest fixture, which previously isolated session data but left developer settings reachable.
The fixture now redirects global configuration and the default local settings file into each test directory.
Pytest restores the data/configuration environment and default settings paths after each test.
Explicit settings paths remain available to tests.

The regression copies the production conftest into a child pytest suite with disposable developer sentinel files.
Two child tests verify default isolation, persistence within one test, no cross-test leakage and explicit-path independence.
A session-finish check verifies restored environment and default settings path. Parent checks verify untouched sentinel files.
On unchanged main 36de5343, both child cases fail because the default settings path remains outside the test directory.
No real developer files are used in that counterexample.

GR1080 validation used Python 3.14.7 and the existing qualification environment with Arbora 0.1.7:

- The fixture, widget, settings/MCP, environment, mounted-command and CLI suite passed 280 tests.
- `PYTHONPATH=. python -m pytest tests -q -n 4 --tb=short` passed 1,720 tests, with four skips and six snapshots passed.
- The broad run reported no warning. This does not establish the cause or repair of PR 137's intermittent coroutine-finalization warning.

The initial older environment lacked Arbora and failed collection of the mounted-command module; no tests passed from that attempt.
The qualification environment was reused without dependency changes, under its existing no-deps Arbora policy.
The broad Python rerun was necessary because this autouse fixture affects the entire suite.
Native code did not change; the existing exact-main native receipt remains the baseline.
Skipped optional cases confer no new installed/native acceptance. R015.38 and broad assertion-quality requirements remain open.
No application runtime behavior or user configuration changed.

## Structure parity rows

| Requirement | Layer and fixture | Expected positive result | Required negative proof |
|---|---|---|---|
| TUIG-RUNTIME-R003 | File-level unit test in `tests/test_skill_package.py` | Wheel contains the skill | Skill missing from wheel fails (planned) |
| TUIG-RUNTIME-R004 | Child proofs in `tests/test_precommit_hooks.py` | Shared spec enforcement and weekly repository checks follow policy | Missing coverage or a nonblocking spec command fails |
| TUIG-RUNTIME-R005 | File-level unit test in `tests/test_docs_layout.py` | Four pages exist and are in nav | A page absent from nav fails |
| TUIG-RUNTIME-R006 | File-level unit test in `tests/test_precommit_hooks.py` | Both sections present | A missing section fails |
| TUIG-RUNTIME-R007 | File-level unit test in `tests/test_docs_layout.py` | Workflow calls pipelines at main | A SHA pin fails |
| TUIG-RUNTIME-R008 | File-level unit test in `tests/test_app_handlers.py` | Default theme and no-colour fallback hold | An unknown theme name falls back, not crashes (planned) |
| TUIG-RUNTIME-R008.1 | Production native draw function with Ratatui TestBackend. | Resize from 100 to 40 columns preserves wrapped discovery status and complete keyboard help. Tokyo Night tokens render. | Nonempty NO_COLOR resets foreground and background. Unsupported AGENT_THEME falls back without panic. |
| TUIG-RUNTIME-R009 | File-level unit test in `tests/test_docs_layout.py` | Four headings present | A missing heading fails |

## Cross-terminal presentation inventory

This inventory binds existing R008 rows without closing full presentation acceptance.

| Existing requirement | Evidence and remaining limits |
|---|---|
| R008 keyboard access | `test_presentation_resize.py` verifies sidebar reopening focuses its tabs, arrow navigation, resize and composer return. The baseline targets a non-focusable container. |
| R008.2.1 baseline tokens | Existing Python contrast tests and native presentation tests check the four baseline palettes. They do not qualify every accent/widget combination. |
| R008.2.2 viewport behavior | Native production viewport tests retain requested rows through refresh and resize. Mounted Python tests preserve a multiline draft and available reading space. |
| R008.2 retained parity | `test_presentation_pty.py` tests both production terminals against one loopback task fixture. It checks reading, paging, resize, theme redraw, visible-row retention through switching, color suppression and clean exit. Navigation makes no extra recorded POST requests. GET activity is not asserted. |

The PTY matrix uses 100x30 and 40x16 viewports, with and without nonempty NO_COLOR.
Python uses the actual module command; native uses an explicitly compiled current binary.
The fixture serves a unary task and an empty skills list. It is not installed Arbora or live backend qualification.
The test requires optional pyte and TUI_NATIVE_TEST_BINARY for native cases. Missing prerequisites skip those cases and do not count as passes.
Python keeps Textual monochrome behavior; native resets foreground/background. Empty NO_COLOR semantics still differ.
Full selection, all-view contrast, reduced-motion parity, served authentication and release performance remain open.

## Planned run-surface acceptance

These tests are planned, not execution receipts. Each test must bind its exact requirement ID.
Each case must enter the production UI, existing client, and a served Arbora operation fixture.
A mocked widget value alone must not count as served evidence.

| Requirement | Planned test | Positive served requirement | Negative served requirement |
|---|---|---|---|
| TUIG-RUNTIME-R010.1 | `tests/test_run_inspector_contract.py::test_run_read_uses_arbora_operations` | A selected run must render through the served operation and existing client. | Absent registration, timeout or denial must display unavailable without direct engine calls. |
| TUIG-RUNTIME-R010.2 | `tests/test_run_inspector_contract.py::test_harness_config_shown` | A committed configuration must retain its reference and values through the client. | Missing or inaccessible configuration must not use defaults or the latest configuration. |
| TUIG-RUNTIME-R010.3 | `tests/test_run_inspector_contract.py::test_context_and_cost_shown` | Measured zero must render as zero; aggregate cost must retain its solved-task label. | Null values must display unavailable; zero-solved abstention must not render zero cost. |
| TUIG-RUNTIME-R010.4 | `tests/test_run_inspector_contract.py::test_plan_read_only` | A fresh matching snapshot must preserve item order, revision and AU statuses. | Expired, wrong-run, regressing or unavailable snapshots must reveal no items or edit controls. |
| TUIG-RUNTIME-R010.5 | `tests/test_run_inspector_contract.py::test_termination_reasons_distinct` | Each of final_answer, context_overflow, stuck, step_budget and error must have its own label. | Unknown or missing reasons must display unavailable; overflow and stuck must not collapse to generic failure. |
| TUIG-RUNTIME-R010.6 | `tests/test_run_inspector_contract.py::test_run_surface_end_to_end` | A served fixture must render summary, configuration, context, cost and an available plan. | Denied reads after success must clear prior protected values; the UI must stay responsive without fabricated data. |

<!-- spec-definition-patch:r002-consumer-tests -->
## TUIG-RUNTIME-R002 acceptance matrix

The served acceptance uses the normal mode selector, public adapter, authenticated Arbora reader and production TUI. Mocks may support unit tests. They cannot replace this path.

| ID | Positive case | Negative and boundary case | Evidence |
|---|---|---|---|
| TUIG-RUNTIME-R002.1 | The canonical transport authenticates a session. It streams a reply and cancels an active turn. | Keep the prior route until all original cases pass. A transport failure never reports success. | Served session, authentication, streaming and cancellation results. |
| TUIG-RUNTIME-R002.2 | A ready v1 receipt binds host, mode, endpoint, session, workspace and an authenticated web_logs preference. | Missing or unbound preference, altered version, readiness, expiry, tenant, host, endpoint, session, workspace or generation yields zero reader calls. | Receipt and handoff fields, producer response and read counts. |
| TUIG-RUNTIME-R002.3 | The public adapter sends the opaque reference to the injected reader. | Missing reader or reference returns unavailable and makes zero reads. The TUI never reads a filesystem path. | Observation through the adapter and served call path. |
| TUIG-RUNTIME-R002.4 | With web_logs=true, terminal and both modes render one record through /logs and Ctrl+V during chat. | With web_logs=false or absent, terminal/both make zero TUI reads and chat continues. Web mode makes zero TUI reads for either value. The host redacted sink remains enabled. Literal content cannot inject markup or controls. Local input cannot change producer authority. | Served mode/preference matrix, TUI read counts, chat observations and host sink record. |
| TUIG-RUNTIME-R002.5 | Two tenants share one workspace; each receives its own ordered records. Rotation emits a gap. Reconnect reauthorizes. | Foreign or revoked refs return no records or offsets. The UI clears old state. Slow rendering cannot block HTTP. | Per-tenant sequences, gaps, queue high-water marks, denial clearing and cancellation time. |
| TUIG-RUNTIME-R002.6 | A live host request appears beside chat in terminal/both when web_logs=true. Disabled preference keeps chat and the host sink available. | Missing/unbound preference, web mode, or disabled terminal/both yields zero TUI reads. Revocation clears state before reconnect. Slow rendering leaves live HTTP responsive. | Seed 116117 creates two tenants with separate principals in one workspace. Each emits 128 request IDs. Run twice. Normalize timestamps. Compare ordered IDs, sequences and gaps per tenant. Exercise every mode with web_logs on/off, rotation, reconnect, revocation and denial. Measure request-to-render time below two seconds. Track HTTP response, reader counts, host sink availability and producer/consumer revisions. Save no credentials or raw logs. |

Limits: one read in flight and 128 records per batch. Cap each record at 16 KiB. Cap pending data at 128 records or 2 MiB. Keep the view to 1000 lines. Use a one-second read timeout and five-second cancellation timeout. Replay compares IDs, order and gaps. Ignore wall-clock values.
<!-- /spec-definition-patch -->

## Rust migration acceptance (R002, R008; preserves R001 and R010)

Run Python baseline and release-mode Rust candidate on the same host, terminal,
120x40 viewport, credentials scope and deterministic redacted fixture. Record
both exact heads, OS, CPU, memory, terminal, compiler, build flags and dependency
lock. Network readiness is measured separately from first usable local frame.
No benchmark has run for this definition.

| Metric | Procedure | Candidate acceptance target |
|---|---|---|
| Cold process | Start 30 fresh processes per candidate. Report p50/p95 exec-to-first usable frame. Record page-cache conditions separately. | p95 <= 200 ms and no worse than Python |
| RSS | Record process-tree peak and steady RSS after 60 seconds for identical 1000-line view | steady <= 40 MiB, peak <= 64 MiB and <= Python |
| Idle CPU | After 30-second settling, measure CPU-time/wall-time over 60 seconds without events | <= 0.5% of one core per client |
| p95 render | Send 10,000 events at 100/s. Measure adapter receipt to frame flush; include resize and key input. | p95 <= 50 ms, p99 <= 100 ms; no hidden drops |
| Multiple clients | Repeat with 1, 4 and 16 clients. Use shared and distinct principals. Include a slow reader and a disconnect. | Latency targets hold. No protected data crosses scope. Memory and queue limits hold. |

These are acceptance targets, not measured claims. If hardware cannot meet a
target, revise it with baseline evidence before acceptance. Report raw samples,
percentile method and failures; do not average away a slow client. Broker trials
must include broker RSS/CPU in totals. At 16 clients, require at least 20%
lower total RSS or upstream request count, with no latency regression. Otherwise keep
direct access. Limit each transport subscriber to 128 events and 2 MiB; exceeding
either produces explicit backpressure/gap handling rather than silent loss.

Protocol cases cover unavailable message/stream and refused resubscribe and
plan/confirm. Test duplicate/out-of-order events, cursor expiry and interrupted
submit. Test authentication expiry, revocation after success, cancellation
before/after acknowledgement and reconnect during approval. Assert exact task/context/run bindings and zero
automatic effect retries. A stale or denied snapshot clears protected values.
Test Python and Rust against the same wire fixtures, then repeat through the
served Arbora entry point. A fake server pass is not served acceptance.

Broker qualification also checks socket/pipe permissions, impersonated
principal, mixed tenants, changed policy epoch, bounded retention and a slow
subscriber. Every rejected scope yields zero protected records. Record replay
sequences and resnapshot generation; no independent graph or MCP path is allowed.

## Incumbent coding-terminal cutover evidence

Start from working incumbent-terminal skill access and Arbora connectivity. Keep that
installation available while testing the native terminal. In each client,
discover and invoke the maintained development skill. Run two Arbora-managed
agents concurrently and stream both tasks. Cancel one without affecting the other.
Disconnect and recover the surviving task with unchanged task/context/run IDs.
Exercise approval denial, expired confirmation and identity mismatch. No client
may grant an effect locally. Compare served results and refusal behavior at
recorded client and Arbora heads. Cutover requires operator acceptance after
parity and performance evidence. Verify the incumbent coding terminal remains a working rollback path.

## Native discovery tests (R002.7)

Run cargo test with the Tuig native manifest at `native/tuig/Cargo.toml` after slot allocation.
The discovery integration tests serve real loopback HTTP responses. They verify
the existing Agent Card route, caller header, invalid endpoint refusal,
authentication errors, redirects, malformed cards and cancellation during a
pending response. Renderer tests use the terminal buffer to verify refusal and
unavailable task actions. The size-limit case checks bounded input. A Linux pseudo-terminal smoke passed discovery, refusal/retry, cancellation and
terminal restoration. These fixtures are not a served Arbora deployment receipt.

## Native presentation acceptance remainder

TUIG-RUNTIME-R008.2 remains pending. Test every supported theme, contrast, keyboard action, selection, scroll position and reduced-motion setting. Exercise the production native client against the declared presentation fixtures. Use the R002 render benchmark before acceptance. Discovery wrapping alone does not close this row.

## Native task correlation tests (R002.1.1)

Native tests consume the same task, status and text artifact fixture as the
Python normalizer. Assert three distinct IDs and preservation across valid events. Test missing task/context IDs, absent run without inference and each mismatched ID. Reject invalid status, artifact shapes and unknown kinds. Rejection must preserve the existing binding. Run the native
correlation integration test and the Python shared-fixture test. These tests do
not establish served Arbora streaming or cutover acceptance.

## Native task view

TUIG-RUNTIME-R002.1.4 tests select an existing task with AGENT_TASK_ID. Display separate task, context and run IDs, with missing run labeled unavailable. A denied refresh clears prior values. Empty selection makes zero requests. Run the binary under a pseudo-terminal against the production Arbora HTTP handlers and upstream test authority. Verify local cancellation and terminal restoration. This fixture does not qualify production identity or tenant isolation.

## Native snapshot transport

TUIG-RUNTIME-R002.1.2 runs loopback HTTP tests for tasks/get. Check the exact JSON-RPC request, credential and matching response. Reject HTTP errors, redirects, malformed or mismatched envelopes, invalid task shapes and oversized responses. TUIG-RUNTIME-R002.1.3 remains pending until the original served chat and recovery matrix passes.

## Native unary submission

TUIG-RUNTIME-R002.1.3.1 runs one native --prompt through message/send. Check
credential, fixed random request identity, returned task/context/run binding,
refresh and cancellation. Invalid arguments cause zero requests. Denied
credentials cause zero WorkItem admission. Lost acknowledgement or local abort
must display an unknown outcome; refresh cannot submit again. A controlled
storage port and the existing queue exercise the actual Arbora admission and
AU enqueue functions, including carrier verification. This does not prove
native engine durability or worker completion. TUIG-RUNTIME-R002.1.3.2 retains
all original served chat, streaming, continuity and recovery acceptance.

## Original cancellation acceptance slice

TUIG-RUNTIME-R002.1.5 uses the existing tasks/cancel producer. Check one confirmed
request, matching task/context/run identity and the server canceled state. Deny
a request and interrupt another after admission. Neither may report success.
Local interruption must label the remote outcome unknown. A later r action may
read state; it must not replay cancellation. Test confirmation dismissal and
discovery mode with zero effect requests. Enter the real Arbora HTTP handlers
and cancellation authority with a scripted work port. Record that boundary and
its exclusions. This slice does not close session, streaming or cutover checks.

## One-shot tool-task acceptance

| Requirement | Planned test | Required observation |
|---|---|---|
| TUIG-RUNTIME-R002.8.1 | `tests/test_one_shot_task_contract.py::test_one_shot_request_and_scope_model` | Model acceptance in requirements.md must pass through the existing task path. |
| TUIG-RUNTIME-R002.8.2 | `tests/test_one_shot_task_contract.py::test_one_shot_lifecycle_and_output` | Behavior acceptance in requirements.md must pass through the existing task path. |
| TUIG-RUNTIME-R002.8.3 | `tests/test_one_shot_task_contract.py::test_one_shot_uses_existing_task_transport` | Wiring acceptance in requirements.md must pass through the existing task path. |
| TUIG-RUNTIME-R002.8.4 | `tests/test_one_shot_task_contract.py::test_one_shot_preapproval_refusal` | Refusal acceptance in requirements.md must pass through the existing task path. |
| TUIG-RUNTIME-R002.8.5 | `tests/test_one_shot_task_contract.py::test_one_shot_evidence_and_reconnect` | Evidence acceptance in requirements.md must pass through the existing task path. |
| TUIG-RUNTIME-R002.8.6 | `tests/test_one_shot_task_contract.py::test_served_one_shot_scope_and_lifecycle` | Hot-path proof acceptance in requirements.md must pass through the existing task path. |

Seed 104 must create two principals, one workspace and a controlled connector with independently recorded effects.
Start the real CLI with one typed operation and its fixed idempotency key.
Observe one task, ordered output, separate task/context/run identifiers and a server terminal reason.
Test matching preapproval, absent approval, expiry, revocation, changed parameters, foreign principal and changed policy/registry revisions.
Only matching, admitted authority may allow an effect without a prompt; every other case must display pending or refusal.
The backend must observe zero unapproved effects and at most one connector operation invocation for the same admitted request.
Test duplicate events, out-of-order events, replay gaps, timeout after submission and cancellation before and after acknowledgement.
Reconnect must observe the same task and must not submit again.
Detach must print the task ID and preserve the remote task.
A new --observe-task process must authenticate again, observe the same task and make zero submission or confirmation calls.
Denied observation must reveal no output; denial after success must clear protected output.
Unknown JSON fields, duplicate keys and input above 64 KiB must cause zero network calls.
--override must never convert pending approval into authorization in this mode.
The fixture must record exact producer and consumer revisions and independent backend counts.
Unavailable producer contracts block acceptance; a mock client cannot replace served proof.

The fixture must send request JSON through standard input.
Assert that argv, stdout diagnostics, logs and exception messages contain neither raw parameters nor the preapproval reference.

## Coding session

- TUIG-RUNTIME-R011.1: Planned `native/tuig/tests/coding_session.rs::test_session_model_closed_capability_set`. Unknown methods must map to a typed refusal.
- TUIG-RUNTIME-R011.2: Planned `native/tuig/tests/coding_session.rs::test_capability_handlers_serve_local_host`. A read inside the root must return file text and prompt zero times.
- TUIG-RUNTIME-R011.3: Planned `native/tuig/tests/coding_session.rs::test_path_containment_refuses_escape`. Parent segments, absolute paths and symlinks leaving the root must be refused with zero bytes read or written.
- TUIG-RUNTIME-R011.4: `native/tuig/tests/folder_host.rs::a_write_shows_its_change_first_and_happens_once_after_a_yes`. A denied write must leave the file bytes unchanged.
- TUIG-RUNTIME-R011.5: `native/tuig/tests/folder_host.rs::a_command_shows_its_line_folder_and_danger_before_it_runs`. A denied command must spawn zero processes.
- TUIG-RUNTIME-R011.6: `native/tuig/tests/folder_host.rs::output_is_there_while_the_command_runs`. Output above the limit must carry the truncation marker and kill must end the process.
- TUIG-RUNTIME-R011.7: `native/tuig/tests/folder_host.rs::a_connection_that_comes_back_grants_nothing`. A resumed session must display the same pending write and apply no change before approval.
- TUIG-RUNTIME-R011.8: `native/tuig/tests/folder_host.rs::a_denied_unknown_or_malformed_step_does_nothing`. A request in the stream must reach `CodingSessionView` once.
- TUIG-RUNTIME-R011.9: Planned `native/tuig/tests/coding_session.rs::test_entry_point_opens_session_at_cwd`. Starting in a temporary directory must send that root at `session/new`.
- TUIG-RUNTIME-R011.10: `native/tuig/tests/folder_host.rs::every_refusal_has_its_reason_and_no_effect`. Each reason must produce one error response and zero host effects.
- TUIG-RUNTIME-R011.11: `native/tuig/tests/folder_host.rs::the_record_of_decisions_has_names_and_no_file_text`. The record must carry the decision and omit file content.
- TUIG-RUNTIME-R011.12: Planned `native/tuig/tests/coding_session.rs::test_headless_coding_session_write_and_containment`. The test must observe the diff, the approved write and the refusal.

The fake gateway sends requests only; the test asserts file bytes and process counts on the host.

## TUIG-RUNTIME-R010.7: Native inspector boundary

`native/tuig/tests/run_inspector.rs` imports the public library.
Six tests cover rendering, zero, configuration, distinct reasons, plan admission
and protected-value clearing. These fixtures do not prove served operations.
## TUIG-RUNTIME-R011.13: Native approval boundary

`native/tuig/tests/coding_approval.rs` imports the public library.
Seven tests cover the closed capability set, previews, exact choices, metadata
and unanswered reconnect state. These fixtures do not prove admission or host effects.
## Scoped acceptance proof

- `TUIG-RUNTIME-R008.2.1`: Native buffer tests check palette tokens, contrast, reset colors and stable frames.
- `TUIG-RUNTIME-R008.2.2`: Native buffer tests check paging, resize, Unicode, short results and small viewports.
- `TUIG-RUNTIME-R008.2.3`: Served parity and performance receipts remain required. Buffer tests alone cannot close this row.
- `TUIG-RUNTIME-R008.2.3.1`: Clear selection before mount without an error. Select actual text in the mounted application, then clear it. Check a real terminal startup, completed reply and clean exit.
- `TUIG-RUNTIME-R008.2.3.2`: Retain all parent presentation criteria, same-fixture Python/native journeys and the release-mode R002 performance procedure. Startup checks alone cannot close this row.
- `TUIG-RUNTIME-R002.1.3.2.1`: Native recovery tests check retry limits, binding, refusal and zero effect replay.
- `TUIG-RUNTIME-R002.1.3.2.2`: Full served receipts remain required. Local HTTP fixtures alone cannot close this row.

R010.8: Native decoder tests preserve measured zero and empty available plans.
They reject wrong-run, malformed, regressing and expired snapshots. Transport tests require registry membership and matching digests.
Local HTTP tests cover current-plan-only registries with credentials and explicit no-auth mode.
They assert run-ID-only requests, unavailable summary fields and no fallback after a failed summary read.
Malformed or unavailable summaries clear protected values. Plan-only decoder tests cover expiry and empty plans.
These local tests do not prove a served AU producer or production UI attachment.

R010.9 loop tests cover validated run selection, local cancellation, close, read refusal and idle plan expiry.
These local tests do not close the served R010.6 acceptance requirement.

- `TUIG-RUNTIME-R002.1.3.2.2.1`: Native task_stream tests prove bounded parsing and validation before cursor acknowledgement.
- `TUIG-RUNTIME-R002.1.3.2.2.2`: Served streaming and recovery receipts remain required; local decoder tests are insufficient.

## Unbound host-log refusal

TUIG-RUNTIME-R002.9 binds to tests/test_host_log_refusal.py. Mount the actual
application with AGENT_LOG_FILE set. Observe zero pathname opens. Exercise
/logs and Ctrl+V with focused input. Require the same refusal and cleared
old content. An absent source adds no client calls. These tests do not prove
an authenticated host-log reader or served tenant isolation.

- `TUIG-RUNTIME-R002.10`: Test bounded HTTP receipts and mounted log rendering, denial clearing, cancellation and borrowed resources. Separate controlled transport tests from a real Arbora sink fixture.

- `TUIG-RUNTIME-R002.11`: Use loopback HTTP for authenticated reference/read, denial, expiry and response limits. Test view cancellation, literal rendering and bounded retention.

R002.1.3.2.2.3 tests cover exact opt-in requests, legacy omission and both unavailable reasons.
They reject malformed, oversized, unsafe and foreign projections before display. Retained run bindings cannot change or appear later.
Renderer tests display literal commit identity and clear it after failed reads. These fixtures do not prove served recovery.

- `TUIG-RUNTIME-R002.11`: Version-two loopback responses preserve original log
  metadata in literal Python and native displays. A retained-history gap clears
  content and stops reads. Unknown conflicts and malformed metadata refuse.

| TUIG-RUNTIME-R010.4.1 | tests/test_current_plan_view.py | Read the selected run. Display its current plan. | Clear on refusal, refresh, cancellation, invalid data and expiry. |
| TUIG-RUNTIME-R012.4.2 | tests/test_served_fleet_usage.py | Read opaque pages and tenant totals. | Refuse failed or malformed reads. Do not invent totals. |
| TUIG-RUNTIME-R004.1 | `tests/test_precommit_hooks.py::test_spec_group_preserves_stages_and_trailer_fallback` | Group runs at commit, push and manual stages; explicit trailer fallback remains | Missing stage, fallback or retained blocking hook fails |
| TUIG-RUNTIME-R012.4.1 | Command dispatcher with real AgentClient and recording transport | One named unavailable notice | No REST or mutation request for any management subcommand |

| TUIG-RUNTIME-R004.2 | `tests/test_precommit_hooks.py::test_layout_and_surface_checks_follow_shared_advisory_policy` and `test_docs_only_pull_requests_run_the_spec_gate_in_the_shared_job` | Weekly checks and blocking spec CI cover documentation changes | Missing gate, a skip companion workflow or a suppressed failure fails |

| TUIG-RUNTIME-R012.4.3.1 | Partial dispatcher and usage entry-point coverage | `tests/test_registered_command_contract.py` (planned again for the window) checks every handler signature and real mounted AgentApp keyboard focus dispatch. Focus commands start no model turn. Exact command names survive Enter unchanged; ambiguous prefixes cannot select a sibling. A unique partial name completes before submission. Mounted usage aliases use real HTTP transport fixtures. Full served command-family coverage remains pending. | These fixtures establish only this narrow child, not complete matrix or live producer acceptance |

| TUIG-RUNTIME-R010.4.2 | Planned remaining acceptance | Planned served fixture must render the current scaffold and refuse missing, stale or other-caller state without reconstruction. | Parent remains open until this proof passes |

R002.1.3.2.2.3 HTTP acceptance also exercises legacy omission, both unavailable
reasons, null or incomplete data, unknown refusal reasons, invented cursors and
oversized projections. Every fixture observes tasks/get with the committed-event
opt-in; malformed projections refuse the complete snapshot.

R001.3 refusal and mocked dispatch tests remain regression coverage only. They
are not bound as full-criterion evidence. The signed A2A success, tamper, expiry,
replay and stale-lease fixture in the original matrix remains required.

TUIG-RUNTIME-R002.1.6 covers root unary discovery, scoped fallback after 404/405,
credential preservation, malformed cards and refused discovery. A completed
history reply must render after exactly one message/send. These tests do not
qualify native prompt startup or model execution.

TUIG-RUNTIME-R002.1.7 exercises unsupported codes -32010, -32004 and -32601.
Any raw result prevents fallback, including empty artifacts. HTTP 401/403 and
RPC permission refusals produce one failed stream request and no unary request.
Permitted fallback preserves message identity and the idempotency key.

## Source quality acceptance

| ID | Acceptance evidence |
|---|---|
| `TUIG-RUNTIME-R015` | All child tests must pass through their owning production or tooling entry points. |
| `TUIG-RUNTIME-R015.1` | Planned `tests/test_source_quality.py::test_source_quality_1` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.2` | Planned `tests/test_source_quality.py::test_source_quality_2` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.3` | Planned `tests/test_source_quality.py::test_source_quality_3` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.4` | Planned `tests/test_source_quality.py::test_source_quality_4` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.5` | Planned `tests/test_source_quality.py::test_source_quality_5` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.6` | Planned `tests/test_source_quality.py::test_source_quality_6` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.7` | Planned `tests/test_source_quality.py::test_source_quality_7` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.8` | Planned `tests/test_source_quality.py::test_source_quality_8` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.9` | Planned `tests/test_source_quality.py::test_source_quality_9` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.10` | Planned `tests/test_source_quality.py::test_source_quality_10` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.11` | `tests/test_operator_documentation.py::test_operator_installation_documentation`; see operator documentation receipt above. (planned) |
| `TUIG-RUNTIME-R015.12` | `tests/test_operator_documentation.py::test_readme_operator_entry_points` and negative cases; see operator package qualification receipt. (planned) |
| `TUIG-RUNTIME-R015.13` | `tests/test_readme_navigation.py::test_readme_navigation_reaches_each_top_level_section` and counterexamples; see README navigation and architecture receipt. (planned) |
| `TUIG-RUNTIME-R015.14` | `tests/test_operator_documentation.py::test_locked_install_refuses_a_checkout_without_its_lockfile`; see operator documentation receipt above. (planned) |
| `TUIG-RUNTIME-R015.15` | `tests/test_readme_navigation.py::test_readme_explains_frontend_entry_paths_and_served_boundary` and counterexamples; see README navigation and architecture receipt. (planned) |
| `TUIG-RUNTIME-R015.16` | `tests/test_operator_documentation.py::test_readme_links_existing_detailed_documentation` and negative cases; see operator package qualification receipt. (planned) |
| `TUIG-RUNTIME-R015.17` | `tests/test_operator_documentation.py::test_contributor_guide_tools_commands_and_source_map`; see operator documentation receipt above. (planned) |
| `TUIG-RUNTIME-R015.18` | `tests/test_package_metadata.py::test_declared_mit_license_is_tracked_and_linked` and negative cases; see operator package qualification receipt. (planned) |
| `TUIG-RUNTIME-R015.19` | Planned `tests/test_source_quality.py::test_source_quality_19` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.20` | Planned `tests/test_source_quality.py::test_source_quality_20` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.21` | Planned `tests/test_source_quality.py::test_source_quality_21` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.22` | Planned `tests/test_source_quality.py::test_source_quality_22` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.23` | Planned `tests/test_source_quality.py::test_source_quality_23` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.24` | Planned `tests/test_source_quality.py::test_source_quality_24` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.25` | Planned `tests/test_source_quality.py::test_source_quality_25` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.26` | Planned `tests/test_source_quality.py::test_source_quality_26` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.27` | Planned `tests/test_source_quality.py::test_source_quality_27` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.28` | Planned `tests/test_source_quality.py::test_source_quality_28` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.29` | Planned `tests/test_source_quality.py::test_source_quality_29` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.30` | Planned `tests/test_source_quality.py::test_source_quality_30` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.31` | Partial Python bump and native consistency checks in `tests/test_package_metadata.py`; native version-configuration coverage remains open. (planned) |
| `TUIG-RUNTIME-R015.32` | `tests/test_historical_analysis.py` verifies the original JSON report bytes in immutable Git history and refuses changed bytes or release-mirror registration. Full Git history is required for preservation acceptance. |
| `TUIG-RUNTIME-R015.33` | `tests/test_historical_analysis.py` verifies the original Markdown report bytes in immutable Git history and refuses changed bytes or release-mirror registration. Full Git history is required for preservation acceptance. |
| `TUIG-RUNTIME-R015.34` | Planned `tests/test_source_quality.py::test_source_quality_34` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.35` | Planned `tests/test_source_quality.py::test_source_quality_35` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.36` | Planned `tests/test_source_quality.py::test_source_quality_36` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.37` | `tests/test_fixture_isolation.py` runs the production shared fixture in a child pytest process; developer sentinels stay unchanged and test state resets. (planned) |
| `TUIG-RUNTIME-R015.38` | Planned `tests/test_source_quality.py::test_source_quality_38` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.39` | Planned `tests/test_source_quality.py::test_source_quality_39` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.40` | Planned `tests/test_source_quality.py::test_source_quality_40` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.41` | Planned `tests/test_source_quality.py::test_source_quality_41` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.42` | Planned `tests/test_source_quality.py::test_source_quality_42` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.43` | `tests/test_source_quality.py::test_source_quality_43` parses the credential-free example and creates the production client with its loopback defaults. Counterexamples with missing values, remote URLs, credentials or shell execution must fail validation. (planned) |
| `TUIG-RUNTIME-R015.44` | Production get_mcp_config: authenticated fleet.status success/empty and malformed children; no raw configuration claim. |
| `TUIG-RUNTIME-R015.45` | Production list_mcp_tools: authenticated catalog reads, opaque cursor preservation, bounds, cycles and failure after a partial page. |
| `TUIG-RUNTIME-R015.46` | Production list_history_tasks: task/context identities, caller headers, opaque page reads and identity/bounds refusal. No complete enumeration or resume claim. |
| `TUIG-RUNTIME-R015.47` | Production read failure matrix: empty success differs from denied, unavailable, malformed, disconnected and timed-out reads; active context stays unchanged. |
| `TUIG-RUNTIME-R015.48` | Actual configured all-file hooks, including Ruff and mypy, must pass at the batch candidate; record execution below. |
| `TUIG-RUNTIME-R015.49` | Production signature assertions plus actual configured mypy execution; signature presence alone is not type correctness. |
| `TUIG-RUNTIME-R015.50` | tests/test_client_read_contracts.py exercises all three production read contracts through HTTP fixtures, alongside existing client and mounted tests. |
| `TUIG-RUNTIME-R015.51` | The client maintenance batch receipt below records adapters, tests, completed gates and residual acceptance. |
| `TUIG-RUNTIME-R015.52` | Fresh bounded client and mounted test execution plus configured all-file maintenance gates; record commands and results below. |
| `TUIG-RUNTIME-R015.53` | Planned `tests/test_source_quality.py::test_source_quality_53` must enter the owning path and prove the requirement. |
| `TUIG-RUNTIME-R015.54` | Source-linked assessment below, with the current environment example and production client refusal checked against its claims. Remaining served authority and coding-session requirements stay open. |
| `TUIG-RUNTIME-R015.55` | Run project checks in the quality acceptance v1 matrix. Record the complete tracked-file scope and every finding. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.56` | Measure the full source and test tree against R015.1–R015.7, R015.19–R015.20 and R015.34–R015.35. A changed-file baseline does not prove acceptance. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.57` | Run source, secret and dependency scans. Retain raw reports, database dates and all severities; resolve every actionable finding. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.58` | Measure covered Python package lines and branches separately across the complete suite. Inventory native coverage separately; heuristic scores and test counts do not qualify. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.59` | Build documentation strictly, check links and examples, and run operator-documentation acceptance tests. Missing checks remain open. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.60` | Run boundary and dependency-seam tests against production imports and entry points. Record the full module responsibility map and unresolved violations. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.61` | Reconcile all declarations, implementation references and test bindings. Run spec and concept checks; resolve every orphan and missing binding. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.62` | Run both all-file stages with exact configured pins. Failures, warnings, skipped hooks and unavailable dependencies prevent acceptance. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.63` | Record collection, execution and outcomes for every test. Explain skips and expected failures; missing required acceptance coverage prevents acceptance. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.64` | Run version dry-run, lock consistency and installed-version checks. Preserve historical reports outside authoritative version mirrors. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.65` | Check the complete test inventory, shared fixtures, structural limits and behavior-specific assertions. Exercise incorrect results; assertion counts alone do not qualify. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.66` | Reconcile all Python, native and dynamic inputs with documented defaults and examples. Run environment, theme and log refusal tests. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.67` | Require passing evidence for R015.55–R015.66, all 17 domain entries and the current finding inventory. Missing evidence prevents acceptance. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.68` | Use the complete domain matrix in test-spec.md. Each domain needs completed checks and explicit remaining gaps; a grade is insufficient. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.69` | Reconcile historical priorities with current scan findings by stable identifier. Require resolution evidence for each item; never infer closure from a count. See quality acceptance v1 below; this amendment supplies no result receipt. |
| `TUIG-RUNTIME-R015.70` | `tests/test_installed_operator_entry.py::test_source_quality_entry_wiring` runs the installed command against a loopback unary fixture; installed Arbora qualification remains open. (planned) |
| `TUIG-RUNTIME-R015.71` | `tests/test_installed_operator_entry.py::test_installed_observer_distinguishes_denied_and_empty_reads` and negative cases; see operator package qualification receipt. (planned) |

### Native runtime palette switching (R008.2.3.2.1)

Pass unmodified F6 press events to the production palette handler and render
all four views with its style. Check palette order and wraparound, unknown-name
fallback, nonempty NO_COLOR, and unchanged scroll position. Repeated, released,
modified and unrelated keys must not change the palette. Switching must not
change pending reads, task state or modal confirmation; verify these dispatch
boundaries separately from the palette-handler tests. These focused tests do
not replace the remaining served parity and performance checks.

- `TUIG-RUNTIME-R008.2.3.2.2`: Retain all parent served parity and release performance checks after baseline palette switching.

## Model-choice boundary and served acceptance

| Requirement | Layer and fixture | Expected positive result | Required negative proof |
|---|---|---|---|
| TUIG-RUNTIME-R012.2 | Rollup of R012.2.1 and R012.2.2. | Both legacy client regression coverage and governed served model choice meet their child criteria. | Legacy reads and selection refusal alone cannot close model-choice acceptance. |
| TUIG-RUNTIME-R012.2.1 | `tests/test_tui_widgets.py::TestModelConfiguration::test_model_registry_metadata_crosses_client_boundary` and `test_model_registry_failure_does_not_reuse_or_route`; Real AgentClient with HTTP fixtures. | Registry metadata survives authenticated GET /models unchanged. | After success, missing or denied routes, invalid JSON, non-object responses and timeouts raise errors. No stale data or alternate requests. |
| TUIG-RUNTIME-R012.2.2 | Planned served fixture through the model picker, /model and the real client; actual models.list operation from ARBORA-A2A-R016.6 | Discover profiles, send arboraModelProfile preference and display the producer-selected profile from task metadata | When Arbora does not honour the preference, display its different selected profile without local model routing. Legacy reads and selection refusal are not evidence for this child |

- `TUIG-RUNTIME-R012.3.1`: `tests/test_task_history.py` covers bounded task pages, two contexts, fresh-client reply reads, refusal, missing replies and read-only mounted browsing. (planned)
- `TUIG-RUNTIME-R012.3.2`: Retain the parent served two-context, prior-turn, restart, continuation and foreign-context acceptance.
## Bounded native reply and metadata contracts

- `TUIG-RUNTIME-R002.1.3.2.2.2.1`: Task output parser, HTTP and production renderer tests cover bounds, malformed parts, unavailable output and clearing.
- `TUIG-RUNTIME-R008.2.3.2.2.3`: Production viewport tests check wrapped row movement, refresh restoration and boundary clamping.
- `TUIG-RUNTIME-R012.6.1`: Usage parser, HTTP and renderer tests cover binding, malformed counters, zero versus missing, valid reply preservation and clearing.
- `TUIG-RUNTIME-R002.1.3.2.2.2.2`: Submission HTTP and argument tests check queue delay beyond the read deadline, configured bounds, unknown timeout and no resend.
- `TUIG-RUNTIME-R002.1.3.2.2.2.3`: Argument and authenticated HTTP tests check default omission, explicit opt-in, unavailable evidence and refusal without retry.

These local contracts do not close full served recovery, presentation parity or usage.read session cost acceptance.

- `TUIG-RUNTIME-R002.1.3.2.2.2.4`: Remaining served stream recovery acceptance. Full served receipts remain required; local unary tests cannot close this row.
- `TUIG-RUNTIME-R008.2.3.2.2.4`: Remaining served presentation qualification. Full served parity and release performance receipts remain required.
- `TUIG-RUNTIME-R012.6.2`: Served turn and session token and cost display. A served fixture renders turn and session totals and unavailable values after operation refusal.
## Shared development guard consumer

| Requirement | Layer and fixture | Expected positive result | Required negative proof |
|---|---|---|---|
| TUIG-RUNTIME-R015.29.1 | `tests/test_shared_hook_consumers.py` and actual remote pre-commit installs | Exact pins preserve both stages and invocation flags. A clean linked worktree passes. | Altered configuration fails. Real hooks reject legacy markers, canonical edits and foreign Cargo targets. |

## Unsupported image input boundary

- `TUIG-RUNTIME-R012.5.1`: `tests/test_commands.py::TestImageCommand::test_cmd_image_refuses_without_reading` proves that empty, quoted, missing and malformed paths receive an unsupported notice with no reads or pending-part changes. `tests/test_client.py::test_image_command_refusal_preserves_next_text_submission` uses the real command, application part collector and client to prove the next text turn still submits existing text attachments. `test_non_text_parts_are_refused_before_any_request` rejects typed, legacy untyped, mixed and malformed unsupported parts before network access.

- `TUIG-RUNTIME-R012.5.2`: Retain the served PNG admission and oversized-file criteria. Refusing every image without reading it is not file-size validation or successful image admission.

## Nonblocking unary polling

`TUIG-RUNTIME-R012.1.1`: Protocol fixtures assert configuration.blocking=false, one submission, bound identity, terminal artifacts, failure, cancellation, refusal and timeout. These tests do not prove served streaming or active-crash resume.

`TUIG-RUNTIME-R012.1.3`: Native submission protocol checks the nonblocking flag. UI observation tests cover active and terminal snapshots, identity mismatch, deadline expiry and cancellation confirmation. These local tests are not installed-backend acceptance.

## TUIG-RUNTIME-R002.1.3.3: anonymous native task transport

- Explicit none mode sends no Authorization header for submit, read and cancel.
- Default submission and observation without a bearer still make zero requests.
- None mode rejects a bearer, remote HTTP/HTTPS, URL credentials and invalid modes.
- Redirects and auth refusals do not trigger retries or downgrade.
- Anonymous task clients cannot obtain authenticated host-log authority.
- Observe remains read-only in the actual loopback EG/Arbora/native journey.

## Responsive modal layouts

## Collapsed public-detail regression proof

- R012.1.4: mount the actual Conversation and ToolCallBlock. Focus the header,
  press Enter/Space and click. Stream late and replacement output. Verify
  visible content and preserved explicit choice for every tool_expand setting.
- R008.2.3.2.2.1: drive the actual Python and native public event views with the
  same fixture. Verify default collapse, independent summary/trace labels,
  keyboard and mouse selection, and replay/reconnect choice retention.
  Check bounded reads, refusal clearing and suppression of unrecognized/private fields.
  Run tests/test_native_window_pty.py with TUI_NATIVE_TEST_BINARY for
  real native keyboard, mouse, refresh and quit evidence over local HTTP.
- R008.2.3.2.2.2 and R012.1.2 retain full served and release qualification.

### Whole-app public-fold keyboard qualification

R008.2.3.2.2.2.1 requires a keyboard route from the composer to the conversation
without replacing Tab completion or Shift+Tab focus navigation. F8 switches focus
between conversation and composer. Tab reaches public fold titles; Enter and
Space toggle them. Refresh preserves focus and fold state. This focused check
does not close the remaining presentation or release-performance criteria.

R008.2.3.2.2.2.2 retains complete tokens, selection, keyboard parity, no-color,
reduced motion, served journeys and release performance. The parent stays open.

| TUIG-RUNTIME-R012.4.3.2 | Retained complete acceptance | Planned full command-matrix served fixture covers every command family with zero unserved-route requests. | Remains open until full proof passes |

## TUIG-RUNTIME-R012.3.1: Refresh task history

Mounted command tests press R to refresh the first server page. Fresh task
states replace old rows, prior replies clear, and pagination can reuse the
new page cursor. Denied and malformed refreshes clear old content; R retries.
Empty pages remain distinct from failed reads. Repeated R presses during a
pending read issue no extra request. All calls use tasks/list or tasks/get,
without changing the active context or resuming a conversation.

Branch evidence: five mounted refresh cases fail at base 9da41811 and pass
with the shortcut. The history-refresh, task-history and registered-command
suites pass 113 tests with two workers. All-files pre-commit passes. Canonical
status records local commit evidence; independent review and merge remain
pending. This does not close R012.3 conversation resume or live producer proof.

Close-during-refresh regression: a controlled HTTP transport suppresses
cancellation after Esc, then returns a page or denial. Both paths must leave
the closed screen's page and reply unchanged, without WorkerFailed or widget
lookups. The mounted flag alone is insufficient during Textual teardown.

Review correction evidence: both late-completion cases fail at 42f3875 with
WorkerFailed. They pass with the cancellation guard before page assignment or
widget updates. The same three focused suites now pass 115 tests with two
workers. All-files pre-commit passes. Independent re-review remains pending.
## TUIG-RUNTIME-R012.4.2: Usage refresh ordering

A mounted UsageScreen with the real AgentClient and controlled HTTP transport
must reject late replies from cancelled reads. A newer denial, empty totals,
unknown totals or measured zero must remain visible after an older success or
error completes. Unknown values must not become zero. This client fixture does
not qualify live usage producers or close R012.6.

Local branch validation: all eight race cases fail at base 9da41811 and pass
with the worker guard. The focused usage, registered-command, current-plan and
public-run keyboard suites pass 122 tests with two workers. All-files pre-commit
passes. Generated commit evidence is local until independent review and merge;
R012.6 and full served command acceptance remain open.
## TUIG-RUNTIME-R012.4.3.3: Unsupported command entry points

Command inventory at base `9da41811fe661c3920834cbf1313de51a5aeab09`:

- Client controls: help, clear, exit/quit, theme, queue variants, focus,
  keybindings and export. Focus and exact-command keyboard proofs exist.
- Served reads and invocation: model, history, fleet, mcp/tools, usage aliases,
  op/confirm, capability aliases and run aliases. Full mounted command coverage
  remains open, including inspector entry and refresh against served producers.
- Explicit refusal: image, skills, prompts, kb, cron, pipeline, mcp:reload;
  this slice adds truthful bg, attach and fast paths.
- Retained audit: plan/chat/build, init/review/test/search, compact/diff/recap,
  memory, agents, goal variants, simplify/add-dir, graph/ask/nl/obs/broker/kvcache,
  ingest, sdd, impact/codemap/resources, maintenance/config/logs. Existing handler
  tests do not establish full served acceptance for these families.

Branch validation for R012.4.3.3 passed 179 focused tests and the all-files
pre-commit gate. The canonical status tool records local commit evidence as
VERIFIED. This branch receipt is not default-branch delivery or live backend
acceptance; the task remains pending independent review and merge.

### Native held-key navigation

TUIG-RUNTIME-R008.2.3.2.2.2.2.1 binds the production event filter to viewport
movement tests. Repeated action keys, modified navigation and release events
must be rejected; ordinary presses remain accepted. These local tests do not
prove live backend acceptance or the retained full presentation qualification.

### Native mouse-wheel navigation

TUIG-RUNTIME-R008.2.3.2.2.2.2.2.1 uses the production mouse dispatcher and
Ratatui buffers to verify that only the visible viewport scrolls and folds retain
selection and expansion. Viewport tests cover both bounds, empty content,
refresh and resize retention. Modified and horizontal wheel events are inert;
cancellation confirmation blocks mouse navigation. No live backend acceptance
is claimed by these local tests.

### Merged delivery receipts

These receipts supersede the earlier branch-pending notes for their narrow
slices. Each reconciled head passed full CI, native checks and Python 3.12
compatibility before merge. Broader served and release requirements remain open.

| Slice | PR | Main merge |
|---|---|---|
| Command honesty | #110 | 5f78122fa16a35af5592b8cfd36e90318e4ce987 |
| Usage refresh ordering | #111 | 0118466743c78434120af64aefb1c47ecd47d96f |
| History refresh and close guards | #112 | 623935149142c8640f62f3290e0d5f0951fd4f32 |
| Native held-key navigation | #113 | 6f655fc3a657241eb5e1ce3625fb4b53cc56408c |

Wheel navigation remains pending main-targeted full/native CI and merge in #114.

### Previous task page navigation

TUIG-RUNTIME-R012.3.1.1 extends the read-only Python task browser. Mounted
HTTP-fixture coverage in `tests/test_history_navigation.py` checks fresh (planned)
forward/back/forward reads, opaque cursor reuse, empty pages, refusal and
retry, cursor cycles, refresh reset, and duplicate input during reads. The screen discards late
success and error completions after close, even when the transport suppresses
cancellation. Active conversation identity remains unchanged.

The initial previous-page regression failed on main: P left task three visible
instead of rereading task two. These tests use a mock HTTP transport with the
production client and mounted app. They do not prove live backend acceptance
or complete history and conversation resume.

Independent review returned GO with no blocking findings and 38 passing history
tests. The combined history, command and usage suite passed 186 tests with two
workers. All-file gates passed. Publication remains with the coordinating parent.

### Native inspector search

TUIG-RUNTIME-R010.10 tests Ctrl+F input ownership before global action letters,
case-insensitive matching lines, first-row reveal, reverse-video selection,
forward/backward wraparound and bounded Unicode editing. Recompute results
from the live inspector text so expired/refused values cannot remain in search.
Close and binding changes discard the query. No live backend acceptance claim.

### Client maintenance evidence batch

Base: `76a3655d42fa4d1643187d54a83cc8efd0cbbaf0`. Scope: existing R015.44–52.
This batch adds no child requirements.

| Adapter | Contract and evidence |
|---|---|
| `AgentClient.get_mcp_config` | `fleet.status` returns caller-visible children. Tests distinguish valid empty children from refusal and malformed fields. It does not return raw MCP configuration. |
| `AgentClient.list_mcp_tools` | `fleet.catalog.list` uses opaque cursors, 100 items per page and at most ten pages. Tests reject partial success after denial, timeout, malformed data or cycles. |
| `AgentClient.list_history_tasks` | `tasks/list` supplies bounded task pages with context identifiers. Tests retain repeated context IDs, validate identities and preserve active context. The client infers no complete context grouping or enumeration. |

R015.46 concerns identifiers available through the current authorized contract.
R012.3 and R012.3.2 remain open for complete conversation history and resume.
R012.4.3, R012.6 and installed/live acceptance also remain open. These fixtures
prove consumer behavior, not backend authorization enforcement or live producers.

Validation: Python 3.14.7, frozen lock dependencies and official `arbora==0.1.7`.
The following command passed 209 tests with two workers, including 44 new cases:

```bash
.venv/bin/pytest tests/test_client_read_contracts.py tests/test_client.py tests/test_client_methods.py tests/test_served_fleet_usage.py tests/test_task_history.py tests/test_history_refresh.py tests/test_history_navigation.py -q -n 2
```

The configured all-file gate runs Ruff, mypy, Vulture, Bandit, canonical spec
checks and repository maintenance checks. Its first pass found two prose
issues. Stronger value assertions then exposed a test annotation error.
The batch fixes these findings without suppression. The final all-file gate passed, including Ruff and mypy:

```bash
PYTEST_XDIST_AUTO_NUM_WORKERS=2 pre-commit run --all-files
```

Independent review returned GO on scope and tests and reproduced 209 passing
tests with two workers. R015.46 covers bounded context identifiers only.
At this baseline, R015.48, R015.51 and R015.52 relied on execution and documentation receipts,
not artificial test markers. The trailer gate required bound tests, so these three rows remained open.
This batch added no artificial markers to change their generated state. No native build or live service was needed.

Candidate implementation: `20e00677ac4ccb15d813e4eb9a71a9155d3b8543`.
Six existing rows qualify through tests: R015.44, .45, .46, .47, .49 and .50.
R015.48, .51 and .52 retained execution receipts but remained open at this baseline.
The later client maintenance qualification below owns R015.48 and R015.51. R015.52 remains open.

## Theme keyboard regression (R015.53)

## Native CLI help

`TUIG-RUNTIME-R015.30.2`: `native/tuig/tests/cli_help.rs` runs the
actual native executable without a terminal. Both help aliases return the same
usage, supported flags and environment settings, including with invalid runtime
configuration. Mixed help/operation flags fail. A prompt value of `--help` still
reaches submission credential validation. These checks do not claim served
transport, native release or full terminal cutover qualification.

## Exit-modal keyboard access

Partial evidence for TUIG-RUNTIME-R008.2.3.2.2.2.2.2.2:
`tests/test_exit_confirm_keyboard.py` checks all four arrow keys and cyclic focus. (planned)
It checks Space activation exactly once and the production Ctrl+D cancellation path.
Space, Enter and N preserve the unfinished composer text and restore focus.
The arrow and Space cases fail before the handler repair. This bounded change
does not close full keyboard parity, native presentation, served journeys or
release performance acceptance. The owning requirement remains open.
The application priority Escape/rewind binding still intercepts modal Escape.
That separate application binding conflict is not repaired by this widget change.

## Public detail malformed-binding regression

`TUIG-RUNTIME-R008.2.3.2.2.1` clears the displayed task's protected summary and
trace when a replacement context or run identifier is malformed. It retains
fold choice and focus, leaves other tasks unchanged, and refuses replay until
the exact binding is validated again. This repairs the existing leaf; it adds
no new completed requirement or served acceptance claim.

```bash
python -m pytest tests/test_public_run_details.py tests/test_public_run_keyboard_app.py tests/test_tool_call_block_mounted.py -q -o addopts='' --timeout=30 --timeout-method=thread
```

`pre-commit run --all-files` passes all configured commit-stage checks.
An isolated pre-commit cache avoids a missing manifest in the shared cache.
The restricted execution environment stalled mounted tests; the completed
results above use the same GR1080 host outside that restriction. No native,
live Arbora, release-performance or cross-terminal qualification is claimed.

The full suite also ran with the existing installed `arbora==0.1.7` client
environment on GR1080: 1444 passed, one skipped, and all six snapshots passed.
The command was `python -m pytest tests -q -n 2 --dist loadfile -p no:randomly -m 'not slow' --timeout=60 --tb=short`.
This installed-client result does not make the default pre-push environment green.

Publication rebase: `d370244d768458262cfc46692152eadd913709a2` adds native CLI help.
Both appended evidence sections are retained. Python production code is unchanged
by that upstream change. The full-suite receipt above predates this rebase.

## Empty tool output after display filtering

`TUIG-RUNTIME-R012.1.4` determines initial fold availability from filtered content
and details. Control-only output renders empty and must remain inert. Pressing
Enter cannot record a user fold choice until visible content exists. Later
visible output still follows the configured expansion policy and retains focus.

```bash
python -m pytest tests/test_tool_call_block_mounted.py tests/test_public_run_details.py tests/test_public_run_keyboard_app.py -q -n 2 --timeout=30 --timeout-method=thread
```

This repairs an existing leaf. It adds no completed requirement and makes no
served streaming, native presentation or release-performance claim.

Full-suite receipt before the publication rebase: Python 3.14.7 with installed
`arbora==0.1.7` passes 1446 tests, skips one, and passes all six snapshots.
The command is `python -m pytest tests -q -n 2 --dist loadfile -p no:randomly -m 'not slow' --timeout=60 --tb=short`.

The normal pre-push gate runs with two workers. All hooks except pytest pass.
Its locked all-extras environment lacks Arbora: 1274 pass, one skips, seven fail,
and four modules fail collection. The seven failures are in `test_client.py`.
Collection fails in `test_client_read_contracts.py`, `test_current_plan_view.py`,
`test_registered_command_contract.py` and `test_served_fleet_usage.py`.
The same five files on unchanged `d370244` reproduce seven failures and four
errors, with 74 passes. The repair changes no dependency or hook configuration.

The publication rebase includes merged PR #120 from `5643d81`.
Both evidence sections and task updates are retained. Full-suite counts above
predate this rebase; focused presentation tests and commit gates run again.

## Operation argument parsing

`TUIG-RUNTIME-R001.1`: `tests/test_op_command_parsing.py` enters the production (planned)
dispatcher. Spaces, tabs and line breaks separate the operation and JSON without
changing string values. Malformed objects, nested NaN or Infinity constants and
non-object JSON cause one warning and zero client calls. A later valid command
still works. Missing IDs refuse; omitted parameters remain an empty object.
These tests use a client double and do not qualify generated registry validation,
versioned transport or served effects.
## Consistent command completion

`TUIG-RUNTIME-R012.4.3.1`: `tests/test_command_completion_contract.py` (planned again for the window) mounts the
production composer and drives Enter and Tab. Exact command names retain their
identity instead of expanding to longer siblings. Case-insensitive prefixes and
aliases select one canonical command consistently across completion and the
suggestion list. Ambiguous prefixes and argument text are not replaced on Enter.
These keyboard fixtures do not claim the full served command matrix.

### Mounted command inventory and fleet dispatch

R012.4.2 now routes `/fleet` and `/fleet status` through the generated
`fleet.status` read. Empty children remain a successful response; malformed
children and refused reads display one named unavailable notice. The command does
not invent an approval count. Grant and invalid subcommands refuse before
transport. `/help` uses the registered TUI handlers and identifies the existing
unavailable operation families, without importing optional cross-surface help.

| Command group | Mounted evidence and limit |
| --- | --- |
| help | All registered names, local descriptions and unavailable operation names |
| fleet | Status success, empty, malformed and refused; invalid arguments and grant do not dispatch |
| mcp, tools, usage/stats/cost/context | Generated read routes and view entry with empty catalog or tenant totals |
| history, capability/capabilities, keybindings, run/runs, op | Task-list, catalog, run-list and operation entry; no live mutation or approval claim |
| plan/chat/build, init/review/test/search, compact/diff/recap, simplify/add-dir, goal | A real client message/send turn and displayed answer; goal is local prompt metadata, not proof of an autonomous backend loop |
| clear, exit/quit, theme, queue variants, export, focus, fast, agents, logs, goal variants | No command network traffic. Export checks empty-state refusal. |
| skills, prompts, kb, cron, pipeline, image, bg, attach, mcp:reload, confirm | Explicit refusal or missing-plan notice before command transport |

The 404 fixture records the following legacy routes. These tests record
migration dependencies, not accepted served behavior. Each family still needs
an admitted producer contract and command migration or an explicit refusal.

| Commands | Current API dependency |
| --- | --- |
| graph, memory | `/api/enhanced/graph/stats`, `/api/enhanced/graph/nodes`; memory mutations also use `/api/enhanced/graph/memory/{id}` |
| ask, nl, obs, broker, kvcache | `/api/graph/ask-data`, `/api/graph/nl-query`, `/api/graph/promql`, `/api/graph/traces`, `/api/graph/broker`, `/api/graph/kvcache` |
| ingest | `/api/enhanced/extract/submit`, `/api/enhanced/extract/stream/{job_id}`, `/api/enhanced/extract/jsonl/{job_id}` |
| sdd | `/api/enhanced/sdd/constitution`, `/api/enhanced/sdd/specs`, `/api/enhanced/sdd/plans`, `/api/enhanced/sdd/tasks` |
| impact, codemap | `/api/enhanced/graph/impact/{symbol}`, `/api/codemap` |
| resources, maintenance, config | Command dispatch now refuses these legacy families before any request; admitted management adapters remain unavailable |
| model | `/models`; failed reads now remain unavailable, distinct from a successful empty registry. Served models.list admission remains open |

App startup separately requests `/api/enhanced/helpers/list_skills`. Command
request assertions start after startup settles and do not certify zero legacy
requests for the whole application. Transport, startup and backend changes are
outside this command batch. Full subcommand coverage, live producer acceptance,
autonomous goals, served model selection and complete R012.4.3.2 remain open.

Supported-read failure qualification extends the same command matrix. Mounted
fleet, MCP, tools, history, usage, capability and run commands receive HTTP 403
or a read timeout. Each displays unavailable, sends no fallback request and
permits a later `/help`. Usage now owns Escape locally, so one press restores the composer after
success, denial or timeout. After the modal keyboard repair merges, capability and run cases also press
Escape. Success and failed-read paths restore composer focus and accept `/help`.
This integrates the existing modal fix without changing its source. These cases add validation, not new implementation or completion.

### Local settings entry and legacy management boundaries

R012.4.3.1 gains `/settings`, which opens the existing SettingsScreen. Mounted
command tests search, toggle a checkbox, close with Escape and reopen persisted
settings. This proves local saved settings access, not application-wide live
application of every setting. No backend request comes from this command.

R012.2.1 distinguishes failed `/models` reads from a successful empty registry.
Missing or denied routes, timeout, invalid JSON and invalid registry shapes
raise errors in the direct client projection. The command displays one named
unavailable result for list and detail reads. Metadata remains unchanged on
success. R012.2.2 models.list, profile admission and selected-profile display
remain open; the installed registry does not expose models.list.

R012.4.1 now refuses config, resources and maintenance command families before
legacy REST dispatch. Notices name their existing route family, without
inventing operation identifiers. Listing and mutation journeys both make zero
command requests. Direct legacy client wrappers are not migrated or qualified.
Graph, memory, ingest and SDD migrations and full R012.4.3.2 acceptance remain
open. The existing app startup skills request is outside this command slice.

Model-shape review adds mounted regressions for consumed cost and tags fields.
Cost must be a mapping with finite numeric input/output values when supplied.
Tags must be a list of strings when supplied. Invalid fields produce the named
unavailable result for all three registry-read forms. Unrelated metadata is preserved.

### Focus command after sidebar keyboard navigation

R012.4.3.1 preserves composer focus after `/focus` hides or opens the sidebar.
The command reuses the existing screen action, then restores composer focus.
Ctrl+B still moves focus into sidebar tabs when opening them. Mounted real-client
regressions exercise both command spellings and the shortcut, with no command
requests or model turn. The existing dispatcher regressions remain unchanged.

### Exact-main qualification at 992a762d

GR1080 tested commit `992a762d2a8002a712cb1601d93003ba6697ee70` in a clean,
isolated worktree. Its source tree is `27293e499dc77313c2d99b4dad3b2e119590f486`.
Python 3.14.7 used the prior pinned client/test dependencies in a new environment.
Arbora 0.1.7 used CI's explicit `--no-deps` installation policy. This does not
qualify its server dependency graph: full transitive resolution conflicts with
pinned platformdirs 4.12.2, while meristem requires at least 4.13.3.
No source dependency or lock changed.

| Check | Result |
| --- | --- |
| `PYTHONPATH=. python -m pytest tests -q -n 4 --tb=short` | 1,651 passed, two optional modules skipped, one warning; six snapshots passed. Both prior `/focus` failures pass. |
| `cargo +1.96.0 test --locked --manifest-path native/tuig/Cargo.toml` with an isolated target directory | 166 passed, none failed or ignored. |
| `PYTHONPATH=. python -m pytest tests/test_presentation_pty.py tests/test_native_public_details_pty.py -q -ra --tb=short` | Five passed after installing pyte 0.8.2 and wcwidth 0.9.3 and setting `TUI_NATIVE_TEST_BINARY` to the exact-main executable. These cover both initially skipped modules. |
| `PYTHONPATH=. python -m pytest tests/test_app_workers.py -q -W error::pytest.PytestUnraisableExceptionWarning --tb=short` | 15 passed; the full-run warning did not reproduce. |

The unresolved warning is `PytestUnraisableExceptionWarning` while finalizing
`Conversation.add_info`, with `KeyError: '__import__'`. Pytest attributed it to
`test_on_agent_event_received_tool_call_delegated`. The isolated module result
does not establish its cause or repair; this is not warning-free qualification.

SHA-256 provenance:

| Artifact | Hash |
| --- | --- |
| `uv.lock` | `2adcac4001c4b99b7bc5ca0a3197707db179f0028062e07cdb6ace760d7aa460` |
| Native `Cargo.lock` | `2d41a2016f3574164ef163d8500d6bb71fa9372851d7a8e3081c87dfb2d7e18a` |
| Installed Arbora `METADATA` | `9157b068e779bcd1850a8dd1f91f1a7d3ba1be4e3153971b9ab8c0522bf05971` |
| Installed Arbora `RECORD` | `3ea902bc5fccc65c1e5c6c33ca3f9249d9e18980d3fc61d3753a4a4c33f551a8` |
| Native executable | `41bac7554684012147cc4b2392006e6b541b64de8541e1b8b9de03a465206840` |
| Evidence bundle | `87b72757ceaa93cd2f22d403d25e39e861c4e84696d9afff79930624b03a0062` |

Library retains `tui-992a762d-qualification.zip`, ID
`libfile_d7cef34e3c608191b8a0859f9a139326`, version 0. It contains raw results,
the final dependency freeze, source-file hashes and the warning investigation.
This receipt supports existing bounded R012.4.3.1 and R012.2.1 evidence without
changing acceptance status or test markers. It does not prove live producers,
production identity, full served parity or release performance.

## Initial history loading regression

Cloud qualification used Python 3.12.14, Textual 8.2.8 and Arbora 0.1.7.
The 41 scoped history tests and 26 command/documentation cases passed.
`python -m pytest tests -q -n 2 --tb=short` passed 1,723 tests with four skips
and six snapshots. The same command on baseline 64d59bd6 passed 1,720 tests
with the same skips and snapshots. Both runs emitted one subprocess-finalizer
warning after its event loop closed; this repair does not resolve that warning.
The test environment used a writable UV_CACHE_DIR for the locked-install check.
All-files pre-commit and ty on both changed runtime modules passed.
Native builds, installed-service acceptance and pre-push release gates were not run.
No new acceptance row was closed.

## Installed client candidate smoke receipt

The client candidate at ce5eb8495f47bec755841c16718e124277971318 passed
Arbora's published `test_actual_tui_completes_tokenless_chat` from
7f39b8a2bb8826e5792a6981e73d4e1f2bf81525: one test passed in 22.26 seconds.
Its normally built wheel has SHA256
`632310e571a551895e392f8a8dd181a0ac63b638ae36dacebcb06c932aaf6cfa`.
An isolated disposable environment loaded installed packages, not source overlays.
The changed client modules matched that candidate's source bytes.

The test started real local Arbora and EG services with a simulated HTTP model.
It ran the installed Python headless command.
The unique rendered nonce matched the model receipt and persisted task artifact.
The test then stopped the services.
The unchanged preserved environment was not used as the candidate installation.

The older matched backend artifacts were Arbora 0.1.7, EG 2.27.5, AU 3.1.0
and connector SDK 0.2.2, using Python 3.12.14. The cached EG union server had
SHA256 `a25412230e263bc952a140c4d81ee5c276b018ee7b376646e86928d7a735c0c0`.
This is client-candidate smoke evidence against older backend artifacts.
It does not prove the history UI against a live backend, native or fullscreen operation.
Current-backend compatibility, released dependency installation and complete spec acceptance remain open.
No requirement state changed.

## Quality acceptance v1

This contract covers R015.55–R015.69. Its effective date is 2026-10-24.
This section defines required evidence, not a passing receipt.
Every command runs from the repository root against one recorded candidate commit.
The evaluator must use a clean checkout and save output outside the source tree.

### Receipt contract

Each domain receipt must include:

- Contract version, candidate commit, UTC time, operating system and architecture.
- Exact command, working-directory role, exit code and full output artifact with its digest.
- Interpreter and tool versions, dependency lock digest, hook configuration digest and resolved shared workflow commits.
- Tracked input scope, exclusions, thresholds, collected test IDs and selected test IDs.
- Counts for passed, failed, skipped and expected-failure tests, with reasons and owning requirements.
- Each finding's stable ID, domain, severity, location, owning requirement, current disposition and supporting evidence.
- Missing implementations, unavailable tools, stale vulnerability databases and incomplete evidence as explicit gaps.

The evaluator must record hook revisions from `.pre-commit-config.yaml` and tool versions from the active environments.
Shared workflows currently track `main`; record their resolved commit for the exact workflow run.
Record `python --version`, `uv --version`, `pre-commit --version`, `rustc +1.96.0 --version` and `cargo +1.96.0 --version`.
Record additional scanner versions and vulnerability database timestamps before using their results.
A tool that prints warnings needs investigation even when its exit code is zero.
No staged-only check, exclusion added for acceptance, warning suppression or no-regression comparison substitutes for this contract.
Existing configured exclusions must remain visible and receive complementary evidence where the domain includes those paths.

### Executable checks

Commands identify existing entry points unless marked planned. Their presence does not prove successful execution.
Use the pinned hook runner, `uvx --from pre-commit==4.6.2 pre-commit`, for each `pre-commit` command below.
Use the configured shared hook revision for `pipelines-hook`; record the resolved revision and installed distribution version.

| Check | Required invocation and interpretation |
|---|---|
| Commit hooks | `pre-commit run --all-files --hook-stage pre-commit`. Preserve complete output, including warnings. |
| Push hooks | `pre-commit run --all-files --hook-stage pre-push`. Dependency readiness, lock and test hooks are required. |
| Spec contract | `pre-commit run spec --all-files`; `pre-commit run spec-trailers --all-files --hook-stage manual`. Record the base revision. |
| Project structure | `pipelines-hook root-hygiene`; `pipelines-hook public-surface`; `pipelines-hook gitignore-convergence`. Inspect all tracked paths. |
| Structural census | `pipelines-hook complexity-census`; `pipelines-hook kiss-census`. Retain complete reports and their resolved threshold definitions. |
| Python execution | `uv run --frozen --extra test pytest tests -q -W error`. Run every required slow or served acceptance test too. |
| Native coverage | Measure line and branch coverage of `native/tuig/src` with a coverage tool; record the tool, command and raw report. |
| Source security | Run configured `bandit`, `detect-private-key` and `security-sanitizer` hooks with `--all-files`. Retain findings before any remediation. |
| Dependency consistency | `uv lock --check`; `pre-commit run dependency-readiness --all-files --hook-stage manual`. These are not vulnerability scans. |
| Version mirrors | `autoversioner check`, run by the shared `version-agreement` gate. Installed metadata and lock-mirror comparisons still need a pinned executable gate. |
| Documentation | Planned: `mkdocs build --strict --site-dir /tmp/tui-quality-docs` after pinned documentation dependencies and the inherited theme are installed. Example and link checks remain required. |
| Native format | `cargo +1.96.0 fmt --manifest-path native/tuig/Cargo.toml --check`. |
| Native tests | `cargo +1.96.0 test --locked --manifest-path native/tuig/Cargo.toml`. |
| Native lint | `cargo +1.96.0 clippy --locked --manifest-path native/tuig/Cargo.toml --all-targets -- -D warnings`. |

The coverage evaluator must compute line and branch percentages separately from measured coverage data.
Each percentage must reach 80 across all tracked Python package files, including files not imported during tests.
These are new measurable targets, not a conversion of the historical score.
Do not use the combined coverage percentage, source-token heuristics, test counts or the historical score.
Record uncovered lines and branches, coverage exclusions and omitted files. Missing source files invalidate the measurement.
Native code requires a separate measured coverage report and per-requirement acceptance evidence; Python coverage does not cover native code.
The native coverage tool, pinned version and executable command remain to be implemented and recorded.
The separate line/branch threshold evaluator and tracked-file completeness check also remain to be implemented.

The dependency security gate must scan all locked Python and native dependencies against a current advisory database.
It must include runtime and test extras, transitive dependencies, registry packages and pinned source dependencies.
A lock consistency check, dependency installation or empty historical report is insufficient.
The dependency scanner selection, pinned version, exact command and raw report remain required implementation work.
Resolve all actionable findings at every severity, including R015.8's medium-severity findings.
Any disputed finding requires reproduction evidence and an explicit reviewed disposition; omission or suppression does not resolve it.

Structural census wrappers refuse unavailable scanners in CI; local skips do not establish acceptance.
Acceptance requires zero unresolved violations of the owning requirements, not merely exit code zero.
Implement missing full-tree module-size, method-count, nesting and test-structure checks before claiming the corresponding rows.
Retain shared thresholds at the recorded revision; do not introduce more permissive local limits.

### Per-domain evidence matrix

The evaluator must retain all seventeen domains, including domains without a separate legacy score row.
Each entry requires a distinct receipt with the commands above, acceptance obligations and remaining gaps.

| Domain | Required evidence and open implementation scope |
|---|---|
| Project Analysis | Project structure checks, valid package metadata, installed entry-point tests and R015.11–R015.18 documentation evidence. |
| Dependency Audit | Lock consistency, dependency readiness and complete actual vulnerability scans; scanner implementation remains required. |
| Codebase Optimization | Full structural census and R015.1–R015.7, R015.19–R015.20 measurements; implement missing structural checks. |
| Security Analysis | Source and secret scans, dependency scan, R015.8 and functional security acceptance. No severity is silently waived. |
| Test Coverage | Separate measured line and branch thresholds, native report and uncovered requirement inventory; coverage tooling gaps remain open. |
| Documentation & Governance | Strict documentation build, links, examples, license and R015.10–R015.18 evidence; implement missing link/example checks. |
| Architecture & Design Patterns | R015.21–R015.23 import boundaries, dependency seams and responsibility map; implement missing full-tree checks. |
| Concept Traceability | Spec and concept hooks plus complete R015.24–R015.27 declaration-to-source-to-test reconciliation; missing reconciliation remains open. |
| Linting & Formatting | Complete configured lint, format and type checks with no errors or warnings; native checks and excluded-path evidence included. |
| Pre-Commit Compliance | Both all-file stages, exact configured hook pins and complete logs; CI skips do not qualify omitted hooks. |
| Test Execution | Full Python and native suites, collection/outcome inventory and required served acceptance; selection or refusal-only coverage is insufficient. |
| Directory Organization | Root hygiene, tracked-file layout and module responsibility checks; inventory source and test structure, not generated artifacts. |
| UI/UX Quality | Existing R008, R012 and R014 interaction, presentation and native acceptance tests; no screenshot or heuristic replaces behavior. |
| Version Sync Analysis | Version dry-run, lock mirrors, installed metadata and R015.31–R015.33; historical reports remain outside authoritative mirrors. |
| Changelog Audit | Verify the changelog's current version, dated release sections and change entries against repository history; implement missing automated checks. |
| Pytest Quality | R015.9 and R015.34–R015.40 structural, fixture and assertion evidence; test incorrect observable results, not assertion presence. |
| Environment Variables | R015.41–R015.43 source inventory, dynamic aliases, examples, defaults and real entry-point tests; native residuals remain required. |

### Finding inventory and aggregate acceptance

The evaluator must build the current inventory from complete scans of the candidate revision.
Use stable IDs that survive line movement; retain original report locations and links to current owning requirements.
Map every historical priority and finding to a current item, duplicate, resolved item or evidenced non-applicable item.
Keep historical provenance separate from new findings. Never invent entries to match an old total.
For each resolved item, record the fix revision and a successful reproduction or regression check.
For each duplicate or non-applicable item, record the source evidence and reviewed reason.
A missing historical item or unexplained count discrepancy is an inventory gap, not an implicit resolution.

#### Quality acceptance v1 finding inventory

The inventory below reconciles the frozen historical analysis
(`17e010c140395735bef41dba5a896ea0000ac99e`,
`plans/spec-source-history/analysis/code_enhancement_report.md`, "Prioritized
Action Items" rows 1-30) with the current repository. Stable IDs `QA-V1-nn`
map one historical row each; historical provenance stays separate from new
scan findings. The retired Python/Textual tree was removed with the
2026-10-25 native hard cut, so its rows are disposed as retired-source
non-applicable items with complementary native evidence, or as resolved by a
named current gate. No item is inferred closed from a count.

| Stable ID | Domain | Historical finding (frozen report row) | Disposition | Resolution evidence |
|---|---|---|---|---|
| QA-V1-01 | Codebase Optimization | 33 functions exceed 50 lines (row 1) | Not applicable: retired Python source | Native function sizes measured by `tests/test_native_source_quality.py::test_native_function_size` (R015.1) |
| QA-V1-02 | Codebase Optimization | Monolithic `commands.py` 1937 lines (row 2) | Not applicable: Python frontend removed | `tests/test_native_only_runtime.py` keeps the tree native-only |
| QA-V1-03 | Codebase Optimization | Monolithic `client.py` 988 lines (row 3) | Not applicable: retired Python source | `tests/test_native_source_quality.py::test_native_client_complexity` measures the native client (R015.3) |
| QA-V1-04 | Codebase Optimization | Monolithic `app.py` 1115 lines (row 4) | Not applicable: retired Python source | `tests/test_native_source_quality.py::test_native_event_handler_complexity` measures the native event loop (R015.4) |
| QA-V1-05 | Codebase Optimization | `text_universal_skills.py` 608 lines (row 5) | Not applicable: retired Python source | `tests/test_native_source_quality.py::test_native_module_size` measures every native module (R015.19) |
| QA-V1-06 | Codebase Optimization | `input_text_area.py` 692 lines (row 6) | Not applicable: retired Python source | `tests/test_native_source_quality.py::test_native_composer_complexity` measures the native composer (R015.6) |
| QA-V1-07 | Codebase Optimization | 19 functions with nesting depth above 4 (row 7) | Not applicable: retired Python source | `tests/test_native_source_quality.py::test_native_nesting_depth` (R015.7) |
| QA-V1-08 | Security Analysis | 225 MEDIUM findings in the retired Python graph (row 8) | Resolved: retired tree removed; current scans configured | Blocking `cargo-advisories` job (cargo-deny over `native/tuig/Cargo.lock`) plus the bandit and secrets hooks in `.pre-commit-config.yaml` (R015.8, R015.57) |
| QA-V1-09 | Architecture & Design Patterns | 70 god modules above 500 lines (row 9) | Not applicable: retired Python source | `tests/test_native_source_quality.py::test_native_module_size` (R015.19) |
| QA-V1-10 | Architecture & Design Patterns | 21 classes above 15 methods (row 10) | Not applicable: retired Python source | `tests/test_native_source_quality.py::test_method_count` (R015.20) |
| QA-V1-11 | Architecture & Design Patterns | No discernible layer architecture (row 11) | Resolved: presentation, client and view seams enforced | `tests/test_native_architecture_traceability.py::test_presentation_adapter_boundary` (R015.21) |
| QA-V1-12 | Architecture & Design Patterns | Low dependency-injection ratio (row 12) | Resolved: explicit constructor injection | `tests/test_native_test_quality.py::test_dependency_injection` (R015.22); `ArboraClient::new` takes endpoint and credential |
| QA-V1-13 | Architecture & Design Patterns | 26 top-level Python files (row 13) | Not applicable: retired Python source | `tests/test_native_architecture_traceability.py::test_module_responsibility` (R015.23) |
| QA-V1-14 | Concept Traceability | 0% concepts fully traced (row 14) | Resolved: every concept names a native owner | `tests/test_native_architecture_traceability.py::test_concept_owner_trace` (R015.24) |
| QA-V1-15 | Concept Traceability | 6 orphaned concepts (row 15) | Resolved: orphan scan configured | `tests/test_native_architecture_traceability.py::test_orphan_concept_refs` (R015.25) |
| QA-V1-16 | Concept Traceability | 375 tests missing markers (row 16) | Resolved: every native test binds its row | `tests/test_native_architecture_traceability.py::test_tests_bind_spec_ids` (R015.26) |
| QA-V1-17 | Concept Traceability | 142 functions missing markers (row 17) | Resolved: significant functions name contracts | `tests/test_native_test_quality.py::test_functions_identify_contracts` (R015.27) |
| QA-V1-18 | Test Execution | No tests executed (row 18) | Resolved: full suites run in CI | `native-checks` job in `.github/workflows/ci.yml` with `scripts/verify_suite_outcomes.py` no-unexplained-skip verification (R015.52, R015.63) |
| QA-V1-19 | Project Analysis | Ecosystem marker of the retired tree (row 19) | Not applicable: retired Python source | `tests/test_native_only_runtime.py` records the native-only tree |
| QA-V1-20 | Documentation & Governance | README missing overview and installation (row 20) | Resolved: README checked | `tests/test_native_source_quality.py::test_readme_purpose_and_installation` (R015.11) |
| QA-V1-21 | Documentation & Governance | README short (row 21) | Resolved: README content measured against the CLI contract | `tests/test_native_source_quality.py::test_readme_covers_each_entry_point` (R015.12) |
| QA-V1-22 | Documentation & Governance | README missing a contents list (row 22) | Resolved: navigation checked | `tests/test_native_source_quality.py::test_readme_navigation_reaches_each_section` (R015.13) |
| QA-V1-23 | Documentation & Governance | README missing installation instructions (row 23) | Resolved: locked install instructions checked | `tests/test_native_source_quality.py::test_locked_install_instructions` (R015.14) |
| QA-V1-24 | Documentation & Governance | README missing an architecture overview (row 24) | Resolved: architecture section checked | `tests/test_native_source_quality.py::test_readme_explains_architecture` (R015.15) |
| QA-V1-25 | Documentation & Governance | README missing docs references (row 25) | Resolved: documentation links resolve | `tests/test_native_source_quality.py::test_readme_links_existing_documentation` (R015.16) |
| QA-V1-26 | Documentation & Governance | AGENTS.md missing sections (row 26) | Resolved: headings asserted | `tests/test_docs_layout.py::test_agents_md_headings` (R009) |
| QA-V1-27 | Documentation & Governance | No LICENSE file (row 27) | Resolved: tracked MIT license | `tests/test_native_source_quality.py::test_declared_mit_license_is_tracked` (R015.18) |
| QA-V1-28 | Version Sync Analysis | Version mirrors not tracked (row 28) | Resolved: every mirror tracked | `autoversioner` tracks pyproject.toml, uv.lock, native/tuig/Cargo.toml and native/tuig/Cargo.lock (R015.31) |
| QA-V1-29 | Version Sync Analysis | Historical results.json report in the retired specify reports tree, untracked (row 29) | Resolved: byte-identical archive preserved in Git history | `tests/test_historical_analysis.py::test_historical_report_preserves_original_bytes` (R015.32) |
| QA-V1-30 | Version Sync Analysis | Historical code_enhancement_report.md report in the retired specify reports tree, untracked (row 30) | Resolved: byte-identical archive preserved in Git history | `tests/test_historical_analysis.py::test_historical_report_preserves_original_bytes` (R015.33) |

R015.67 requires all domain criteria and the complete inventory, without averaging or compensating for failed domains.
R015.68 requires seventeen independent receipts with no omitted domain or evidence gap.
R015.69 requires no unresolved actionable finding and a complete historical-to-current reconciliation.
These clauses do not assert a new finding count, GPA or letter grade.

## Operator package qualification receipt (2026-10-24)

This batch starts from main `64d59bd6cb4ebf3611204a59b183e29523b5aa89`.
The final wheel includes main `69bed18c5896389b1fc6a03cf4203758202a0e27` plus this package change.
R015.12 checks every Python parser flag plus interactive, headless, observer,
Docker and native start instructions. Five mutations remove entry coverage.
R015.16 checks local documentation links and rejects missing or broken targets.
These are documentation contracts, not runtime or native acceptance evidence.
R015.18 checks the tracked MIT declaration and existing license text. Packaging
now includes that unchanged file; the installed-resource check compares its bytes.
Partial R015.31 evidence checks three Python version mirrors: pyproject.toml, docs/concepts.md
and the distribution entry in uv.lock. Drift and missing registrations fail.
Native manifest and lock versions agree and reject drift. The Python bumper
does not cover those files; no native version-maintenance policy was found.
R015.31 remains open for full version configuration. Historical analysis
is not a version mirror. R015.32 and R015.33 remain open.

The `autoversioner check` run passed.
It found each registered current version and proposed the next version without
writing files, commits or tags. No release or version change occurred.

On the cloud computer, Python 3.12.14 built the wheel from tracked source plus
this batch with `uv build --offline --wheel --python` and an explicit interpreter.
Wheel SHA-256: `c4af35741b9920b4fa091781876dc4dce5ddaffc35d1de2ae03adb77fe7c082f`.
A separate environment reused cached dependency files and installed that wheel.
With TUI_TEST_INSTALLED_ENV set, the operator documentation, package metadata,
installed operator entry and environment inventory suite passed 79 tests.

R015.71 starts the real installed console script outside the checkout against
a loopback HTTP fixture. Missing and wrong fixture credentials produce HTTP 403,
exit status 1 and a refused-read message. The authorized fixture credential
produces a completed task with no artifacts, exit status 0 and unavailable
output. Each case sends exactly one tasks/get and no submission or approval.
Neither fixture credential appears in output. This proves empty task output,
not an empty catalog or conversation list. The entry fixture also verifies the
installed metadata, import location and packaged license. Without the explicit
installed environment, these tests skip and give no installed-entry proof.
Live Arbora, native parity and release performance qualification remain open.

The final source batch reconciles the quality rubric from main `69bed18c`.
Normal pre-push checks passed except pytest in the declared-dependency environment.
That run had seven failures and six collection errors from missing optional Arbora.
Their IDs exactly match the recorded unchanged-main baseline; no new IDs appeared.
All other hooks passed. This is not a fully green declared-dependency gate.
The installed-client environment retained Arbora without a dependency sync.
Its ordinary test suite passed 1,747 tests and six snapshots, with three native skips.
It emitted the existing subprocess-finalizer warning after the event loop closed.
The run used two workers, the explicit installed wheel and writable tool caches.
Only ALL_PROXY and all_proxy were unset; HTTP and HTTPS proxy settings remained.
Native skips and the warning remain qualification gaps, not passing evidence.

The native instructions now state the default bearer mode and explicit anonymous loopback configuration.
After this wording change, 36 operator checks passed and the wheel was rebuilt.
The runtime source and license bytes did not change.

## MCP loading and retry evidence (2026-10-24)

## Literal completion-marker regression

`TUIG-RUNTIME-R012.1.1`: `tests/test_turn_completion.py` feeds A2A-normalized (planned)
artifacts and typed terminal states into the mounted app and headless runner.
Exact, embedded and split `[DONE]` text must remain content. Mounted checks
preserve processing and queued work until terminal delivery, then dispatch once.
Pending approval still precedes the queue. Headless checks retain later text
and failures, and stop at typed completion or cancellation. These fixtures do
not qualify served streaming, native parity or full mounted cancellation.

## Operator current-main reconciliation

The operator reconciliation preserved main `2ebf9ae587ad171dd859b4425d65f9f999c03eb6`.
Only appended plan and test-spec sections conflicted; both sides were retained.
Runtime files matched that main exactly. Operator tests and the four qualified criteria were unchanged.
The combined operator, environment, CLI, MCP responsiveness, completion and headless checks passed 169 tests.
This includes the actual installed entry tests against a newly built wheel.
Its SHA-256 is `11effa2a8e9b582d192fac25bba72a385121207e177cee4e2d2d03f25baee2f9`.
All packaged Python, TCSS and license bytes matched that union checkout.
The earlier full-suite receipt remains evidence for its recorded baseline, not a new full-union run.

### Python status usage regression

Keyboard tests toggle the sidebar and server log at 120, 80 and 60 columns.
The existing eight-row server log still overflows a 40-column, 12-row terminal.
This slice does not qualify that combination or full presentation acceptance.

## Historical analysis preservation receipt (R015.32 and R015.33)

Base: `2ebf9ae587ad171dd859b4425d65f9f999c03eb6`. The analysis remains in
Git history at `17e010c140395735bef41dba5a896ea0000ac99e`, before its
intentional removal from the source tree. This work restores no archived report.
The original `.specify/reports/` files at
`6177f2913c08859ba5e2af27b019d1c3fcf56f95` have the same byte digests.

| Preserved report | SHA-256 |
|---|---|
| [JSON analysis](https://github.com/Knuckles-Team/tuig/blob/17e010c140395735bef41dba5a896ea0000ac99e/plans/spec-source-history/analysis/results.json) | `28ecaab72f6eedf75d3df249e5f05052dfb05472a32d36dc987e49dcd506521f` |
| [Markdown analysis](https://github.com/Knuckles-Team/tuig/blob/17e010c140395735bef41dba5a896ea0000ac99e/plans/spec-source-history/analysis/code_enhancement_report.md) | `2ba4a62a4333f2dc616e7b1315e5a28e982ba224db4929489a3acac1a22074f6` |

Run from a full Git checkout:

```bash
python -m pytest tests/test_historical_analysis.py -q -p no:randomly
```

Python 3.12.14 and pytest 9.1.1: 12 passed, no skips. The tests read the
actual Git blobs, reject altered bytes, inspect the `[tool.autoversioner]` places, and
reject registrations under either historical report directory. A temporary
full repository with missing evidence fails. A shallow clone or source
export explicitly skips unavailable history; that result is not preservation
acceptance. The current-version separation checks still run in those layouts.
The shared gate workflow at `a2dd609d494364daf26fdb3b18abbffa10095993`
uses `fetch-depth: 0`. A future shallow CI checkout must not treat the
unavailable-history skip as accepted preservation.

This evidence qualifies historical preservation only. It makes no current
quality claim from old scores, findings or version strings. R015.31 still
requires complete version ownership; R015.64 and the other quality acceptance
v1 rows retain their full gates. No release version or dependency changed.

The configured `pre-commit run --all-files` passed, including lint, types,
specification checks and the version dry run. The focused historical,
environment-example and shared-hook suite passed 33 tests without skips.
Full Python, native and installed qualification were outside this slice.

## Historical analysis current-main reconciliation

This reconciliation preserves main `472d0b28f60f631a184abdf4986aebacb5cf5550`
and the original historical-preservation tests. Only specification tables and
appended sections conflicted. Both source sets remain unchanged.
The operator amendment now points to the separate R015.32 and R015.33
qualification, and their task checkboxes reflect the completed preservation
checks. R015.31 remains open for complete native version-configuration coverage.

The historical, package-metadata, environment-example and shared-hook tests
passed 44 cases without skips on this union. Earlier test and wheel receipts
retain their recorded baselines; this reconciliation makes no new installed,
native or full-suite acceptance claim.

## Installed and native environment documentation (R015.42.2)

Base: `b04b208155a1f33b30b70df71c55c768c7502add`. This slice changes tests
and documentation only. It corrects the Python-only description of AGENT_THEME
and distinguishes the entry points' theme controls and NO_COLOR semantics.

The installed wheel comes from tracked source at the base above.
Wheel SHA-256: `3f90a423d61de012479b0c651a691ca0186974a4bfb53b6e198f2f9809e392c0`.
The isolated installation retains its dependencies; only that wheel changed.
All 76 packaged files match both the wheel and current source bytes.
The wheel build retains the existing setuptools license-deprecation warnings.
This slice makes no package-build warning-free acceptance claim.

The native tree is unchanged: `94fa72719ebf0e02b526ef91e778f85c7a674289`.
The preserved executable matches the earlier Rust 1.96.0 build receipt.
Its SHA-256 is `0cf20785126130a59200fd3dc88c8162915437bae214922c44e33f0d350ccdcb`.
No native source changed and no native rebuild was needed.

With TUI_TEST_INSTALLED_ENV and TUI_NATIVE_TEST_BINARY supplied, the entry
module passed 15 tests without skips on Linux, Python 3.12.14 and pytest 9.1.1.
The documentation module passed eight tests, including seven counterexamples.
Missing artifacts or Linux/PTY dependencies skip entry qualification and give
no acceptance evidence. Documentation checks remain available independently.
This does not qualify served theme parity, authorized host-log production,
complete native performance or the full quality acceptance v1 domains.

## Client maintenance qualification (R015.48, R015.51)

Base: `b60b72f5647dbe2662461f2d8398f2bba405455e`. This slice changes
only tests and specification records. The client, hook rules and tool pins are unchanged.
The owning implementation is `native/tuig/src/lib.rs`. Its three read
adapters remain mapped to their served operations in the client maintenance table above.

The two enforcement tests passed without skips in 1.74 seconds.
The current-source client, transport, mounted-command, history and text-file
regressions passed 407 tests without skips in 67.46 seconds with two workers.
The exact regression command was:

```bash
python -m pytest tests/test_client_maintenance_gates.py tests/test_client_read_contracts.py tests/test_client.py tests/test_client_methods.py tests/test_served_fleet_usage.py tests/test_task_history.py tests/test_history_refresh.py tests/test_history_navigation.py tests/test_mounted_command_matrix.py tests/test_text_files.py -q -n 2 -p no:randomly
```

The package import resolved inside this worktree through an explicit PYTHONPATH.
This evidence is not an installed-wheel qualification.

Python was 3.12.14 and the pre-commit runner was 4.7.0.
Configured Ruff was 0.15.12 at `6fec9b7edb08fd9989088709d864a7826dc74e80`.
Configured mypy was 1.20.2 at `fc0f09a29bb495f4a91f00266155d6282d52485d`.
The hook configuration SHA-256 is `053413c0ab09b0f920a642867ddee61618da5a5b4171ce49357352b1086fb80f`.
The client source SHA-256 is `fb27dd8facc158d81f0458e49b9b07cc0b1e1492f9a956f2d9a3c654771a3414`.

## Environment and tool-guard assessment (R015.54)

Source: [missing-client task at b4e5940](https://github.com/Knuckles-Team/tuig/blob/b4e5940acc4b21df406eeb115c0f422b0b084901/plans/spec-source-history/tasks/fix_missing_client_methods.md).
The original next step is “Consider implementing quick wins (.env.example, tool guards)”.
It is a suggestion to assess, not a defined guard implementation contract.
The source does not identify shared development hooks as the intended tool guards.

- Environment example: available under R015.43. The tracked `.env.example`
  contains only AGENT_URL and AGENT_THEME defaults and no credential. The real
  environment factory uses the loopback URL without an Authorization header.
  The file is not loaded automatically; README.md documents explicit export.
- Runtime tool guards: refusal only. `AgentClient.invoke_op` rejects approvals.*
  operations with APPROVAL_UNAVAILABLE before transport. `confirm_plan` refuses
  unsigned confirmation, including with a caller credential. Local danger
  classification and approval screens are not proof of served authorization.
- Remaining acceptance: R001.5 verifies pending display and local refusal, not
  enabled approvals. R001.3 retains signed exact-plan confirmation acceptance.
  R011.4 and R011.5 retain diff-before-write
  and command-before-run acceptance. R002.8.4 retains scoped preapproval refusal.
  This assessment does not close any of these requirements or enable tool effects.

R015.52 remains separate: its source says “Run self-improvement scripts if available”.
The existing client receipt is not a new execution of that obligation.
R015.29.1 covers shared development guards separately; it does not resolve the
source's undefined “tool guards” suggestion.

Assessment qualification used base `8ef729851afc790174422f3f33c04e9aa347d042`
and Python 3.12.14 with the current checkout explicitly on PYTHONPATH.
The following fresh bounded run passed 185 tests without skips in 1.95 seconds:

```bash
python -m pytest tests/test_source_quality.py tests/test_client.py tests/test_commands.py -q -n 2 -p no:randomly
```

The assessment test reads the original suggestion from full Git history.
It applies the actual environment example and checks authenticated production
client refusal with a recording HTTP transport. Five altered assessments reject
false guard ownership, granted approval, omitted workspace obligations and
false completion. This is source-fixture evidence, not live authorization proof.

The complete configured commit-stage `pre-commit run --all-files` passed with
pre-commit 4.7.0 and the pinned pipelines revision
`a2dd609d494364daf26fdb3b18abbffa10095993`. The first run failed to create uv's
default tool directory. Existing writable tool and cache locations resolved that error.
Hook definitions stayed unchanged. The regression rerun passed 185 tests without
skips in 1.93 seconds. This does not qualify native builds, installed wheels,
live services or the complete pre-push stage.

## Nested execution explorer acceptance

All tests below are planned; this specification change supplies no runtime acceptance.
Retain all earlier source receipts and outstanding served, native and release gates.

| Requirement | Planned proving test | Required counterexamples |
|---|---|---|
| TUIG-RUNTIME-R010.11 | `tests/test_execution_explorer_contract.py::test_snapshot_identity_and_recovery` | Root task versus step ID, replay-v1 preservation, shared run IDs, foreign owners, unknown versions, replay gaps and stale snapshots. (planned) |
| TUIG-RUNTIME-R010.12 | `tests/test_execution_explorer.py::test_nested_navigation` | Parent/child/grandchild, fan-in dependencies, invalid locator, narrow viewport and missing ancestor. |
| TUIG-RUNTIME-R010.13 | `tests/test_execution_explorer.py::test_public_records_and_folds` | Unavailable transcript, repeated and late tool events, private fields, denied refresh and changed node binding. |
| TUIG-RUNTIME-R010.14 | `tests/test_execution_explorer_served.py::test_nested_graph_journey` | Real nested producer, reconnect, concurrent branches, cancellation and two-principal isolation. (planned) |
| TUIG-RUNTIME-R012.7 | `tests/test_execution_explorer_controls.py::test_active_child_target` | Wrong target, disabled capability, stale state, duplicate submit and unknown outcome after connection loss. (planned) |
| TUIG-RUNTIME-R012.8 | `tests/test_execution_explorer_controls.py::test_completed_child_continuation` | Unsupported history, still-active child, unbound continuation and root-chat fallback. (planned) |
| TUIG-RUNTIME-R012.9 | `tests/test_execution_explorer_served.py::test_targeted_child_controls` | Child completion during review, revoked access, cancellation race and sibling isolation. (planned) |

The served fixture must actually spawn parent, child and grandchild executions through Agent Utilities and Arbora.
It must include two parallel children and an explicit fan-in dependency.
A tree drawn from fabricated events or a screenshot is not producer proof.
Run identical topology and control scenarios through the Python and native production terminals.
Record producer and consumer revisions, distribution versions, schema digest, node identities and per-run replay cursors.
Verify keyboard-only navigation, node selection, public folds, locator reopen and return to the original composer at 40 columns.
Verify one active-child message reaches only the chosen child, not its parent, grandchild or siblings.
Complete that child, invoke the separate continuation action and verify the producer-returned continuation identity.
Disconnect after submission; reconcile without duplicate delivery or a fabricated success.
Revoke access after successful display and verify stale records and actions disappear.
Cancel the selected authorized target; verify acknowledgement, eventual state and the producer-defined impact on related executions.

### Flat graph source-contract evidence

## Native flat graph source-contract coverage

The native execution graph module and loopback test file use the actual Arbora
source-contract fixture. It includes non-ASCII and maximum-length Unicode keys.
The decoder tests cover typed bounds, exact run/root binding and semantic tuple identity.
They reject duplicate evidence, cycles, unknown fields and raised child capabilities.
The public-client tests require registry advertisement and matching digests.
Missing registration makes no POST.
Malformed or denied responses do not fall back to legacy routes or direct engine calls.

Inspector TestBackend cases cover the `g` mode switch, Tab selection, 40-column
scrolling, resize, search isolation, local cancellation and stale replies.
A deterministic test cancels the awaiting completion future, then resumes its retained read handle. Each
read is scoped to the full task correlation, immutable client and generation.
Python source-contract tests check fixture provenance and schema limits only;
they do not run native code. Hosted native tests and Clippy passed on `612def9`;
actual compiled-terminal qualification uses the required journey below. R010.11 through
R010.14 and R012.7 through R012.9 remain open. No older native binary qualifies
this new graph source, and the held release prerequisite is unchanged.

## Required compiled-native graph PTY journey

`tests/test_native_public_details_pty.py` (planned again for the window) runs the real binary built by the same
native CI job. Both public-details and graph journeys must pass without skips.
The graph fixture serves only loopback registry, task and graph reads; it does
not advertise `runs.get`. Verify the validated root task/context/run, diamond
rows, separate edge details, public evidence and unavailable child controls.
Exercise Tab and Shift+Tab, then resize to 40 by 24 and back.
Hold a refresh to inspect clearing, return HTTP 403, close/reopen and quit with terminal modes restored.
Request assertions reject fallback routes, credentials, effects and any step ID
used as a root task. Each screen expectation and held response has a bounded wait.

The fixture qualifies the compiled terminal and public client path only. It does
not replace native-service, released producer/SDK or nested-agent acceptance.

## Canopy and spatial presentation acceptance

R008.3 requires explicit Canopy selection, unchanged defaults, all existing
theme cycles, no-color rules, resize and a 4.5:1 text contrast floor. Exercise
the native TestBackend and production native interaction paths, then the compiled entry point.

R010.12.1 requires stable chain, diamond, disconnected and maximum-size layout;
pan bounds; selection focus; map/list switching; narrow and search fallback;
literal hostile labels; redraw stability; and clearing after denial, close,
refresh or changed binding. Existing transport guards and effect-key isolation
remain required. Compiled PTY and served qualification are separate gates.

The spatial view labels its edge filter: only the selected step's incident
dependencies appear. All nodes and exact adjacency lists remain available.
A buffer regression distinguishes crossed pairs from the fully connected graph.
Both previously used identical terminal edge cells.

The selected-edge legend identifies graph-local plan-step `depends_on` direction.
The crossing regression changes selection and checks exact predecessor/dependent lists.
It also covers no selected card without invented edges. Held horizontal
arrows share the navigation-only repeat allowance; action repeats remain ignored.

## Native resize/input readiness acceptance

R008.4 requires keys queued with resize to arrive without another key.
Keep the existing unfenced resize, End and Tab assertion. Add a bounded
controlled case that pauses the child, queues resize and navigation, then
resumes it. The expected selection must appear without sentinel input.
Always resume or reap the child during cleanup and retain termios checks.

The first Canopy hosted run passed 184 native tests and Clippy but failed the
ordinary rapid assertion. A prior graph run passed, so that result was intermittent.
[Crossterm issue 1126](https://github.com/crossterm-rs/crossterm/issues/1126)
describes the matching readiness failure. Older-binary diagnostics are not
current acceptance. R008.4.2 requires repeated compiled runs after the correction.

## Canopy compiled qualification receipt (2026-10-24)

Source [8a05dc0](https://github.com/Knuckles-Team/tuig/commit/8a05dc0bd03beb6034ec8ab2bc244bff8cf7ac6b)
passed [native job 121002855836](https://github.com/Knuckles-Team/tuig/actions/runs/40137776795/job/121002855836):
185 native tests, Clippy, checkout build and all four required PTY cases.
No required PTY case skipped. The original rapid resize assertion and six
controlled combined/split readiness cycles passed without sentinel input.
Both Canopy color modes passed map/list, selection, resize, focus, search,
denial and effect-isolation checks. Native buffer tests covered bounds,
hostile labels and the selected-edge crossing regression.

This qualifies R010.12.1.2 and R008.4.2 for the tested Linux checkout.
The prior head 6d44a03 failed three PTY cases in run 40134463396.
Keep that intermittent input failure and fixture error in the evidence history.
The receipt update also captures real terminal cells and observed colors in
bounded PTY output. Inspect those screens and repeat the compiled gate before merge.
Installed palette, cross-terminal, served hierarchy and release qualification remain open.

## Ancestor acceptance audit regression (2026-10-24)

The bounded native evidence remains valid. Completing the flat-map child must
not mark complete hierarchy navigation as qualified. R010.12.2 retains every
unmet hierarchy criterion; the parent prose remains unchanged.

Existing gate tests assert both bounded and retained children in the hierarchy rollup.
They keep broad R008, native parity, installed Canopy, R010 and hierarchy acceptance open.
They also retain R010.14 and verify the bounded native children remain qualified.
The audit is metadata validation, not evidence for the unmet hierarchy row.
Bind it only to the existing gate requirement, never to R010.12.2.

## Python bound turn receipt coverage

`TUIG-RUNTIME-R012.6.3`: Test terminal task and status normalization, exact task,
context and run binding, malformed and unknown counters, safe integer bounds,
zero versus absence, empty counts and failed turns. Mounted status/history
tests must cover replacement on replay, stale-value clearing, fresh-client
tasks/get readback, refused reads and close during a pending read. Verify that
only the existing A2A methods are used and that history never changes the
active conversation. Resize from wide to 40 by 12 and back without covering
the footer or losing exact tooltip values. Keep installed producer and
session/cost acceptance open.

## Grouped source integration receipt (2026-10-25)

Source `706cd3661212` integrates Python turn receipts and native Canopy sage on
main `8eeb2bffa338`. Original source commits are `b89278b8093f` and `995a885f8f62`.
Production and test files retain their exact bytes. Both plan amendments remain.
The old generated receipt commits are not copied into this integration.

The combined checkout passes 393 focused Python tests with Python 3.12.14,
pytest 9.1.1 and Textual 8.2.8. The command uses `pytest -q` and
`--override-ini addopts=''` with these modules:

- `test_python_turn_usage`, `test_status_line_usage`, `test_status_line_layout`;
- `test_task_history`, `test_precommit_hooks`, `test_client`;
- `test_native_task_correlation`, `test_turn_completion`, `test_app_workers`;
- `test_tui_components`, `test_headless`, `test_canopy_theme`;
- `test_history_initial_load`, `test_history_navigation`, `test_history_refresh`;
- `test_theme_keyboard`, `test_installed_startup_ci`;
- `test_native_execution_graph_contract`;
- the theme-token and baseline-contrast cases in `test_app_handlers`.

Module names above refer to files under `tests/` with the `.py` extension.
The configured all-files pre-commit stage and Rust 1.96.0 format check pass.
Both enhanced spatial PTY cases collect; collection is not execution.
Imports come from this checkout, not from an installed product qualification.

Fresh native compilation, Rust tests, Clippy, all compiled PTY cases and the
installed startup matrix remain required for this exact native source.
Historical two-color receipts do not qualify the new sage rendering.
R008.3.2 and broader presentation, native parity and hierarchy acceptance stay
open. R012.6.2 still requires installed producer, served session totals and cost
acceptance. The full configured pre-push release stage was not run locally.

## R002 request-mode removal regression contract (2026-10-25)

`test_tui.py` verifies that the mounted composer, status line, settings and
command registry expose no request-mode selector. Ordinary text remains intact
through reverse-tab navigation. `test_tui_components.py` verifies that chat,
planning and implementation prompts reach A2A unchanged without routing metadata.
`test_mounted_command_matrix.py` preserves the full command inventory and
verifies that removed mode commands issue no request.
`test_cli_documentation.py` verifies headless submission without a mode and
rejects the removed flag rather than abbreviating it to `--model`.
`test_modal_keyboard_isolation.py` retains approval dismissal and focus checks;
`test_approval_policy.py` retains required permission policy coverage. Native
submission already has no request-mode controls or metadata. These regressions
qualify client behavior only, not producer inference or served task completion.

## Native-only cutover qualification (2026-10-25)

The Python/Textual implementation and its runtime-specific test bindings are
retired. Historical passing results do not qualify native behavior. Regenerate
status from current bindings; keep historical landing evidence distinct from
native verification. Missing composition, streaming, approval attachment,
context continuation, durable resume and ACP integration remain open.

`tests/test_native_headless.py` runs five compiled-command pipe/HTTP cases:
completed output, input-required refusal, auth-required refusal, changed-context
refusal and unknown submission without replay. Native CLI parser/state tests
cover option handling and terminal outcomes. These are controlled fixtures,
not deployed-service acceptance. Existing four native PTY journeys remain
mandatory. A skipped compiled-command test is unqualified, not passed.

The native wheel workflow must pass both Linux architectures, installed-wheel
provenance, help with an empty runtime PATH and all nine compiled-command tests.
Native Cargo tests, Clippy and repository gates are required before merge.
Source-only checks cannot authorize release or deployment.

## R011.14: explicit local ACP text transport

Native `native/tuig/tests/acp.rs` covers initialization, session binding, ordered text,
response IDs, unsupported callbacks, cancellation, EOF and frame limits.
`local_runtime` unit tests preserve flag-looking prompt data and reject mixed
local and central arguments. `tests/test_native_acp.py` exercises the compiled
`tuig` executable with scripted success, cancellation, foreign-response and
unresponsive-child cases. An unread stdout pipe must not block cancellation
or child cleanup. A separate case uses the official Python ACP 0.11.0
SDK agent with no model or tools. Required hosted checks reject skipped cases.
These tests are transport proof only. A separate source probe passed through
Arbora's actual stdio adapter, the AU loop and a synthetic FunctionModel. It used
the exact client modules in a scoped Rust harness, not the full `tuig` binary.
The probe returned `hello client`, accepted advertised close and exited zero.
Arbora was an uncommitted integration on `72fc99db`; AU used reviewed source
`3a6adb40` (upstream merge `832d317a`). Full production-binary and installed
release pairing remain pending. This is not live-provider qualification.

## R011.14 installed helper resolution

`tests/test_native_acp.py::test_native_acp_installed_helper_resolution` copies the
compiled production executable into an isolated installation directory and
starts it through an external symlink. `PATH` excludes the installation.
A sibling helper and a valid sibling symlink must complete one ACP turn, even
with a conflicting helper on `PATH`. An absent sibling must use the existing
`PATH` helper. Missing helpers, broken sibling symlinks and non-executable
siblings must fail; invalid siblings must not run a valid fallback helper.
Preserve token filtering, the invalid central endpoint and owned-child exit
checks. Hosted CI requires all thirteen ACP cases without skips. These scripted
process tests do not qualify a released backend or future optional dependency.

## Native presentation acceptance amendment (2026-10-25)

For R008, R008.1, R008.2, R008.3 and R008.3.1, the native-only decision
supersedes Python frontend coexistence and cross-frontend execution. Earlier
Python and cross-terminal receipts above remain historical evidence only.
Use current native presentation and renderer tests for their bounded claims.
Use Python PTY or gallery harnesses when they exercise the native executable.

R008.2 still requires all supported themes, full keyboard and selection
behavior, retained scrolling, no-color, reduced motion and R002 performance.
R008.3 still requires selection, resize, composer retention, theme cycling,
contrast and compiled qualification. Missing native journeys stay planned.
A deleted Python test or a native buffer test does not close those journeys.

## Native explicit-context submission

TUIG-RUNTIME-R012.3.2.1 uses `native/tuig/tests/continuation.rs`
and `cli.rs` unit tests. `tests/test_native_continuation.py` checks the compiled
headless entry point with two fresh client processes against a wire fixture.
This fixture is not a durable backend restart test. Verify canonical IDs, one prompt, fresh turn identities
and exact context forwarding. Missing, malformed or duplicate capabilities make
zero submissions. Missing, wrong or duplicate activation echoes and changed
returned contexts leave an unknown outcome with no retry. Reject observation,
AGENT_TASK_ID and local ACP combinations. Keep actual restart proof separate.

TUIG-RUNTIME-R012.3.2.2 remains open for the actual installed client and backend
restart journey, context selection and prior-turn display. Record exact producer
and consumer revisions. Refuse foreign contexts and incomplete history without
submitting a fresh replacement. A wire fixture cannot close this row.

## R013: workstream peer

| Test ID | Requirement | Test | Expected observation |
|---|---|---|---|
| T-R013 | `TUIG-RUNTIME-R013` | Every child row (planned). | See each child. |
| T-R013.1 | `TUIG-RUNTIME-R013.1` | `native/tuig/tests/workstream.rs::attach_shows_the_served_context_and_exit_records_one_checkpoint_and_one_detach` | The fake gateway receives attach with harness `tuig`, then checkpoint and detach at exit; a refusal renders and the session continues. |
| T-R013.2 | `TUIG-RUNTIME-R013.2` | `native/tuig/tests/workstream.rs::pty_session_shows_a_harness_checkpoint_and_records_exit` (planned) | The PTY screen shows the harness checkpoint before the first prompt; the gateway records one checkpoint and one detach. |
| T-R017 | `TUIG-RUNTIME-R017` | `tests/test_state_machine_census.py::test_census_policy_declares_existing_paths` | The table declares existing paths, a supported language and mode `staged`. |
| T-R018 | `TUIG-RUNTIME-R018` | `native/tuig/src/world_command.rs::tests::nearby_routes_to_the_served_operation` (+2 sibling tests) | Each subcommand reaches its served operation id with its payload; the closed refusals (missing, malformed, out-of-range, antimeridian, inverted window) never reach the network. |
| T-R019 | `TUIG-RUNTIME-R019` | `native/tuig/src/world_view.rs::tests::items_render_the_served_facts_and_mark_the_gaps` (+1 sibling test) | The envelope renders as aligned text; empty answers, truncation and unreadable answers are honest, never invented. |
| T-R020 | `TUIG-RUNTIME-R020` | Rides T-R018/T-R019 | The session routes `/world` through the existing client; a refused read passes through as `OPERATION_REFUSED`. |

## Failure modes

The matrix covers the rows a change adds or edits. A cell names the covering row or gives the reason it does not apply.

| Row | Invalid input | Missing dependency | Concurrency or race | Partial failure | Retry and idempotency | Timeout or limit | Authz boundary | Upgrade, migration, rollback |
|---|---|---|---|---|---|---|---|---|
| `TUIG-RUNTIME-R001.9` | `TUIG-RUNTIME-R001.10` (a bad operator CA refuses at start) | n/a: the provider and the bundled roots are compiled in | n/a: one configuration built once per client | n/a: a handshake completes or fails whole | n/a: the client never retries a request | n/a: the client's 10-second request bound covers the handshake | `TUIG-RUNTIME-R001.2` (HTTPS-only and credential rules) | n/a: a server without the hybrid group negotiates a classical group |
| `TUIG-RUNTIME-R001.10` | `TUIG-RUNTIME-R001.10` (an unreadable file or one with no or an invalid certificate refuses) | `TUIG-RUNTIME-R001.10` (an unset variable trusts the bundled roots only) | n/a: the file is read once at start | n/a: start fails before any request | n/a: a restart reads the file again | n/a: one local file read | `TUIG-RUNTIME-R001.2` (the CA adds trust and never relaxes verification) | n/a: removing the variable restores bundled-root trust |
| `TUIG-RUNTIME-R011.6` | TUIG-RUNTIME-R011.10 (an unknown terminalId returns a typed JSON-RPC error, host_router.rs terminal). | TUIG-RUNTIME-R011.10 (a failed shell spawn returns a typed error and no terminal is stored). | TUIG-RUNTIME-R011.13 (one pending request at a time, a second create gets PendingRequestExists). | TUIG-RUNTIME-R011.6 (kill_on_drop ends the child when its terminal drops, so no process outlives a failed call). | n/a: terminal/output only reads the capture buffer, so repeating it changes nothing. | TUIG-RUNTIME-R011.6 (limit.min(MAX_OUTPUT_BYTES) caps capture and MAX_TERMINALS caps open terminals). | TUIG-RUNTIME-R011.13 (capability must be in the closed set and create needs an explicit approval). | n/a: terminals live only in memory for one session and nothing persists. |
| `TUIG-RUNTIME-R011.7` | TUIG-RUNTIME-R011.7 (SessionRecord::from_json and load return InvalidMetadata for missing fields or unreadable files). | TUIG-RUNTIME-R011.13 (a reattached state is disconnected, so receive returns GatewayUnavailable until the adapter reconnects). | TUIG-RUNTIME-R011.13 (a re-sent pending request is accepted once and a different body is refused as RequestChanged). | TUIG-RUNTIME-R011.7 (the record holds only the session ID, root and pending request ID, so a failed save loses no file body). | TUIG-RUNTIME-R011.13 (a completed request ID is refused as AlreadyAnswered after reattach only within one state). | n/a: reattach is an in-memory rebuild with no timer or size bound beyond the small JSON record. | TUIG-RUNTIME-R011.10 (the capability set comes from the producer again, so a missing grant yields CAPABILITY_NOT_GRANTED). | TUIG-RUNTIME-R011.7 (the JSON record uses sessionId, workspaceRoot and pendingRequestId and a bad record is refused). |
| `TUIG-RUNTIME-R011.8` | TUIG-RUNTIME-R011.10 (a missing or non-string param becomes InvalidMetadata and answers as a typed refusal). | n/a: HostRouter::new marks the view and the approval state connected, so a router never meets a disconnected gateway. | TUIG-RUNTIME-R011.13 (PendingRequestExists refuses a second request while one awaits the person). | TUIG-RUNTIME-R011.8 (every failure leaves as one JSON-RPC error, so no host effect is half applied). | TUIG-RUNTIME-R011.13 (a completed request ID is refused as AlreadyAnswered, so a replay causes no second effect). | TUIG-RUNTIME-R011.6 (terminal count and output are bounded). | TUIG-RUNTIME-R011.13 (the session scope comes from the caller and the router grants nothing). | n/a: the router holds no persisted data and is rebuilt per session. |
| `TUIG-RUNTIME-R011.9` | n/a: this row names no typed refusal code, a missing directory stops with the message Workspace root must be an existing directory. | n/a: the backend executable is resolved by spawn_backend and its failure returns a startup error before any session opens. | n/a: one invocation opens one local session, so no concurrent root choice exists. | n/a: spawn_backend either returns a running child and client or an error, with no partial session. | n/a: opening a session is not retried, the operator restarts the command. | n/a: the root is a single path argument with no size or time limit beyond the operating system. | TUIG-RUNTIME-R011.10 (an untrusted root is refused with ROOT_NOT_TRUSTED before any session opens). | n/a: --workspace-root is an optional flag and an absent flag defaults to the current directory. |
| `TUIG-RUNTIME-R011.10` | TUIG-RUNTIME-R011.13 (unknown methods and unlisted capabilities map to CAPABILITY_NOT_GRANTED, bad metadata maps to the same reason). | TUIG-RUNTIME-R011.10 (GATEWAY_UNAVAILABLE when the approval state is disconnected). | TUIG-RUNTIME-R011.13 (refusals leave the pending request intact and a completed ID is refused). | TUIG-RUNTIME-R011.10 (each refusal is one error response with no result and no effect). | n/a: a refusal is a pure mapping from error to reason, so repeating it yields the same answer. | n/a: refusal mapping has no size or time bound of its own. | TUIG-RUNTIME-R011.10 (this row is the authz boundary, open_session refuses an untrusted root with ROOT_NOT_TRUSTED). | n/a: the reason strings are fixed constants and no stored data changes. |
| `TUIG-RUNTIME-R011.11` | TUIG-RUNTIME-R011.13 (an empty actor or a changed preview returns InvalidMetadata or RequestChanged and records nothing). | TUIG-RUNTIME-R011.10 (a disconnected state refuses the decision with GATEWAY_UNAVAILABLE). | TUIG-RUNTIME-R011.13 (one pending request exists at a time, so decisions do not interleave). | TUIG-RUNTIME-R011.11 (the record is pushed and the pending slot cleared in one step, so a refused decision leaves no record). | TUIG-RUNTIME-R011.13 (a second decision on the same request fails because the preview no longer matches). | n/a: records are small metadata strings with no time or size limit of their own. | TUIG-RUNTIME-R011.13 (the record names who decided and the closed capability set limits the method). | n/a: records are in memory for the session and are not persisted. |
| `TUIG-RUNTIME-R011.12` | TUIG-RUNTIME-R011.10 (an escaping or malformed path is refused with a typed reason). | TUIG-RUNTIME-R011.9 (the root and the compiled binary come from the workspace-root argument). | TUIG-RUNTIME-R011.8 (the router serves one request at a time through the single approval pane). | TUIG-RUNTIME-R011.8 (a denied write returns a typed error and leaves the file unchanged). | TUIG-RUNTIME-R011.13 (a replayed request ID is refused as already answered). | n/a: the proof is a fixed scripted run with no limit of its own. | TUIG-RUNTIME-R011.10 (containment refuses any path outside the root with PATH_OUTSIDE_ROOT). | n/a: the proof is a test and changes no stored data. |
| `TUIG-RUNTIME-R010.7` | TUIG-RUNTIME-R010.8 (malformed numbers, revisions and run IDs are refused as WrongRun or Unavailable before accept). | TUIG-RUNTIME-R010.7 (without an injected PlanValidator the plan items are dropped rather than shown). | n/a: the inspector is a single-owner state value updated from one event loop. | TUIG-RUNTIME-R010.7 (accept clears the old projection and deadline first, so a failed read leaves nothing protected). | TUIG-RUNTIME-R010.9 (a later read replaces the whole projection, so a retry cannot merge stale items). | TUIG-RUNTIME-R010.7 (an expired plan deadline refuses the plan and a regressing revision is refused). | TUIG-RUNTIME-R010.8 (caller credentials and registry digest gate the read, a denied result clears protected values). | n/a: the state is in memory and rebuilt from the next read. |
| `TUIG-RUNTIME-R011.13` | TUIG-RUNTIME-R011.13 (empty request ID, empty target or foreign session returns InvalidMetadata or WrongSession). | TUIG-RUNTIME-R011.13 (a disconnected state returns GatewayUnavailable). | TUIG-RUNTIME-R011.13 (PendingRequestExists and RequestChanged refuse a second or altered request). | TUIG-RUNTIME-R011.13 (receive stores nothing when validation fails). | TUIG-RUNTIME-R011.13 (the same pending request is accepted again, a completed ID is refused as AlreadyAnswered). | n/a: the state holds one pending request and a record list with no time bound. | TUIG-RUNTIME-R011.13 (the closed capability set refuses any method not granted). | TUIG-RUNTIME-R011.7 (restart state is carried by SessionRecord and reattach). |
| `TUIG-RUNTIME-R011.15` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.15.1` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.15.2` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.15.3` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.15.4` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.15.5` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.15.6` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.15.7` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.16` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.16.1` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.16.2` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.17` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.17.1` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.17.2` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R011.17.3` | TUIG-RUNTIME-R011.15.4 (a malformed or escaping path is refused). | TUIG-RUNTIME-R011.15.7 (a closed connection ends the conversation with a sentence). | TUIG-RUNTIME-R011.15.1 (questions wait in order and one is shown). | TUIG-RUNTIME-R011.15.2 (a write replaces the file whole or not at all). | TUIG-RUNTIME-R011.15.1 (a yes is spent by one step). | TUIG-RUNTIME-R011.16.1 (output is cut with a marker). | TUIG-RUNTIME-R011.15.1 (no step runs without the yes of the person). | n/a: nothing of the conversation is stored by the terminal. |
| `TUIG-RUNTIME-R008.2.1` | TUIG-RUNTIME-R008.2.1 (an unknown theme name falls back to the first palette). | n/a: the palettes are constants inside presentation.rs with no external dependency. | n/a: styles are pure values computed on the single render thread. | n/a: presentation_style returns one whole style and never a partial one. | n/a: style computation is pure and repeating it gives the same result. | n/a: palette lookup has no size or time limit. | n/a: the row reads no protected data and crosses no authz boundary. | n/a: the palette tokens are constants with no stored state. |
| `TUIG-RUNTIME-R008.2.2` | TUIG-RUNTIME-R008.2.2 (unhandled keys return false and empty or tiny viewports clamp without panic). | n/a: the viewport uses only the rendered line count passed by the caller. | n/a: the viewport is owned by the single render loop. | n/a: an offset update is one assignment, so no partial move exists. | n/a: repeating a navigation key only moves the row again within the clamp. | TUIG-RUNTIME-R008.2.2 (the displayed row clamps to the available rows and the height). | n/a: the row reads no protected data and crosses no authz boundary. | n/a: the viewport is in-memory only and has no stored data. |
| `TUIG-RUNTIME-R008.2.3.2.1` | TUIG-RUNTIME-R008.2.3.2.1 (repeat, release and modified F6 events are ignored by accepts_key_event). | TUIG-RUNTIME-R008.2.1 (the palette list is a constant set owned by the baseline palette row). | n/a: ThemeSelection is owned by the single event loop. | n/a: one key press changes one index, so there is no partial switch. | n/a: each press advances once and the cycle wraps around the four palettes. | n/a: the cycle has four fixed states and no time bound. | n/a: the key changes presentation only and crosses no authz boundary. | n/a: the theme choice is in memory and not persisted. |
| `TUIG-RUNTIME-R002.1.3.2.1` | TUIG-RUNTIME-R002.1.3.2.1 (an empty, long or control-character task ID returns Invalid before any request). | TUIG-RUNTIME-R002.1.3.2.1 (an unreachable server counts as Recoverable and ends as an exhausted read). | n/a: each read is one request owned by one caller and nothing is shared. | TUIG-RUNTIME-R002.1.3.2.1 (the final failure returns the last ReadFailure and keeps the earlier binding unchanged). | TUIG-RUNTIME-R002.1.3.2.1 (only tasks/get reads are retried and no effect request is ever replayed). | TUIG-RUNTIME-R002.1.3.2.1 (three attempts and a 12 second timeout bound the whole read, responses are capped by MAX_RESPONSE_BYTES). | TUIG-RUNTIME-R002.1.3.2.1 (the read carries caller credentials and a refusal is not retried). | n/a: the read adds no stored data and no wire change. |
| `TUIG-RUNTIME-R002.1.3.2.2.1` | TUIG-RUNTIME-R002.1.3.2.2.1 (invalid envelope, cursor or correlation returns InvalidEnvelope or InvalidCursor and stops the decoder). | n/a: the decoder is a pure parser with no external dependency. | n/a: one decoder instance is owned by one stream reader. | TUIG-RUNTIME-R002.1.3.2.2.1 (finish returns Truncated when the stream ends inside an event). | n/a: a stopped decoder stays stopped and the caller starts a new one. | TUIG-RUNTIME-R002.1.3.2.2.1 (line and event byte limits return StreamError::Limit). | TUIG-RUNTIME-R002.1.3.2.1 (the task correlation binding comes from an authenticated read). | n/a: the decoder holds in-memory state only. |
| `TUIG-RUNTIME-R010.8` | TUIG-RUNTIME-R010.8 (an empty or control-character task ID and malformed snapshot fields return Unavailable). | TUIG-RUNTIME-R010.8 (an absent runs.get operation sends no dispatch and returns Unavailable). | n/a: each call is an independent read and no state is shared between calls. | TUIG-RUNTIME-R010.7 (a failed read clears protected values in the inspector). | n/a: the read has no effect, so a retry only repeats the same read. | TUIG-RUNTIME-R010.8 (a slow read returns Timeout and an expired plan is refused). | TUIG-RUNTIME-R010.8 (an unauthenticated caller gets Denied and a changed registry digest refuses). | n/a: the read is a consumer of the served operation and stores nothing. |
| `TUIG-RUNTIME-R010.9` | TUIG-RUNTIME-R010.8 (invalid read inputs return a refusal that the view shows as unavailable). | TUIG-RUNTIME-R010.8 (a missing run binding or operation leaves the view empty). | TUIG-RUNTIME-R010.9 (the view owns one spawned read and a new refresh aborts the old one). | TUIG-RUNTIME-R010.9 (close, cancel and drop abort the pending read and clear protected lines). | TUIG-RUNTIME-R010.9 (a refresh replaces the earlier result and never merges). | TUIG-RUNTIME-R010.9 (an expired plan redraws without input or another read). | TUIG-RUNTIME-R010.8 (every read carries caller credentials and denial clears protected data). | n/a: the view is in memory only. |
| `TUIG-RUNTIME-R002.11` | n/a: a malformed binding, endpoint or frame is refused by HostLogs parsing and shows the unavailable notice. | n/a: an unauthenticated or denied bind shows the refused notice and no lines. | n/a: one reader is owned by the view and reads are sequential. | n/a: a failed read clears the protected lines and keeps task controls. | n/a: a read has no effect, so a repeat only fetches the next bounded batch. | n/a: bounded batch size and the binding expiry end the view. | n/a: the binding comes only from authenticated Arbora and denial clears the view. | n/a: the view reads served logs and stores nothing. |
| `TUIG-RUNTIME-R002.1.3.2.2.3` | TUIG-RUNTIME-R002.1.3.2.2.3 (an event over 16384 bytes or with a wrong shape returns an invalid error). | TUIG-RUNTIME-R002.1.3.2.2.3 (a missing terminalEvent yields ProducerUnavailable rather than an inferred event). | n/a: the event is parsed from one response owned by one reader. | TUIG-RUNTIME-R002.1.3.2.2.3 (a failed read clears the displayed event). | TUIG-RUNTIME-R002.1.3.2.1 (the point read is retried only through the bounded read recovery). | TUIG-RUNTIME-R002.1.3.2.2.3 (the event size limit is 16384 bytes). | TUIG-RUNTIME-R002.1.3.2.1 (the read carries caller credentials and the binding is checked against the retained run). | TUIG-RUNTIME-R002.1.3.2.2.3 (legacy_unbound events show as legacy unavailable). |
| `TUIG-RUNTIME-R012.2.2` | TUIG-RUNTIME-R012.2.2 (an unlisted profile is not selected and nothing is sent). | TUIG-RUNTIME-R012.2.2 (an unserved profile list sends nothing and reports unavailable). | n/a: the choice is held by one session and read at submit time. | n/a: the preference is one metadata field on one message, so no partial submit exists. | TUIG-RUNTIME-R012.2.2 (clearing the choice removes the preference from later sends). | n/a: the profile list is small and a read uses the shared client timeout. | n/a: profiles come from the served models.list list and the terminal never picks a model locally. | n/a: the preference is in memory and not persisted. |
| `TUIG-RUNTIME-R012.5.2.1` | TUIG-RUNTIME-R012.5.2.1 (a missing, non-regular, unreadable, unsupported or corrupt file returns an AttachmentRefusal notice). | n/a: the read uses only the local file system. | n/a: the read is one synchronous call owned by the caller. | TUIG-RUNTIME-R012.5.2.1 (a refusal returns an error and creates no attachment, so nothing is half added). | n/a: reading a file again produces the same attachment or the same refusal. | TUIG-RUNTIME-R012.5.2.3 (size limits come from the served limits and are checked before send). | n/a: the path is read with the operator's own file rights and no path goes to Arbora. | n/a: attachments are in memory only. |
| `TUIG-RUNTIME-R012.5.2.2` | TUIG-RUNTIME-R012.5.2.1 (a corrupt or unsupported clipboard image returns an AttachmentRefusal). | TUIG-RUNTIME-R012.5.2.2 (an unreachable clipboard returns Unavailable and the notice clipboard image unavailable). | n/a: one clipboard read is one synchronous call. | TUIG-RUNTIME-R012.5.2.2 (a refused image creates no attachment). | n/a: reading the clipboard again repeats the same classification. | TUIG-RUNTIME-R012.5.2.3 (the served limits gate the image before send). | n/a: the clipboard is the operator's own and nothing is written to disk. | n/a: clipboard bytes live in memory only. |
| `TUIG-RUNTIME-R012.5.2.3` | TUIG-RUNTIME-R012.5.2.3 (an unsupported media type returns UnsupportedType). | TUIG-RUNTIME-R012.5.2.3 (unavailable or malformed served limits return LimitsUnavailable and the send fails closed). | n/a: the check is a pure function of the group and the limits. | TUIG-RUNTIME-R012.5.2.3 (the group check runs before any request, so no part is sent when one fails). | n/a: the same group and limits always give the same result. | TUIG-RUNTIME-R012.5.2.3 (OverPartLimit, OverCountLimit and OverRequestLimit name the served limit). | TUIG-RUNTIME-R012.5.2.5 (the check uses the limits served to the authenticated caller). | n/a: the limits are read live from the agent card and not stored. |
| `TUIG-RUNTIME-R012.5.2.4` | TUIG-RUNTIME-R012.5.2.4 (control characters are stripped and the label ends at 40 characters). | TUIG-RUNTIME-R012.5.2.4 (a missing or unclear capability answer yields the text placeholder). | n/a: the render path runs on the single render loop. | TUIG-RUNTIME-R012.5.2.4 (a failed thumbnail decode falls back to the placeholder). | n/a: rendering is pure and repeating it gives the same text. | TUIG-RUNTIME-R012.5.2.4 (the capability query times out after 200 ms and the thumbnail uses at most 8 rows). | n/a: the placeholder shows only the sanitized label, width, height and size. | n/a: the placeholder is computed from the in-memory attachment. |
| `TUIG-RUNTIME-R012.5.2.5` | TUIG-RUNTIME-R012.5.2.3 (an unsupported or over-limit image is refused before the request). | TUIG-RUNTIME-R012.5.2.3 (unavailable served limits refuse the image send). | n/a: one submission carries one message owned by one caller. | TUIG-RUNTIME-R012.5.2.5 (a refusal from Arbora keeps the composer text and attachments). | n/a: submit_task sends one message per call and the operator resubmits by hand. | TUIG-RUNTIME-R012.5.2.3 (part, count and request limits come from the served limits). | TUIG-RUNTIME-R012.5.2.5 (the part goes only to Arbora with caller credentials and never to a model endpoint). | n/a: the file part is an additive field of the existing message. |
| `TUIG-RUNTIME-R012.5.2.6` | TUIG-RUNTIME-R012.5.2.1 (bad paths return a notice and leave the draft). | TUIG-RUNTIME-R012.5.2.3 (unavailable served limits make zero requests). | n/a: the proof is one scripted run. | TUIG-RUNTIME-R012.5.2.5 (a refusal keeps the draft). | n/a: the proof sends one message. | TUIG-RUNTIME-R012.5.2.3 (over-limit images make zero requests). | TUIG-RUNTIME-R012.5.2.5 (the proof checks that no listener standing in for a model endpoint is contacted). | n/a: the proof is a test and stores nothing. |
| `TUIG-RUNTIME-R004.2` | TUIG-RUNTIME-R004.2 (shared gates reject malformed source fixtures). | TUIG-RUNTIME-R004.2 (the workflows call the shared pipeline workflows at main). | n/a: each workflow run is isolated by the CI service. | n/a: a failed job fails the check and publishes nothing. | n/a: a re-run repeats the same checks. | n/a: the CI service owns job timeouts. | n/a: the workflows run with the repository's own CI permissions. | n/a: the workflow files are versioned in git and revert with the commit. |
| `TUIG-RUNTIME-R010.4.2` | TUIG-RUNTIME-R010.8 (malformed snapshots are refused). | TUIG-RUNTIME-R010.8 (a missing operation or plan is refused as unavailable). | TUIG-RUNTIME-R010.9 (one read per view prevents overlapping reads). | TUIG-RUNTIME-R010.7 (failed reads clear protected values). | n/a: the test repeats a read without effect. | TUIG-RUNTIME-R010.7 (an expired plan deadline refuses the plan). | TUIG-RUNTIME-R010.8 (another caller's state is refused by caller isolation). | n/a: the test stores nothing. |
| `TUIG-RUNTIME-R015.1` | TUIG-RUNTIME-R015.1 (test_native_function_size rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.2` | TUIG-RUNTIME-R015.2 (test_native_cli_complexity rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.3` | TUIG-RUNTIME-R015.3 (test_native_client_complexity rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.4` | TUIG-RUNTIME-R015.4 (test_native_event_handler_complexity rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.6` | TUIG-RUNTIME-R015.6 (test_native_composer_complexity rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.7` | TUIG-RUNTIME-R015.7 (test_native_nesting_depth rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.8` | TUIG-RUNTIME-R015.8 (test_security_scan_gates_configured rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.9` | TUIG-RUNTIME-R015.9 (test_every_test_asserts_an_observable_result rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.10` | TUIG-RUNTIME-R015.10 (test_readme_examples_match_cli_help rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.11` | TUIG-RUNTIME-R015.11 (test_readme_purpose_and_installation rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.12` | TUIG-RUNTIME-R015.12 (test_readme_covers_each_entry_point rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.13` | TUIG-RUNTIME-R015.13 (test_readme_navigation_reaches_each_section rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R015.14` | TUIG-RUNTIME-R015.14 (test_locked_install_instructions rejects a counterexample). | n/a: the check reads files in the repository checkout only. | n/a: the check runs in an isolated CI job. | n/a: the check passes or fails as a whole. | n/a: re-running the check gives the same result. | n/a: the CI service owns job timeouts. | n/a: the check reads public repository files and changes none. | n/a: the check adds no stored data. |
| `TUIG-RUNTIME-R001.1` | TUIG-RUNTIME-R001.1 (OperationCommand::parse rejects empty id, NaN, arrays, control characters and ids over 512 bytes). | TUIG-RUNTIME-R001.1 (invoke_operation reads the registry and refuses unadvertised ids before any POST). | n/a: one request per command and the registry digest is read per call, so no shared state races. | TUIG-RUNTIME-R001.1 (a digest or envelope mismatch returns Unavailable and no value is shown). | TUIG-RUNTIME-R001.4 (failures stay unknown and the client never retries, since reqwest retry is never). | TUIG-RUNTIME-R001.4 (client timeout of 10 seconds and 1 MiB bound render an error). | TUIG-RUNTIME-R001.2 (bearer header and TLS check happen in the client constructor). | n/a: the command is stateless and nothing persists across versions. |
| `TUIG-RUNTIME-R001.2` | TUIG-RUNTIME-R001.2 (validate_endpoint and credential_headers reject malformed endpoints and token bytes). | TUIG-RUNTIME-R001.2 (a missing token for a remote endpoint fails in auth_policy). | n/a: construction is synchronous and holds no shared state. | n/a: construction either returns a client or an error, with no partial effect. | n/a: construction sends no request, so nothing can be retried. | n/a: construction performs no network call and has no timeout. | TUIG-RUNTIME-R001.2 (the header is set sensitive and sent only over HTTPS to remote hosts). | n/a: the client holds no persisted state. |
| `TUIG-RUNTIME-R001.3` | TUIG-RUNTIME-R001.3 (PlanBinding::from_task refuses malformed identifiers and digests). | TUIG-RUNTIME-R001.3 (a missing plan yields the no-plan notice and no request). | TUIG-RUNTIME-R001.3 (the server checks the single-use lease, so a replay is refused before any effect). | TUIG-RUNTIME-R002.1.1 (the response correlation must match the bound task or the confirmation is refused). | TUIG-RUNTIME-R001.4 (a lost response stays unknown and the client does not resend). | TUIG-RUNTIME-R001.4 (the client timeout and the response size limit refuse a late or large reply). | TUIG-RUNTIME-R001.2 (confirm_plan requires a caller credential and Arbora alone authorizes the effect). | n/a: the plan is read from the live task and nothing persists across versions. |
| `TUIG-RUNTIME-R001.4` | TUIG-RUNTIME-R001.4 (parse_returned_task maps malformed JSON to the unknown-outcome message). | TUIG-RUNTIME-R001.2 (a missing credential fails submission before sending). | TUIG-RUNTIME-R001.4 (submission_completed resets cancellation and keeps the loop running). | TUIG-RUNTIME-R002.1.3.1 (an interrupted acknowledgement stays unknown and is not resubmitted). | TUIG-RUNTIME-R002.1.3.1 (the same message identity is never resent after a lost acknowledgement). | TUIG-RUNTIME-R001.4 (the client timeout and the 1 MiB bound produce an error line). | TUIG-RUNTIME-R001.2 (every request carries the caller credential and anonymous mode needs loopback). | n/a: no persisted type is involved. |
| `TUIG-RUNTIME-R001.5` | TUIG-RUNTIME-R002.1.2 (parse_task_snapshot rejects unknown states and malformed tasks). | TUIG-RUNTIME-R011.1 (the approval view is separate and holds no policy of its own). | n/a: the status text is rendered from one immutable snapshot. | n/a: the render is a pure function of one snapshot and has no partial effect. | TUIG-RUNTIME-R002.1.4 (refresh reads the same task again and never re-sends an effect). | TUIG-RUNTIME-R002.1.2 (the 1 MiB bound refuses an oversize task body). | TUIG-RUNTIME-R002.8.4 (approval stays with Arbora and only an attested preapproval suppresses the prompt). | n/a: the display holds no persisted state. |
| `TUIG-RUNTIME-R001.8` | TUIG-RUNTIME-R002.8.1 (OneShotRequest::parse refuses malformed, unknown-field and oversize requests). | TUIG-RUNTIME-R002.8.4 (an unsupported producer extension refuses before submission). | TUIG-RUNTIME-R002.8.2 (the request carries one idempotency key and the terminal submits once). | TUIG-RUNTIME-R002.8.2 (a lost launch stays indeterminate and the terminal observes instead of resending). | TUIG-RUNTIME-R002.8.1 (the generated idempotency key makes a repeated send the same message). | TUIG-RUNTIME-R002.8.2 (the observer renders output gaps and the client timeout bounds each read). | TUIG-RUNTIME-R002.8.4 (a preapproval is honoured only when Arbora attests it for the pending call). | n/a: the request is read once from standard input and not persisted. |
| `TUIG-RUNTIME-R004.1` | TUIG-RUNTIME-R004.1 (the spec group replaces the split standard, decomposition and status hooks). | n/a: the hook configuration reads no external input. | n/a: hooks run once per invocation with no shared state. | n/a: each hook reports its own result and writes nothing. | n/a: hooks are idempotent checks. | n/a: the hook runner owns timeouts and this row adds none. | n/a: the hook holds no credentials. | TUIG-RUNTIME-R004.1 (the retained secrets hook and the main rev keep the gate current). |
| `TUIG-RUNTIME-R005` | TUIG-RUNTIME-R005 (the docs layout test asserts each file exists and appears in the nav). | TUIG-RUNTIME-R005 (a missing page makes the docs layout test fail). | n/a: static pages hold no shared state. | n/a: the build either succeeds or reports the broken nav. | n/a: a build is idempotent. | n/a: a static build has no request timeout. | n/a: the pages are public and carry no credentials. | n/a: the pages carry no persisted state. |
| `TUIG-RUNTIME-R006` | TUIG-RUNTIME-R006 (the hook sections test parses pyproject.toml and asserts both tables). | TUIG-RUNTIME-R006 (a missing table fails that test). | n/a: a static file holds no shared state. | n/a: the file parses fully or not at all. | n/a: reading configuration is idempotent. | n/a: reading a local file has no timeout. | n/a: the tables hold no credentials. | n/a: the tables hold no persisted state. |
| `TUIG-RUNTIME-R007` | TUIG-RUNTIME-R007 (the workflow test asserts the job order, tag condition and artifacts). | TUIG-RUNTIME-R007 (publish-pypi needs native-wheels, so a failed qualification blocks publication). | TUIG-RUNTIME-R007 (the concurrency group serializes runs and does not cancel in progress). | TUIG-RUNTIME-R007 (a failed qualification job leaves the publisher unrun). | n/a: a release tag is published once and a rerun is a maintainer decision. | n/a: the workflow runner owns job timeouts. | TUIG-RUNTIME-R007 (contents write is granted only to the publish job and manual dispatch cannot publish). | n/a: the workflow publishes a version and has no migration step. |
| `TUIG-RUNTIME-R008.1` | TUIG-RUNTIME-R008.1 (an unknown AGENT_THEME value falls back to Tokyo Night). | n/a: the renderer uses only in-process state. | n/a: draw runs on the single terminal loop. | n/a: a draw has no partial effect beyond the next redraw. | n/a: drawing is idempotent. | n/a: drawing is synchronous and has no timeout. | n/a: the renderer holds no credentials. | n/a: presentation state is not persisted. |
| `TUIG-RUNTIME-R009` | TUIG-RUNTIME-R009 (the headings test asserts each heading). | TUIG-RUNTIME-R009 (a missing heading fails that test). | n/a: a static file holds no shared state. | n/a: the file is read whole. | n/a: reading is idempotent. | n/a: reading a local file has no timeout. | n/a: the file is public and holds no credentials. | n/a: the file carries no persisted state. |
| `TUIG-RUNTIME-R010.1` | TUIG-RUNTIME-R010.1 (read_run_operation_choice rejects empty, control-character and oversize run ids). | TUIG-RUNTIME-R010.1 (an absent registration returns Unavailable and nothing dispatches). | n/a: each read is an independent request. | TUIG-RUNTIME-R010.1 (a changed registry digest refuses the response). | n/a: a read is idempotent. | TUIG-RUNTIME-R010.1 (the client timeout renders unavailable). | TUIG-RUNTIME-R010.1 (a missing credential returns Denied before any request). | TUIG-RUNTIME-R010.1 (the api_version check refuses an unknown registry version). |
| `TUIG-RUNTIME-R010.2` | TUIG-RUNTIME-R010.2 (a missing or malformed configuration renders unavailable). | TUIG-RUNTIME-R010.1 (a missing run read renders the inspector unavailable). | n/a: the view renders one accepted snapshot. | n/a: the render is a pure function of the accepted run. | n/a: rendering is idempotent. | TUIG-RUNTIME-R010.1 (the read timeout covers the underlying request). | TUIG-RUNTIME-R010.6 (a denied read clears protected values). | n/a: configuration is read live from Arbora and not persisted. |
| `TUIG-RUNTIME-R010.3` | TUIG-RUNTIME-R010.3 (an invalid cost never renders as a measurement). | TUIG-RUNTIME-R010.1 (a missing run read renders unavailable). | n/a: the view renders one accepted snapshot. | n/a: the render is a pure function of the accepted run. | n/a: rendering is idempotent. | TUIG-RUNTIME-R010.1 (the read timeout covers the underlying request). | TUIG-RUNTIME-R010.6 (a denied read clears protected values). | n/a: values are read live from Arbora and not persisted. |
| `TUIG-RUNTIME-R010.5` | TUIG-RUNTIME-R010.5 (an unknown or missing reason renders unavailable). | TUIG-RUNTIME-R010.1 (a missing run read renders unavailable). | n/a: terminal_reason is a pure function. | n/a: the map has no partial effect. | n/a: the map is idempotent. | n/a: the map is synchronous and has no timeout. | n/a: the label carries no protected value beyond the accepted run. | n/a: reasons are read live and not persisted. |
| `TUIG-RUNTIME-R010.6` | TUIG-RUNTIME-R010.1 (the run id is validated before any dispatch). | TUIG-RUNTIME-R010.1 (an absent registration renders unavailable). | TUIG-RUNTIME-R010.1 (reads are independent requests). | TUIG-RUNTIME-R010.2 (a failed read replaces earlier values with unavailable). | n/a: reads are idempotent. | TUIG-RUNTIME-R010.1 (the client timeout renders unavailable). | TUIG-RUNTIME-R010.1 (the Denied refusal needs a caller credential). | n/a: the proof test is planned and holds no state. |
| `TUIG-RUNTIME-R002.2` | TUIG-RUNTIME-R002.2 (HostLaunchReceipt::parse refuses a frame that is not exactly 15 fields). | TUIG-RUNTIME-R002.3 (a missing reader or client refuses with zero reads). | TUIG-RUNTIME-R002.5 (the read cursor must match the bound reference or the read refuses). | TUIG-RUNTIME-R002.5 (a failed read clears the expiry and the cursor). | n/a: binding fetches a fresh receipt and holds no resend state. | TUIG-RUNTIME-R002.5 (the one-second post timeout refuses a slow read). | TUIG-RUNTIME-R002.3 (the reader must share the authenticated client and the receipt endpoint). | TUIG-RUNTIME-R002.2 (parse accepts version 1 only, so an unknown receipt version is refused). |
| `TUIG-RUNTIME-R002.3` | TUIG-RUNTIME-R002.3 (a receipt that differs from the reader receipt is refused). | TUIG-RUNTIME-R002.3 (an absent reader returns the refusal with zero reads). | n/a: the adapter is synchronous and owns no shared state. | n/a: the adapter returns a reader or an error. | n/a: the adapter sends no request. | n/a: the adapter has no timeout. | TUIG-RUNTIME-R002.3 (an unauthenticated client or foreign endpoint is refused). | n/a: the adapter holds no persisted state. |
| `TUIG-RUNTIME-R002.4` | TUIG-RUNTIME-R002.2 (an unknown interface mode makes the receipt refuse to parse). | TUIG-RUNTIME-R002.3 (a missing capability makes zero reads). | TUIG-RUNTIME-R002.5 (the view allows one read in flight). | TUIG-RUNTIME-R002.5 (a refused read closes the view and clears the lines). | n/a: opening the view starts a fresh read. | TUIG-RUNTIME-R002.5 (the read timeout refuses a slow read). | TUIG-RUNTIME-R002.2 (allows_terminal_logs gates on the bound mode and preference). | n/a: the view holds no persisted state. |
| `TUIG-RUNTIME-R002.5` | TUIG-RUNTIME-R002.5 (batch refuses oversize and malformed batches and invalidates the binding). | TUIG-RUNTIME-R002.3 (a missing reader refuses with zero reads). | TUIG-RUNTIME-R002.5 (the view spawns one read at a time and close aborts it). | TUIG-RUNTIME-R002.5 (any read error clears the cursor and expiry). | TUIG-RUNTIME-R002.5 (a retention gap stops without retry). | TUIG-RUNTIME-R002.5 (reads time out after one second). | TUIG-RUNTIME-R002.2 (the receipt binds tenant, principal and workspace and a foreign generation is refused). | n/a: cursors live in memory and are not persisted. |
| `TUIG-RUNTIME-R002.6` | TUIG-RUNTIME-R002.2 (the receipt validation covers malformed receipts). | TUIG-RUNTIME-R002.3 (a missing reader makes zero reads). | TUIG-RUNTIME-R002.5 (reads allow one in flight). | TUIG-RUNTIME-R002.5 (denial clears records). | TUIG-RUNTIME-R002.5 (a retention gap stops without retry). | TUIG-RUNTIME-R002.5 (the one-second read timeout bounds a slow render). | TUIG-RUNTIME-R002.5 (a tenant sees only its own records). | n/a: the proof is a planned test and persists nothing. |
| `TUIG-RUNTIME-R002.7` | TUIG-RUNTIME-R002.7 (a malformed card or redirect is refused). | TUIG-RUNTIME-R001.2 (a remote endpoint needs TLS and a credential). | n/a: discovery is one request on the single read slot. | n/a: discovery either returns a card or an error. | TUIG-RUNTIME-R002.7 (a local cancel stops only the discovery and no retry runs). | TUIG-RUNTIME-R002.7 (the response is bounded to 1 MiB and the client times out after 10 seconds). | TUIG-RUNTIME-R001.2 (the caller credential is sent only over an allowed transport). | n/a: the card is read live and not persisted. |
| `TUIG-RUNTIME-R002.1.1` | TUIG-RUNTIME-R002.1.1 (identifier and run_id reject missing or malformed values). | n/a: validation needs no external dependency. | n/a: validation is a pure function on one binding. | TUIG-RUNTIME-R002.1.1 (a refused event leaves the binding unchanged). | n/a: validation is idempotent. | n/a: validation is synchronous and has no timeout. | n/a: the binding carries identifiers only and no credential. | n/a: the binding is rebuilt from each read and not persisted. |
| `TUIG-RUNTIME-R002.1.2` | TUIG-RUNTIME-R002.1.2 (parse_task_snapshot rejects malformed tasks and mismatched envelopes). | TUIG-RUNTIME-R001.2 (a missing credential fails before the request). | n/a: each read is an independent request. | n/a: a read returns a snapshot or an error. | TUIG-RUNTIME-R002.1.2 (the client never retries and the read is idempotent). | TUIG-RUNTIME-R002.1.2 (responses over 1 MiB are refused). | TUIG-RUNTIME-R001.2 (each read carries the caller credential). | n/a: the snapshot is read live and not persisted. |
| `TUIG-RUNTIME-R002.1.3.1` | TUIG-RUNTIME-R002.1.3.1 (TaskSubmission::new refuses empty prompts and prompts over 65536 bytes). | TUIG-RUNTIME-R002.1.3.1 (submission needs a caller credential and refuses a prompt with AGENT_TASK_ID). | n/a: one submission owns one message identity. | TUIG-RUNTIME-R002.1.3.1 (a malformed acknowledgement stays an unknown outcome). | TUIG-RUNTIME-R002.1.3.1 (refresh never resubmits and the identity stays stable). | TUIG-RUNTIME-R002.1.3.1 (the submission timeout is 1 to 900 seconds). | TUIG-RUNTIME-R001.2 (the credential and TLS checks gate the send). | n/a: the submission is not persisted. |
| `TUIG-RUNTIME-R002.1.4` | TUIG-RUNTIME-R002.1.4 (selected_task refuses empty, oversize and control-character identifiers). | TUIG-RUNTIME-R002.1.2 (a failed read renders the error). | n/a: the read slot holds one request at a time. | TUIG-RUNTIME-R002.1.4 (a failed or denied refresh replaces protected values). | TUIG-RUNTIME-R002.1.2 (a refresh is an idempotent read). | TUIG-RUNTIME-R002.1.2 (the 1 MiB and client timeout bounds apply). | TUIG-RUNTIME-R002.1.2 (reads carry the caller credential). | n/a: the binding is rebuilt from each read. |
| `TUIG-RUNTIME-R002.1.5` | TUIG-RUNTIME-R002.1.5 (cancel_task refuses task identifiers over 80 characters). | TUIG-RUNTIME-R002.1.5 (cancellation needs a bound task). | TUIG-RUNTIME-R002.1.5 (the Cancellation state machine allows one pending request). | TUIG-RUNTIME-R002.1.5 (a malformed or unmatched response leaves the outcome unknown). | TUIG-RUNTIME-R002.1.5 (an unknown outcome is never retried and refresh only reads). | TUIG-RUNTIME-R002.1.5 (a timed-out cancellation has an unknown outcome). | TUIG-RUNTIME-R001.2 (the request carries the caller credential). | n/a: the cancellation state is not persisted. |
| `TUIG-RUNTIME-R002.8.1` | TUIG-RUNTIME-R002.8.1 (OneShotRequest::parse refuses malformed, unknown-field and oversize input). | TUIG-RUNTIME-R002.8.4 (an unsupported producer extension refuses before submission). | n/a: parsing is a pure function. | n/a: parsing returns a request or an error. | TUIG-RUNTIME-R002.8.1 (a missing idempotency key is generated once and a given key is kept). | TUIG-RUNTIME-R002.8.1 (input over 65536 bytes is refused). | TUIG-RUNTIME-R002.8.4 (preapproval_ref confers no authority until Arbora attests it). | n/a: the request is not persisted. |
| `TUIG-RUNTIME-R002.8.2` | TUIG-RUNTIME-R002.1.2 (parse_task_snapshot refuses malformed snapshots). | TUIG-RUNTIME-R002.8.1 (a missing request or task identifier refuses). | n/a: observation uses one read slot. | TUIG-RUNTIME-R002.8.5 (missing output shows unavailable and gaps show explicitly). | TUIG-RUNTIME-R002.1.3.1 (a reconnect observes the original task and never resubmits). | TUIG-RUNTIME-R002.1.2 (the 1 MiB and client timeout bounds apply). | TUIG-RUNTIME-R001.2 (each observation authenticates the caller again). | n/a: observation state is rebuilt from each read. |
| `TUIG-RUNTIME-R002.8.3` | TUIG-RUNTIME-R002.8.1 (the typed request is validated before submission). | TUIG-RUNTIME-R002.8.4 (a missing producer contract refuses before submission). | n/a: the client serves each request independently. | TUIG-RUNTIME-R002.1.3.1 (an unknown acknowledgement is not resubmitted). | TUIG-RUNTIME-R002.1.3.1 (the message identity is the idempotency key). | TUIG-RUNTIME-R002.1.2 (the existing timeout and size bounds apply). | TUIG-RUNTIME-R001.2 (the existing credential and TLS checks apply). | n/a: the transport holds no persisted state. |
| `TUIG-RUNTIME-R002.8.4` | TUIG-RUNTIME-R002.8.1 (a malformed preapproval reference is refused at parse). | TUIG-RUNTIME-R002.8.4 (an absent claim reports unavailable and keeps the prompt). | n/a: Attestation::evaluate is a pure function. | n/a: evaluation returns one verdict. | TUIG-RUNTIME-R002.8.4 (an uncertain launch stays indeterminate and is not retried). | TUIG-RUNTIME-R002.8.4 (an expired claim is refused against the client clock). | TUIG-RUNTIME-R002.8.4 (revoked, foreign or changed bindings never bypass the prompt). | n/a: claims are read live from the task. |
| `TUIG-RUNTIME-R002.8.5` | TUIG-RUNTIME-R002.8.5 (missing or regressing fields show unavailable). | TUIG-RUNTIME-R002.8.2 (a missing task read shows the error). | n/a: evidence renders from one snapshot. | n/a: evidence rendering has no partial effect. | TUIG-RUNTIME-R002.8.2 (a reconnect preserves identifiers). | TUIG-RUNTIME-R002.8.2 (the read bounds apply). | TUIG-RUNTIME-R002.8.5 (credentials and raw parameters are excluded). | n/a: evidence is read live and not persisted. |
| `TUIG-RUNTIME-R002.8.6` | TUIG-RUNTIME-R002.8.1 (the request model refuses malformed input). | TUIG-RUNTIME-R002.8.4 (an unsupported producer refuses before submission). | TUIG-RUNTIME-R002.8.2 (duplicate events and reconnects observe the original task). | TUIG-RUNTIME-R002.8.5 (a disconnect leaves an explicit output gap). | TUIG-RUNTIME-R002.8.2 (a reconnect never submits another effect). | TUIG-RUNTIME-R002.8.5 (resume-position expiry shows a gap). | TUIG-RUNTIME-R002.8.4 (missing, expired and revoked preapprovals cause zero backend effects). | n/a: the proof is a planned test and persists nothing. |
| `TUIG-RUNTIME-R011.14` | TUIG-RUNTIME-R011.14 (options refuses a missing or malformed model, prompt or conflicting central mode). | TUIG-RUNTIME-R011.14 (a missing installed backend refuses the start). | TUIG-RUNTIME-R011.14 (sequential turns need an acknowledged prior outcome and one request pends at a time). | TUIG-RUNTIME-R011.14 (finish_backend closes or kills and reaps the owned child on every outcome). | TUIG-RUNTIME-R011.14 (a one-shot prompt cannot be sent twice and a refused request has no automatic retry). | TUIG-RUNTIME-R011.14 (frames are bounded to 256 KiB and a turn times out after 330 seconds). | TUIG-RUNTIME-R011.14 (the backend owns authority and an unsupported client capability is refused). | n/a: sessions are not durable and nothing resumes across versions. |
| `TUIG-RUNTIME-R011.1` | TUIG-RUNTIME-R011.1 (Capability::parse maps unknown methods to a typed refusal). | TUIG-RUNTIME-R011.1 (a request outside the granted set is refused). | TUIG-RUNTIME-R011.1 (receive refuses a second pending request). | n/a: the view changes only through receive and decide. | TUIG-RUNTIME-R011.1 (an answered request is refused as already answered). | n/a: the view has no timer. | TUIG-RUNTIME-R011.1 (the view holds only the producer grant and no local policy). | TUIG-RUNTIME-R011.14 (session state is not persisted and durable resume is excluded). |
| `TUIG-RUNTIME-R011.2` | TUIG-RUNTIME-R011.3 (contained_path refuses empty, control-character and escaping paths). | TUIG-RUNTIME-R011.1 (a method outside the closed capability set is refused). | n/a: a read changes no state. | n/a: a read returns the whole text or an error. | n/a: a read is idempotent. | TUIG-RUNTIME-R011.14 (ACP frame and output bounds apply). | TUIG-RUNTIME-R011.1 (serve_local_read needs the producer grant and local policy cannot widen it). | n/a: no persisted type is involved. |
| `TUIG-RUNTIME-R011.3` | TUIG-RUNTIME-R011.3 (contained_path refuses empty and control-character paths). | TUIG-RUNTIME-R011.3 (a root that cannot be canonicalized is refused). | n/a: containment is evaluated per request. | n/a: containment returns a path or an error before any effect. | n/a: containment is idempotent. | n/a: containment is synchronous and has no timeout. | TUIG-RUNTIME-R011.3 (no trust-mode bypass skips containment). | n/a: containment holds no persisted state. |
| `TUIG-RUNTIME-R011.4` | TUIG-RUNTIME-R011.3 (contained_write_target refuses control characters and escaping targets). | TUIG-RUNTIME-R011.1 (a gateway that is not connected refuses the decision). | TUIG-RUNTIME-R011.1 (one pending request exists at a time). | TUIG-RUNTIME-R011.4 (decide_write refuses when the file no longer matches the previewed old text). | TUIG-RUNTIME-R011.1 (an answered request cannot be answered again). | n/a: the approval waits for the person with no timer. | TUIG-RUNTIME-R011.1 (only an explicit approval writes and a denial leaves the bytes unchanged). | n/a: no persisted type is involved. |
| `TUIG-RUNTIME-R011.5` | TUIG-RUNTIME-R011.3 (contained_directory refuses a working directory outside the root). | TUIG-RUNTIME-R011.1 (a gateway that is not connected refuses the decision). | TUIG-RUNTIME-R011.1 (one pending request exists at a time). | TUIG-RUNTIME-R011.1 (a changed pending request is refused before spawn). | TUIG-RUNTIME-R011.1 (an answered request cannot be answered again). | n/a: the approval waits for the person with no timer. | TUIG-RUNTIME-R011.1 (a denial spawns zero processes). | n/a: no persisted type is involved. |
| `TUIG-RUNTIME-R015.15` | TUIG-RUNTIME-R015.39 (_architecture_named is checked against a counterexample README with main.rs renamed). | TUIG-RUNTIME-R015.16 (the docs/architecture.md link target must exist). | n/a: the test only reads README.md from the checkout and holds no shared state. | n/a: the test is one pure read with a single assertion path, so no partial output exists. | n/a: re-reading the unchanged README gives the same verdict. | TUIG-RUNTIME-R015.52 (the native-checks job timeout bounds the pytest run). | n/a: the test reads a tracked file and serves no method. | n/a: the README is plain text and persists no schema. |
| `TUIG-RUNTIME-R015.16` | TUIG-RUNTIME-R015.39 (the test appends a ghost docs/ghost.md link and must see it rejected). | TUIG-RUNTIME-R015.15 (the architecture page it links to must exist). | n/a: _links_resolve only calls Path.exists on tracked files. | n/a: the first missing target fails the whole check, so no partial result is kept. | n/a: link resolution is a pure read that repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: the test reads repository files and serves no method. | n/a: links are plain text with no stored schema to migrate. |
| `TUIG-RUNTIME-R015.17` | TUIG-RUNTIME-R015.39 (the test needs a stale-path counterexample that it rejects). | TUIG-RUNTIME-R015.28 (the commands listed in the guide are the lint gates). | n/a: the test reads CONTRIBUTING.md and the source tree without writing. | n/a: the test fails on the first stale source-map path and keeps no partial state. | n/a: the check is a read-only comparison with the same result each run. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: the guide documents commands and serves no method. | n/a: the guide is prose with no persisted schema. |
| `TUIG-RUNTIME-R015.18` | TUIG-RUNTIME-R015.39 (the test must reject a mismatched declaration fixture). | TUIG-RUNTIME-R015.31 (Cargo.toml version and metadata mirrors share the same manifest file). | n/a: the test only reads LICENSE and two manifests. | n/a: a mismatch fails the single check and leaves no partial output. | n/a: a read-only comparison repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: license files are static text and serve no method. | n/a: the license declaration carries no stored schema to migrate. |
| `TUIG-RUNTIME-R015.19` | TUIG-RUNTIME-R015.39 (the test also flags a generated 901-line counterexample). | n/a: the test reads only native/tuig/src and needs no external service. | n/a: the test reads source files and writes nothing. | n/a: the test collects every oversized module before asserting, so it reports all of them. | n/a: counting lines of an unchanged tree gives the same result. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: the test measures source and serves no method. | n/a: module size is a source property with no stored data. |
| `TUIG-RUNTIME-R015.20` | TUIG-RUNTIME-R015.39 (a generated 17-method impl must be flagged by the test). | n/a: the test parses native/tuig/src text and needs no service. | n/a: the test only reads source files. | n/a: all offending impl blocks are gathered before the single assertion. | n/a: a pure count of an unchanged tree repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: the test measures source and serves no method. | n/a: impl structure is source only and stores nothing. |
| `TUIG-RUNTIME-R015.21` | TUIG-RUNTIME-R015.39 (the test prepends use crate::ArboraClient and use reqwest::Client and must reject both). | n/a: the test reads presentation.rs and needs no service. | n/a: the test only reads source. | n/a: the first forbidden use line fails the single assertion with no partial state. | n/a: scanning unchanged use lines repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: ThemeSelection and presentation_style are pure style helpers and serve no method. | n/a: presentation.rs holds no persisted data. |
| `TUIG-RUNTIME-R015.22` | TUIG-RUNTIME-R015.39 (the test must reject a source that reads the ambient clock). | TUIG-RUNTIME-R015.37 (the shared serve_raw fixture is the injected server). | n/a: injected collaborators are built per test and share no state. | n/a: the test lists every ambient clock reader before one assertion. | n/a: a read-only source scan repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: ArboraClient::new only validates endpoint and token text and does not authorize a method. | n/a: dependency wiring is source structure with no persisted schema. |
| `TUIG-RUNTIME-R015.23` | TUIG-RUNTIME-R015.39 (the test appends an unlisted_module counterexample and expects it reported). | TUIG-RUNTIME-R015.15 (docs/architecture.md must exist and be linked from the README). | n/a: the test reads two tracked files. | n/a: _architecture_names returns every unnamed module in one pass. | n/a: a read-only comparison repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: module declarations serve no method. | n/a: module layout is source structure with no stored schema. |
| `TUIG-RUNTIME-R015.24` | TUIG-RUNTIME-R015.39 (the test must reject a row whose path is absent). | TUIG-RUNTIME-R015.25 (the same docs/concepts.md registry is parsed). | n/a: the test only reads docs/concepts.md and checks paths. | n/a: _unowned_concepts gathers every bad row before one assertion. | n/a: parsing an unchanged registry repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: the registry is documentation and serves no method. | n/a: docs/concepts.md carries no version. |
| `TUIG-RUNTIME-R015.25` | TUIG-RUNTIME-R015.39 (the test must reject an injected undeclared concept). | TUIG-RUNTIME-R015.24 (the concept registry it compares against must parse). | n/a: the test scans tracked text and keeps no shared state. | n/a: every orphan reference is collected before the single assertion. | n/a: a read-only scan repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: the scan reads docs and serves no method. | n/a: concept references are prose with no persisted schema. |
| `TUIG-RUNTIME-R015.26` | TUIG-RUNTIME-R015.39 (the binding test must reject an unbound file fixture). | n/a: the test reads test files in the checkout only. | n/a: the test reads files and writes nothing. | n/a: all unbound files are collected before the single assertion. | n/a: a read-only scan repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: the scan serves no method. | n/a: the spec comment is source text with no stored schema. |
| `TUIG-RUNTIME-R015.27` | TUIG-RUNTIME-R015.39 (the test must reject a long function without a comment and one with an unknown ID). | n/a: the test reads native/tuig/src and the requirement table only. | n/a: the test reads source and writes nothing. | n/a: every uncontracted function is collected per module before one assertion. | n/a: a read-only scan repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: the scan serves no method. | n/a: the contract comment is source text with no stored schema. |
| `TUIG-RUNTIME-R015.28` | TUIG-RUNTIME-R015.39 (the lint test must reject a workflow lacking either command). | TUIG-RUNTIME-R015.52 (the toolchain and cargo components must be installed by the native-checks job). | n/a: fmt and clippy only read the crate and write no shared state. | n/a: a failing step stops the job with a nonzero exit and no partial artifact. | n/a: rerunning the gates on an unchanged tree gives the same result. | TUIG-RUNTIME-R015.52 (native-checks sets a 15 or 60 minute timeout). | n/a: lint gates serve no method. | n/a: the pinned toolchain version is a CI input and stores no data. |
| `TUIG-RUNTIME-R015.29.1` | TUIG-RUNTIME-R015.29.1 (test_shared_hook_rejects_changed_semantics refuses altered fields). | TUIG-RUNTIME-R015.29.2 (the other pinned hooks share the same config file). | n/a: the test only reads .pre-commit-config.yaml. | n/a: each hook id is a separate parametrized case with no shared output. | n/a: a read-only comparison repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the run). | n/a: a hook configuration serves no method. | TUIG-RUNTIME-R015.29.1 (test_shared_hook_rejects_wrong_owner_revision refuses a stale revision). |
| `TUIG-RUNTIME-R015.29.2` | TUIG-RUNTIME-R015.39 (the test must reject a branch name used as a rev). | TUIG-RUNTIME-R015.29.1 (the shared owner pins reuse the same config loader). | n/a: the test reads one YAML file. | n/a: all unpinned hooks are listed before the single assertion. | n/a: a read-only comparison repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the run). | n/a: hook pins serve no method. | n/a: a rev is config text with no stored schema. |
| `TUIG-RUNTIME-R015.30.2` | TUIG-RUNTIME-R015.30.2 (help_does_not_swallow_values_or_invalid_argument_combinations keeps mixed flags and a --help prompt value invalid). | n/a: help_requested runs before any endpoint, token or terminal setting is read. | n/a: each invocation is a separate process that prints one constant string. | n/a: print! of one constant string leaves no partial state to recover. | n/a: help output is constant and identical on every call. | n/a: help never connects or waits so no timeout applies. | n/a: help makes no served call and needs no credential. | n/a: CLI_HELP is a source constant and persists no data. |
| `TUIG-RUNTIME-R015.31` | TUIG-RUNTIME-R015.39 (the test adds a stale cargo 0.1.0 counterexample and must reject it). | n/a: the test reads manifests only. | n/a: the test reads manifests and the declared places only. | n/a: `autoversioner bump` rewrites all places in one command, and the test only reads them afterward. | n/a: re-reading unchanged manifests repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: version strings serve no method. | TUIG-RUNTIME-R015.32 (historical reports stay outside the mirror list so a bump cannot rewrite them). |
| `TUIG-RUNTIME-R015.32` | TUIG-RUNTIME-R015.32 (test_historical_report_rejects_changed_bytes refuses altered bytes). | TUIG-RUNTIME-R015.33 (the Markdown report uses the same git history reader). | n/a: the test only reads blobs from immutable git history. | n/a: each report is a separate parametrized case. | n/a: reading the same commit blob repeats identically. | n/a: the test runs one git read per report and defines no wait. | n/a: the test reads local git history and serves no method. | TUIG-RUNTIME-R015.31 (test_historical_report_rejects_release_rewriting refuses registration as a version mirror). |
| `TUIG-RUNTIME-R015.33` | TUIG-RUNTIME-R015.33 (test_historical_report_rejects_changed_bytes refuses altered bytes). | TUIG-RUNTIME-R015.32 (the JSON report shares the history reader and shallow-clone handling). | n/a: the test only reads blobs from immutable git history. | n/a: each report is a separate parametrized case. | n/a: reading the same commit blob repeats identically. | n/a: the test runs one git read per report and defines no wait. | n/a: the test reads local git history and serves no method. | TUIG-RUNTIME-R015.31 (release rewriting of the report is refused by the mirror check). |
| `TUIG-RUNTIME-R015.34` | TUIG-RUNTIME-R015.39 (the test flags a generated 1201-line counterexample). | n/a: the test globs native/tuig/tests and tests with no external service. | n/a: the test reads files and writes nothing. | n/a: every oversized file is listed before the single assertion. | n/a: counting lines of an unchanged tree repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: the test measures files and serves no method. | n/a: file length is a source property with no stored data. |
| `TUIG-RUNTIME-R015.35` | TUIG-RUNTIME-R015.39 (the test needs an over-limit counterexample that it rejects). | n/a: the test globs tracked test files with no external service. | n/a: the test reads files and writes nothing. | n/a: every over-limit file is collected before the single assertion. | n/a: counting items in an unchanged tree repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: the test counts source items and serves no method. | n/a: test counts are a source property with no stored data. |
| `TUIG-RUNTIME-R015.36` | TUIG-RUNTIME-R015.39 (the layer test needs a misplaced-file counterexample that it rejects). | TUIG-RUNTIME-R015.52 (the PTY layer needs the compiled binary supplied by the CI job). | n/a: the test reads directory layout only. | n/a: the test reads files and writes nothing. | n/a: a read-only layout check repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the layered test runs). | n/a: the layout check serves no method. | n/a: layout is a source property with no stored data. |
| `TUIG-RUNTIME-R015.37` | TUIG-RUNTIME-R015.39 (the fixture entry test needs a counterexample without serve_raw). | TUIG-RUNTIME-R015.38 (tests must call the helpers in support/mod.rs instead of raw listeners). | TUIG-RUNTIME-R015.37 (bind in support/mod.rs uses port 0 so parallel tests never collide on a port). | n/a: each helper call binds its own ephemeral listener and a failing test leaves no shared artifact. | n/a: a fresh listener per test makes reruns independent. | n/a: helpers set no deadline, and each test bounds its own wait. | n/a: fixtures serve loopback test traffic only. | n/a: helpers hold no persisted data. |
| `TUIG-RUNTIME-R015.38` | TUIG-RUNTIME-R015.39 (the reuse test needs a direct TcpListener counterexample that it rejects). | TUIG-RUNTIME-R015.37 (the helper module the tests must reuse is owned there). | n/a: the test scans test sources and starts no listener itself. | n/a: all offending files are collected before the single assertion. | n/a: a source scan repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: the scan serves no method. | n/a: fixtures hold no persisted data. |
| `TUIG-RUNTIME-R015.39` | TUIG-RUNTIME-R015.39 (test_every_test_asserts_an_observable_result checks each test body for an assertion). | n/a: the test reads test sources only. | n/a: the test reads files and writes nothing. | n/a: all assertion-free tests are listed before the single assertion. | n/a: a source scan repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: the scan serves no method. | n/a: assertions are source text with no stored data. |
| `TUIG-RUNTIME-R015.40` | TUIG-RUNTIME-R015.40 (the test flags bare assert!(true) and is_ok()-only checks). | n/a: the test reads test sources only. | n/a: the test reads files and writes nothing. | n/a: all weak tests are listed before the single assertion. | n/a: a source scan repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: the scan serves no method. | n/a: assertion style is source text with no stored data. |
| `TUIG-RUNTIME-R015.41.2` | TUIG-RUNTIME-R015.39 (the inventory test must reject an undocumented variable). | TUIG-RUNTIME-R015.30.2 (CLI_HELP in main.rs is the help text it compares against). | n/a: the test reads source and docs only. | n/a: the test names every undocumented variable in the first failing assertion message. | n/a: a read-only comparison repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scan). | n/a: the scan serves no method, and launch_app rejects AGENT_TASK_ID with a local runtime before any call. | n/a: documented variable names are text with no stored schema. |
| `TUIG-RUNTIME-R015.42.1` | TUIG-RUNTIME-R015.42.1 (unknown_theme_falls_back_to_first_palette proves an unknown name selects THEMES index 0). | TUIG-RUNTIME-R015.41.2 (the same docs/configuration.md file must exist and list the variables). | n/a: ThemeSelection holds plain index and flag values with no shared state. | n/a: the test reads one doc file. | n/a: a read-only regex check repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: theme selection is local presentation and serves no method. | n/a: theme names are read from the environment on each launch and persist nothing. |
| `TUIG-RUNTIME-R015.42.2` | TUIG-RUNTIME-R015.42.1 (an unknown name falls back to the first registered theme rather than erroring). | TUIG-RUNTIME-R015.52 (the PTY test needs TUI_NATIVE_TEST_BINARY and pyte from the CI job). | n/a: each PTY run is its own child process with its own environment. | n/a: the test closes the terminal in a finally block, and a failed run leaves nothing persisted. | n/a: every run starts a new process, so reruns are independent. | TUIG-RUNTIME-R015.52 (CI job timeout bounds each PTY run). | n/a: the test serves only a local agent card and sends no credential. | n/a: the theme value comes from the environment per launch and persists nothing. |
| `TUIG-RUNTIME-R015.43` | TUIG-RUNTIME-R015.43 (the test rejects an AGENT_BEARER_TOKEN line, an https remote URL and a command substitution value). | TUIG-RUNTIME-R015.41.2 (the variable names must be ones the binary reads and documents). | n/a: the test reads one file. | n/a: the test is one pure read with no partial result. | n/a: a read-only parse repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: the file is not loaded by the terminal and holds no credential. | n/a: two loopback defaults hold no schema, and the terminal does not load the file. |
| `TUIG-RUNTIME-R015.47` | TUIG-RUNTIME-R015.47 (get_run returns Unavailable for a blank, control-character or over-512-char task id). | TUIG-RUNTIME-R015.47 (an unregistered operation or wrong registry digest yields Unavailable). | TUIG-RUNTIME-R015.47 (accept sets projection to None first, and a run switch resets all state). | TUIG-RUNTIME-R015.47 (a failed read leaves no projection, so protected values never stay on screen). | TUIG-RUNTIME-R015.47 (get_run issues one request per call and never retries a retired route). | TUIG-RUNTIME-R015.47 (a request timeout maps to ReadRefusal::Timeout). | TUIG-RUNTIME-R015.47 (an HTTP 401 or 403 reply, or a missing credential, maps to ReadRefusal::Denied). | n/a: the inspector keeps no persisted data, and the registry digest is read per request. |
| `TUIG-RUNTIME-R015.48` | TUIG-RUNTIME-R015.48 (_native_ci_gates reads each run step and rejects a missing command or flag). | TUIG-RUNTIME-R015.52 (the job installs the pinned rustfmt and clippy components). | n/a: the test only parses ci.yml. | n/a: the test is one parse with no partial output. | n/a: a read-only parse repeats identically. | TUIG-RUNTIME-R015.52 (native-checks sets timeout-minutes). | n/a: the gate serves no method. | n/a: the workflow pins toolchain 1.96.0 as config text with no stored data. |
| `TUIG-RUNTIME-R015.52` | TUIG-RUNTIME-R015.52 (the PTY step asserts the exact case count of 43 with no skipped, failed or errored case). | TUIG-RUNTIME-R015.48 (the job needs the toolchain and uv environment installed by earlier steps). | TUIG-RUNTIME-R015.52 (CARGO_BUILD_JOBS is 2 so builds bounded by the job do not starve each other). | TUIG-RUNTIME-R015.52 (set -euo pipefail stops the PTY step on the first failure). | n/a: a rerun starts a fresh checkout and fresh binary. | TUIG-RUNTIME-R015.52 (timeout-minutes is 15 on a pull request and 60 otherwise). | n/a: the job runs local tests with no served credential. | n/a: CI definitions hold no persisted data. |
| `TUIG-RUNTIME-R015.53` | TUIG-RUNTIME-R015.53 (key() ignores release events, modified F6 and every other key code). | n/a: ThemeSelection needs no service and the theme list is a compile-time array. | n/a: the selection is owned by one session event loop and is never shared across threads. | n/a: key() changes one index in one step. | n/a: each F6 press advances one theme by design, and repeats are not collapsed. | n/a: key() is synchronous and waits on nothing. | n/a: theme switching is local presentation and serves no method. | n/a: the selected index lives in memory and is gone at exit. |
| `TUIG-RUNTIME-R015.54` | TUIG-RUNTIME-R015.54 (decide returns InvalidMetadata for a blank actor). | TUIG-RUNTIME-R015.54 (decide returns GatewayUnavailable when the state is not connected). | TUIG-RUNTIME-R015.54 (decide returns RequestChanged when the preview no longer matches the pending request). | TUIG-RUNTIME-R015.54 (a refused decision returns before records.push so no half record exists). | TUIG-RUNTIME-R015.54 (a successful decision clears pending, so a second decision is refused). | n/a: decide is synchronous and waits on nothing. | TUIG-RUNTIME-R015.54 (host_effects maps denied and out-of-root approvals to APPROVAL_DENIED and PATH_OUTSIDE_ROOT). | n/a: decision records live in memory for one session and persist nothing. |
| `TUIG-RUNTIME-R015.55` | TUIG-RUNTIME-R015.55 (the test inspects hook ids and project metadata for each configured check). | TUIG-RUNTIME-R015.29.1 (the shared hooks the checks run through must resolve to their pinned owners). | n/a: the test only reads configuration files. | n/a: the test is one read with no partial output. | n/a: a read-only parse repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the check). | n/a: configuration checks serve no method. | n/a: hook and metadata files hold no persisted schema. |
| `TUIG-RUNTIME-R015.56` | TUIG-RUNTIME-R015.19 (module size is measured on a generated oversized counterexample). | TUIG-RUNTIME-R015.28 (clippy is the lint tool the measurement reuses). | n/a: the test reads source and the CI file only. | n/a: the test lists every offender before a single assertion. | n/a: a read-only measurement repeats identically. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the run). | n/a: the measurement serves no method. | n/a: structural limits are a source property with no stored data. |
| `TUIG-RUNTIME-R015.57` | TUIG-RUNTIME-R015.57 (the test checks each scanner hook id and the advisory workflow). | TUIG-RUNTIME-R015.29.2 (bandit and the secrets hook come from the pinned hook list). | n/a: the test reads configuration files and starts no scanner. | n/a: a scanner failure fails its own step and writes no shared state. | n/a: a rerun scans the same tree with the same database date recorded. | TUIG-RUNTIME-R015.52 (CI job timeout bounds the scanners). | n/a: scanners read the repository and serve no method. | n/a: the advisory database is fetched per run and stores nothing in the repository. |
| `TUIG-RUNTIME-R015.58` | TUIG-RUNTIME-R015.58 (the coverage verifier is run against a body with low line and low branch values). | TUIG-RUNTIME-R015.52 (the native-checks job produces the test runs that coverage measures). | n/a: coverage reports are written per run and read afterward. | n/a: a failed measurement leaves no accepted report. | n/a: a rerun measures the same tree and overwrites the report. | TUIG-RUNTIME-R015.52 (the CI job timeout bounds the measured suite). | n/a: coverage measurement serves no method. | n/a: coverage reports hold no persisted schema. |
| `TUIG-RUNTIME-R008.3.2` | TUIG-RUNTIME-R008.3.1 (ThemeSelection::new maps an unknown theme or NO_COLOR value to a fixed style in presentation.rs). | TUIG-RUNTIME-R008.3.1 (the PTY case needs the compiled binary and the canopy theme from AGENT_THEME). | n/a: each PTY run owns its own pseudo terminal and fixture server, so no state is shared. | n/a: the case asserts both color modes and a failure in either one fails the whole run. | n/a: re-running the case rebuilds its fixture, so the verdict does not depend on earlier runs. | TUIG-RUNTIME-R008.4.2 (the PTY helpers bound each wait so a stalled screen fails instead of hanging). | n/a: the case reads a local fixture and serves no method. | n/a: the theme table holds no stored schema and canopy border text is recomputed from constants. |
| `TUIG-RUNTIME-R010.12.1.1` | TUIG-RUNTIME-R010.11 (ExecutionGraph rejects more than 64 nodes, more than 2016 edges or malformed fields before SpatialGraph::new runs). | TUIG-RUNTIME-R010.11 (the layout needs a graph that execution_graph.rs already validated). | TUIG-RUNTIME-R010.12.1.2 (InspectorView::graph_applies drops a graph reply whose generation or binding changed during a resize or refresh). | n/a: the layout is a pure function of the graph and a failed read leaves graph_refusal set instead of a half map. | TUIG-RUNTIME-R010.12.1.2 (pressing the map key again keeps selection and search because the view state is reused). | TUIG-RUNTIME-R010.11 (the node and edge caps bound the layout size and the Viewport clamps pan offsets). | TUIG-RUNTIME-R012.1 (the graph read goes through the authenticated client, and a denied read clears the map). | n/a: the map is recomputed from the served graph and persists no schema. |
| `TUIG-RUNTIME-R010.12.1.2` | TUIG-RUNTIME-R010.12.1.1 (label() in spatial_graph.rs replaces newline and tab and literal() escapes control characters). | TUIG-RUNTIME-R010.12.1.1 (the PTY case needs the compiled binary and the NativeTerminal helper). | TUIG-RUNTIME-R010.12.1.1 (resize during a pending read is handled by the generation check in graph_applies). | n/a: the case ends on denial with the map cleared, so no partial map remains to assert on. | n/a: re-running the case restarts a fresh PTY and fixture server. | TUIG-RUNTIME-R008.4.2 (the PTY helper bounds each wait on the screen). | TUIG-RUNTIME-R010.12.1.1 (the denial step asserts protected data disappears from the screen). | n/a: the case reads a fixture and holds no stored schema. |
| `TUIG-RUNTIME-R010.12.2` | TUIG-RUNTIME-R010.11 (the planned invalid-locator test relies on execution_graph.rs refusing malformed keys with ReadRefusal::Unavailable). | TUIG-RUNTIME-R010.12.1 (a missing ancestor falls back to the flat list because the code still prints Spawned children: unsupported). | TUIG-RUNTIME-R010.12.1.2 (focus and reopen reuse the InspectorView state that survives resize). | n/a: opening details is one read-only call, so no partial write can occur. | n/a: reopening a node repeats the same read-only request. | TUIG-RUNTIME-R010.11 (the node cap of 64 and the edge cap of 2016 bound the hierarchy). | TUIG-RUNTIME-R010.12.1.1 (node selection opens details only through the authorized client read). | n/a: the hierarchy is derived from the served graph and persists no schema. |
| `TUIG-RUNTIME-R008.4.1` | n/a: the row selects Cargo features and takes no runtime input. | TUIG-RUNTIME-R008.4 (the libc feature must resolve in the locked dependency closure). | TUIG-RUNTIME-R008.4.2 (the controlled PTY case sends keys and resize together to expose a lost event). | n/a: enable_terminal_input restores mouse and paste modes itself when the second command fails, so no half-enabled state stays. | n/a: the backend choice is compile time and has no retried call. | TUIG-RUNTIME-R008.4.2 (the repeated PTY run bounds the wait for each event). | n/a: terminal input has no authorization boundary. | n/a: a Cargo.toml feature set holds no stored data, and rollback is a revert of the lock file. |
| `TUIG-RUNTIME-R008.4.2` | TUIG-RUNTIME-R008.4.1 (the case sends only keys and sizes that the level-triggered backend must deliver). | TUIG-RUNTIME-R008.4.1 (the case needs the supported Crossterm backend and the compiled binary). | TUIG-RUNTIME-R008.4.1 (resize and key events race on the same EventStream, which is the failing scenario). | n/a: a missed event fails the case at once, so no partial result is accepted. | n/a: the case repeats on a fresh PTY each time and keeps no state. | n/a: the row forbids relaxing the timeout, so the existing wait bounds stay fixed. | n/a: the case reads a local fixture and serves no method. | n/a: the test holds no stored schema. |
| `TUIG-RUNTIME-R012.6.3` | TUIG-RUNTIME-R012.6.1 (decode_counts rejects unknown keys and counts above the maximum, which leaves usage unavailable). | TUIG-RUNTIME-R012.6.1 (a task without metadata/arbora/usage or a run id yields Unavailable instead of zero). | TUIG-RUNTIME-R012.6.2 (a foreign receipt fails identity_matches and the next read replaces the snapshot). | n/a: from_task is pure and returns all counters or none, so no partial total is kept. | TUIG-RUNTIME-R012.6.1 (a replayed read replaces the snapshot and never accumulates totals). | n/a: the receipt is read from one task response and has no separate wait. | TUIG-RUNTIME-R012.1 (the receipt comes only through the authenticated task read and adds no endpoint). | n/a: usage is held in memory only and nothing is stored. |
| `TUIG-RUNTIME-R012.1.3.1` | TUIG-RUNTIME-R012.1.3 (cli::arguments refuses a repeated --headless or a missing prompt and headless::tests reject unsupported combinations). | TUIG-RUNTIME-R012.1.3 (headless::start returns Missing task identifier when no submission or task id exists). | n/a: one headless process owns one task observation and shares no local state. | TUIG-RUNTIME-R002.1.5 (a failed read leaves the remote task untouched and no cancel is sent). | TUIG-RUNTIME-R012.1.3 (an unknown submission outcome is not replayed, and observation uses refresh_task on the bound task). | TUIG-RUNTIME-R012.1.4 (observe stops after four hours with the message that no remote task was canceled). | TUIG-RUNTIME-R012.1 (input-required and auth-required states fail closed and no approval is sent). | n/a: the command line is parsed fresh on each run and no stored schema exists. |
| `TUIG-RUNTIME-R013.1` | TUIG-RUNTIME-R012 (context_text drops control characters and cuts the context at 4096 bytes). | TUIG-RUNTIME-R012 (without AGENT_WORKSTREAM, an endpoint or a credential, run_local builds no client and attach is skipped). | n/a: one session owns one random session id and shares no workstream state. | TUIG-RUNTIME-R012 (workstream_close writes the checkpoint first and a failed checkpoint skips detach with a notice). | n/a: the exit checkpoint uses one session id and the client does not replay it. | TUIG-RUNTIME-R012 (a refused attach shows a notice and the session still starts). | TUIG-RUNTIME-R012 (invoke_operation returns Denied for an unauthenticated caller, and the notice names the refusal). | n/a: the client holds only a session id in memory and stores nothing. |
| `TUIG-RUNTIME-R013.2` | TUIG-RUNTIME-R013.1 (the gateway context passes through context_text before the screen shows it). | TUIG-RUNTIME-R011.12 (the PTY harness and the controlled gateway fixture must exist, and the test is not written yet). | n/a: the PTY case owns its temporary directory and gateway, so no other run shares them. | TUIG-RUNTIME-R013.1 (exit sends the checkpoint before detach, and the case asserts both calls). | n/a: the case runs once per fresh PTY and gateway. | n/a: the case bounds its waits with the PTY harness helpers of R011.12. | TUIG-RUNTIME-R013.1 (the gateway fixture checks the caller credential on attach). | n/a: the case uses a temporary fixture and holds no stored schema. |
| `TUIG-RUNTIME-R017` | n/a: the row is one static table and takes no runtime input. | n/a: the pipelines census gate lives in another repository and the row only declares the table it reads. | n/a: the census only reads pyproject.toml and shares no state. | n/a: the table either parses or the gate exits 2, so no partial census runs. | n/a: re-running the census on the same tree gives the same verdict. | n/a: the census reads one source tree and sets no limit of its own. | n/a: the census reads tracked files and serves no method. | TUIG-RUNTIME-R017 (the mode field moves from staged to blocking when the last state-machine row is verified). |
| `TUIG-RUNTIME-R018` | TUIG-RUNTIME-R018 (WorldCommandError names UnknownQuery, MissingArgument, MalformedNumber, OutOfRange and InvertedWindow for bad drafts). | TUIG-RUNTIME-R020 (the session needs the existing client, and parsing itself touches no network). | n/a: parse_command is a pure function of the draft text and shares no state. | n/a: parsing returns one command or one error and sends nothing. | n/a: parsing a draft twice gives the same command. | TUIG-RUNTIME-R018 (limit must lie in 1..512 and radius in 0..20000 km, and add_limit refuses others). | TUIG-RUNTIME-R020 (authorization stays with the served operation, and the door only checks syntax). | n/a: the payload is rebuilt from the draft each time and nothing is stored. |
| `TUIG-RUNTIME-R019` | TUIG-RUNTIME-R019 (render returns a named line for a non-object or an unknown envelope instead of inventing rows). | TUIG-RUNTIME-R018 (render consumes the envelope that the parsed world operation returned). | n/a: render is a pure function of one envelope. | n/a: render returns one string and a missing field becomes a marker such as unpositioned or untimed. | n/a: rendering the same envelope twice gives the same text. | TUIG-RUNTIME-R018 (the served limit bounds the item count, and the truncated flag adds a narrowing line). | n/a: render adds no authorization and prints only fields that the served answer carried. | n/a: the view keeps no stored schema. |
| `TUIG-RUNTIME-R020` | TUIG-RUNTIME-R018 (a draft that WorldCommandError refuses sets the status line and never becomes a submitted task). | TUIG-RUNTIME-R019 (spawn_world calls world_view::render on the served value). | n/a: spawn_world aborts the previous read request before it starts a new one. | n/a: the read returns the whole rendered text or OPERATION_REFUSED. | n/a: each draft makes one read and the session does not retry it. | TUIG-RUNTIME-R012 (the session read request uses the client submission timeout). | TUIG-RUNTIME-R018 (an unadvertised or denied operation comes back as OPERATION_REFUSED). | n/a: the session holds no stored schema for world reads. |
| `TUIG-RUNTIME-R015.59` | TUIG-RUNTIME-R015.59 (mkdocs build --strict fails on a broken link or a nav entry for a missing page). | TUIG-RUNTIME-R005 (the strict build needs docs/start.md and the other layout pages). | n/a: each CI job builds the documentation in its own checkout and shares no state. | n/a: the strict build is one command and any warning fails the whole job. | n/a: the build rewrites nothing outside its own output so a rerun gives the same verdict. | n/a: the job has its own ten minute timeout in ci.yml and no per-link limit exists. | n/a: the documentation build reads public files and serves no method. | TUIG-RUNTIME-R015.59 (mkdocs build --strict fails the docs-strict job on a broken documentation link). |
| `TUIG-RUNTIME-R015.60` | TUIG-RUNTIME-R015.23 (a module that fits no responsibility group in lib.rs is reported as unresolved). | n/a: the scan reads tracked Rust source only and needs no running service. | n/a: the scan is a pure read of source files with no shared state. | n/a: the scan records every violation in one pass and writes nothing. | n/a: the scan is read-only so a rerun on the same tree gives the same list. | n/a: the scan holds no network or time bound beyond the pytest timeout of 60 seconds. | n/a: the scan serves no method and reads only local source files. | TUIG-RUNTIME-R015.22 (moving a module between the library and the binary changes the seam the scan checks). |
| `TUIG-RUNTIME-R015.61` | TUIG-RUNTIME-R015.26 (a test that binds an unknown contract identifier fails the reconciliation test). | n/a: the test reads requirements.md, the native sources and the Python tests from the checkout only. | n/a: the test reads the tree and keeps no shared state. | n/a: the test reports every unreconciled identifier in one run and writes nothing. | n/a: the test only reads files so a rerun gives the same verdict. | n/a: the test has no per-identifier limit. | n/a: the test reads local files and serves no method. | n/a: the test reads the current tree and migrates no data. |
| `TUIG-RUNTIME-R015.62` | TUIG-RUNTIME-R015.48 (a format or lint failure in any file fails the hook and the push). | TUIG-RUNTIME-R015.29 (a hook repository whose pinned revision cannot be fetched stops the run). | n/a: pre-commit runs hooks in one process per stage and a second push waits for no lock. | n/a: one failing hook fails the whole stage and no hook result is averaged. | n/a: hooks only check or format files and a rerun reaches the same state. | n/a: the pytest hook sets timeout 60 seconds per test and the push gate adds no other limit. | n/a: the hooks read the working tree and serve no method. | TUIG-RUNTIME-R015.29.2 (two spec hooks still use rev main in .pre-commit-config.yaml so a pipelines change alters the run). |
| `TUIG-RUNTIME-R015.63` | TUIG-RUNTIME-R015.9 (a case that skips, errors or fails makes the junit assertion fail). | TUIG-RUNTIME-R015.28 (the PTY step needs the debug tuig binary that the cargo build step produced). | n/a: each CI run builds and tests in its own workspace and shares no state. | n/a: any failed or cancelled needed job fails ci-required so no partial pass counts. | n/a: the suite only reads fixtures and a rerun reaches the same verdict. | n/a: the native-checks job carries a 60 minute timeout in ci.yml and no per-case limit exists. | n/a: the suite reads local fixtures and serves no method. | TUIG-RUNTIME-R015.31 (the locked cargo and uv commands fail when the lock files drift from the manifests). |
| `TUIG-RUNTIME-R015.64` | TUIG-RUNTIME-R015.31 (a mirror that differs fails the check). | TUIG-RUNTIME-R015.31 (the gate needs the published autoversioner package). | n/a: the check edits no file and holds no lock. | n/a: the check stops at the first malformed file and writes nothing. | n/a: the check is read-only so a rerun gives the same verdict. | n/a: the gate has no time limit beyond the push gate. | n/a: the gate reads local files and serves no method. | TUIG-RUNTIME-R015.32 (preserved historical reports stay outside the version mirrors so a bump never rewrites them). |
| `TUIG-RUNTIME-R015.65` | TUIG-RUNTIME-R015.40 (a test that asserts only a count and not the behavior fails the inventory). | n/a: the checks read tracked test files and need no service. | n/a: the checks only read files and share no state between workers. | n/a: the checks report every oversize file in one assertion message. | n/a: the checks only read files so a rerun gives the same verdict. | TUIG-RUNTIME-R015.34 (the line cap of 1200 per test file is the size limit). | n/a: the checks read local files and serve no method. | n/a: no stored data exists and the caps are constants in the test module. |
| `TUIG-RUNTIME-R015.66` | TUIG-RUNTIME-R015.41.2 (an undocumented variable read through env::var fails the inventory). | n/a: the test reads tracked source and documentation files only. | n/a: the test only reads files and shares no state. | n/a: the test reports every missing name in the failure message. | n/a: the test only reads files so a rerun gives the same verdict. | n/a: the test holds no limit beyond the pytest timeout of 60 seconds. | TUIG-RUNTIME-R015.43 (the example file must hold no credential value). | TUIG-RUNTIME-R015.42.1 (an unknown AGENT_THEME value falls back to the first theme and the documentation says so). |
| `TUIG-RUNTIME-R015.67` | TUIG-RUNTIME-R015.68 (a dropped or duplicated domain entry fails acceptance). | n/a: the test reads test-spec.md and ci.yml from the tracked tree. | n/a: the test only reads files and shares no state. | n/a: one missing domain fails the whole acceptance and no average is taken. | n/a: the test only reads files so a rerun gives the same verdict. | n/a: the test holds no limit beyond the pytest timeout of 60 seconds. | n/a: the test reads local files and serves no method. | TUIG-RUNTIME-R015.69 (the finding inventory needs thirty stable identifiers that survive a rewrite of test-spec.md). |
| `TUIG-RUNTIME-R015.68` | TUIG-RUNTIME-R015.67 (a bare grade or an omitted domain entry fails the receipt check). | n/a: the test reads test-spec.md from the tracked tree. | n/a: the test only reads files and shares no state. | n/a: the test checks all entries in one pass and writes nothing. | n/a: the test only reads files so a rerun gives the same verdict. | n/a: the test holds no limit beyond the pytest timeout of 60 seconds. | n/a: the test reads local files and serves no method. | n/a: the matrix is a markdown table with no stored schema or version. |
| `TUIG-RUNTIME-R015.69` | TUIG-RUNTIME-R015.67 (an open item, an empty evidence cell or a duplicate identifier fails the reconciliation). | n/a: the test reads test-spec.md and test_historical_analysis.py from the tracked tree. | n/a: the test only reads files and shares no state. | n/a: the test checks all thirty rows in one pass and writes nothing. | n/a: the test only reads files so a rerun gives the same verdict. | n/a: the test holds no limit beyond the pytest timeout of 60 seconds. | n/a: the test reads local files and serves no method. | TUIG-RUNTIME-R015.32 (the frozen historical analysis stays byte-preserved so identifiers keep their meaning). |
| `TUIG-RUNTIME-R015.70` | TUIG-RUNTIME-R002.1.4 (AGENT_TASK_ID selects the task and an invalid identifier stops before any request). | n/a: the test skips unless TUI_NATIVE_TEST_BINARY names a built executable and a fixture server it starts itself. | n/a: each run starts its own fixture server on its own port. | n/a: the observer either prints the completed task or exits with one refusal message. | n/a: the observer only reads a task so a rerun gives the same output. | n/a: the helper subprocess call sets a 30 second timeout for the help run. | TUIG-RUNTIME-R002.1.3.3 (the fixture runs without a bearer through the explicit loopback mode). | TUIG-RUNTIME-R007 (the wheel qualification proves the same binary ships in the installed package). |
| `TUIG-RUNTIME-R015.71` | TUIG-RUNTIME-R002.1.4 (the observer rejects a malformed task identifier before it sends a request). | TUIG-RUNTIME-R015.70 (the test needs the installed binary and the same fixture server helpers). | n/a: each observer run uses its own fixture server and process. | n/a: the denied read stops with no task output so no partial snapshot is shown. | TUIG-RUNTIME-R002.1.3.2.1 (a 401 is refused and never retried while 502 to 504 reads retry up to three times). | TUIG-RUNTIME-R002.1.3.2.1 (the read recovery loop stops after twelve seconds). | TUIG-RUNTIME-R002.1.2 (a refused read never prints task data and an empty read prints the snapshot). | n/a: the test holds no stored data and only compares two process outputs. |
| `TUIG-RUNTIME-R012.3.2.1` | TUIG-RUNTIME-R012.3.2.1 (validate_context_id rejects any value except a2a-context- plus 64 lowercase hex digits and cli::continuation rejects repeated flags and AGENT_TASK_ID). | TUIG-RUNTIME-R012.3.2.1 (require_extension fails when the Agent Card lacks the completed-text-history extension and no message is sent). | n/a: one process sends one message with a fresh random message identifier and shares no state. | TUIG-RUNTIME-R012.3.2.1 (a missing activation echo or a changed context returns the submission unknown notice). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (an unknown outcome is never resent and each turn uses a new idempotency key). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (the submit request uses the configured submission timeout). | TUIG-RUNTIME-R002.1.3.1 (submit_task requires a caller credential unless the explicit loopback mode is set). | TUIG-RUNTIME-R012.3.2.2 (the extension URI is versioned v1 and history resume stays open for a later release). |
| `TUIG-RUNTIME-R012.3.2.2` | TUIG-RUNTIME-R012.3.2.1 (the planned selector must pass only canonical context identifiers to TaskSubmission::continuing). | TUIG-RUNTIME-R012.3.2.1 (without the history extension the client refuses to continue and sends no turn). | n/a: no selector exists in native/tuig/src yet and the planned test is a single served journey. | TUIG-RUNTIME-R012.3.1 (missing or incomplete durable history must refuse and never start a fresh context). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (a lost send is reported unknown and never resent). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (the planned journey inherits the submission timeout). | TUIG-RUNTIME-R012.3.1 (a foreign context must be refused through the caller task list scope). | TUIG-RUNTIME-R012.3.2.1 (the pinned release advertises no history extension so the test asserts the honest refusal). |
| `TUIG-RUNTIME-R002.1.3.2.2.2.1` | TUIG-RUNTIME-R002.1.3.2.2.2.1 (TaskOutput::from_task refuses more than 32 artifacts or parts, a non-text part or text past 256 KiB). | TUIG-RUNTIME-R002.1.3.2.2.2.1 (a missing or empty artifact list shows Reply: unavailable). | n/a: from_task is a pure function over one parsed snapshot with no shared state. | TUIG-RUNTIME-R002.1.3.2.2.2.1 (one malformed part fails the whole snapshot parse and the old reply is cleared). | TUIG-RUNTIME-R002.1.3.2.1 (a failed read retries within the recovery bound and the reply is rebuilt from the new snapshot). | TUIG-RUNTIME-R002.1.3.2.2.2.1 (the reply is bounded to 256 KiB of text and the response to one MiB). | TUIG-RUNTIME-R002.1.2 (the snapshot parse validates the task correlation so a foreign task shows no reply). | n/a: the reply is rebuilt from each read and nothing is stored. |
| `TUIG-RUNTIME-R008.2.3.2.2.3` | TUIG-RUNTIME-R008.2.3.2.2.3 (Viewport::handle returns false for other keys and an empty viewport keeps offset zero). | n/a: Viewport is a plain struct inside the terminal and needs no service. | n/a: key events run one at a time on the single event loop. | n/a: the offset is one number so a key press changes it fully or not at all. | TUIG-RUNTIME-R008.2.3.2.2.2.2.1 (a repeated Up or Down key moves one more row each time). | n/a: the viewport holds no time or size limit beyond the u16 row maximum. | n/a: the viewport only changes local screen offset and reads no protected data. | n/a: the requested row lives in memory only and nothing is stored. |
| `TUIG-RUNTIME-R012.6.1` | TUIG-RUNTIME-R012.6.1 (decode_counts refuses unknown keys, negative or fractional values and counts above 9007199254740991). | TUIG-RUNTIME-R002.1.1 (a task without a run identifier gives Turn usage unavailable). | n/a: TurnUsage::from_task is a pure function over one snapshot. | TUIG-RUNTIME-R002.1.3.2.2.2.1 (an invalid receipt shows unavailable usage and the valid reply still shows). | TUIG-RUNTIME-R002.1.3.2.1 (each read rebuilds usage so a read without a receipt clears the old counters). | n/a: counters are bounded by the 2^53-1 maximum and nothing else limits them. | TUIG-RUNTIME-R002.1.1 (a receipt for a different task, context or run is shown as unavailable). | TUIG-RUNTIME-R012.6.2 (session totals and cost stay separate and the status text prints them as unavailable). |
| `TUIG-RUNTIME-R002.1.3.2.2.2.2` | TUIG-RUNTIME-R002.1.3.2.2.2.2 (submission_timeout rejects empty, signed, decimal and non-digit text and values outside 1 to 900). | n/a: the default of 300 seconds needs no outside setting. | n/a: each submission reads its own client field and shares no state. | TUIG-RUNTIME-R002.1.3.2.2.2.2 (a timed-out or interrupted send returns the submission unknown notice). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (the send is never replayed and the Idempotency-Key header carries the message identifier). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (the submit request timeout replaces the ten second read timeout of the shared client). | TUIG-RUNTIME-R002.1.3.1 (submit_task still requires a caller credential before it sends). | n/a: the variable is read at each start and nothing is stored. |
| `TUIG-RUNTIME-R002.1.3.2.2.2.3` | TUIG-RUNTIME-R002.1.3.2.2.2.3 (committed_event_reads accepts only true or false and refuses any other text). | TUIG-RUNTIME-R002.1.3.2.2.3 (an omitted committed event leaves that evidence unavailable while permitted artifacts show). | n/a: each read builds its own request and shares no state. | TUIG-RUNTIME-R002.1.3.2.2.3 (a refused enrichment stops the read with no downgrade to a plain read). | TUIG-RUNTIME-R002.1.3.2.1 (only 502 to 504 and transport errors retry and a refusal is never retried). | TUIG-RUNTIME-R002.1.3.2.1 (the read recovery loop stops after twelve seconds). | TUIG-RUNTIME-R002.1.2 (the opt-in grants no authority and the same bearer credential applies). | n/a: the default is false and the variable is read at each start. |
| `TUIG-RUNTIME-R002.1.3.2.2.2.4` | TUIG-RUNTIME-R002.1.3.2.2.1 (TaskStreamDecoder refuses lines over 16 KiB, events over 256 KiB, invalid UTF-8 and invalid cursors). | n/a: the pinned release advertises no streaming so the planned test asserts the unary-only state and keeps the unary transport. | n/a: no stream reader is wired into the event loop yet and TaskStreamDecoder serves no concurrent consumer. | TUIG-RUNTIME-R002.1.3.2.2.1 (a truncated stream returns the Truncated error and nothing is shown as complete). | TUIG-RUNTIME-R002.1.3.2.1 (task reads retry only on 502 to 504 and transport errors with bounded delays). | TUIG-RUNTIME-R002.1.3.2.1 (the read recovery loop stops after three attempts or twelve seconds). | TUIG-RUNTIME-R002.1.1 (a stream event for another task, context or run fails the Correlation check). | n/a: prior transports stay in place until an accepted cutover and nothing is migrated. |
| `TUIG-RUNTIME-R008.2.3.2.2.4` | TUIG-RUNTIME-R008.2.3.2.2.3 (the viewport clamps arrow input at both ends during the journey). | n/a: the served tests skip unless TUI_NATIVE_TEST_BINARY and the live sandbox are present. | n/a: each journey owns its own pseudo terminal and sandbox. | n/a: the journey asserts the whole screen and one failed check fails the test. | n/a: the journey only reads a completed task so a rerun gives the same screen. | n/a: the journey has no stated time limit and the release performance receipts remain outstanding. | n/a: the journey reads one task with the sandbox credential and serves no method of its own. | TUIG-RUNTIME-R008.2.3.2.2.2.2.2.2 (the compiled PTY case already covers no-color and keyboard parity locally). |
| `TUIG-RUNTIME-R012.6.2` | TUIG-RUNTIME-R012.4.3 (usage() prints unavailable for any total that is missing or not a number and a measured zero prints as zero). | TUIG-RUNTIME-R012.4.3 (invoke_operation refuses an operation the advertised registry does not list and the notice says Arbora does not serve it). | n/a: each /usage call reads the registry and one operation and shares no state. | TUIG-RUNTIME-R012.4.3 (a refused usage.read still prints the turn block with session tokens and cost unavailable). | n/a: usage.read is a read operation so repeating /usage cannot change any state. | TUIG-RUNTIME-R012.4.3 (a timed-out read shows that Arbora did not answer in time). | TUIG-RUNTIME-R012.4.3 (a caller without a credential or a denied read shows that Arbora refused this caller). | n/a: the totals are read live and nothing is stored. |
| `TUIG-RUNTIME-R012.1.1` | TUIG-RUNTIME-R012.1.3.1 (cli::arguments refuses --headless without a prompt or observed task and TaskSubmission::new refuses an empty prompt). | TUIG-RUNTIME-R002.1.3.1 (submit_task needs a caller credential unless the explicit loopback mode is set). | n/a: one headless process polls its own task and shares no state. | TUIG-RUNTIME-R012.1.1 (input-required, auth-required and a wrong context stop with a message and the polling never submits again). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (a lost submission response is unknown and never replayed). | TUIG-RUNTIME-R012.1.1 (observation times out after four hours and cancels no remote task). | TUIG-RUNTIME-R002.1.5 (remote cancellation uses the returned task identifier through cancel_task in the coding session). | n/a: the headless run stores nothing between starts. |
| `TUIG-RUNTIME-R012.1.2` | TUIG-RUNTIME-R012.1.1 (the retained polling path still rejects wrong-context and malformed task snapshots). | n/a: the pinned release advertises no streaming so the planned test asserts the unary-only state and fails when a release serves streams. | n/a: no stream reader runs beside the poller yet. | TUIG-RUNTIME-R002.1.3.2.2.2.4 (a dropped stream must never silently restart or duplicate a turn). | TUIG-RUNTIME-R012.1.1 (polling never submits a second message). | TUIG-RUNTIME-R012.1.1 (observation is bounded to four hours). | TUIG-RUNTIME-R002.1.5 (cancellation addresses only the accepted task and acknowledges only a canceled state). | n/a: a crashed active turn is never resumed and nothing is stored. |
| `TUIG-RUNTIME-R002.1.3.3` | TUIG-RUNTIME-R002.1.3.3 (AuthMode::parse accepts only bearer or none and with_trust refuses a bearer in none mode). | n/a: the mode needs only a local loopback endpoint. | n/a: each client holds its own transport settings and shares no state. | n/a: an endpoint or credential refusal stops client construction before any request. | TUIG-RUNTIME-R002.1.3.2.1 (the transport sets retry never and redirect none so a refusal is not repeated). | TUIG-RUNTIME-R002.1.3.2.1 (the shared transport keeps its ten second timeout). | TUIG-RUNTIME-R002.11 (host logs still need an authenticated client so anonymous mode grants no host log authority). | TUIG-RUNTIME-R001.2 (bearer stays the default and a remote endpoint still needs TLS and a credential). |
| `TUIG-RUNTIME-R008.2.3.2.2.1` | TUIG-RUNTIME-R002.1.1 (PublicDetailsView::task_updated drops folds and records when the task, context or run binding changes). | TUIG-RUNTIME-R010.8 (without a validated run binding the view shows summary and trace unavailable). | n/a: the view mutates only inside the single event loop and a toggle aborts its own pending read. | TUIG-RUNTIME-R010.8 (a denied or wrong-run page aborts the read and pauses it until the binding is validated again). | TUIG-RUNTIME-R010.8 (a failed read schedules a new read after one second). | TUIG-RUNTIME-R010.8 (retained events are capped by count and by bytes). | TUIG-RUNTIME-R002.1.1 (an event for another owner or context clears the protected values). | n/a: folds live in memory and nothing is stored. |
| `TUIG-RUNTIME-R008.2.3.2.2.2.2.1` | TUIG-RUNTIME-R008.2.3.2.2.2.2.1 (accepts_key_event drops release events, modified repeats and repeated action keys). | n/a: the key filter is a pure function of one event. | n/a: key events run one at a time on the single event loop. | n/a: one key event changes the offset fully or not at all. | n/a: a held key repeats by design and each repeat moves one more row or page. | n/a: the offset is clamped to the measured row maximum and no time limit applies. | n/a: the filter changes only local screen offset and reads no protected data. | n/a: key handling holds no stored data. |
| `TUIG-RUNTIME-R008.2.3.2.2.2.2.2.1` | TUIG-RUNTIME-R008.2.3.2.2.2.2.2.1 (Viewport::mouse ignores modified events and every kind except wheel up and wheel down). | n/a: the router reads views already held in memory. | n/a: route_mouse runs on the single event loop and one view takes each event. | n/a: one wheel event changes one viewport offset fully or not at all. | n/a: scrolling changes only a local offset so repeating it is harmless. | n/a: the offset is clamped to the measured row maximum. | TUIG-RUNTIME-R008.2.3.2.2.1 (the public details view takes the wheel only when it is the visible view and it keeps fold state). | n/a: wheel handling holds no stored data. |
| `TUIG-RUNTIME-R008.2.3.2.2.2.2.2.2` | TUIG-RUNTIME-R008.2.3.2.2.2.2.1 (the confirmation takes only y, n and Escape and other keys are not accepted as confirmation). | n/a: the case skips unless TUI_NATIVE_TEST_BINARY names a compiled executable. | n/a: each PTY case owns its terminal and its fixture server. | n/a: the case asserts the whole journey and one failed check fails it. | n/a: the case only drives keys against a fixture so a rerun gives the same screen. | n/a: a window narrower than 34 columns or shorter than 5 rows shows a resize notice and the dialog cannot confirm. | n/a: the dialog only confirms a cancel the caller already started and adds no method. | n/a: the case stores nothing and F6 theme choice is not persisted. |
| `TUIG-RUNTIME-R012.3.1.1` | TUIG-RUNTIME-R012.3.1 (valid_cursor refuses a blank cursor, one over 1024 characters or one with control characters before any request). | n/a: the view holds its own client handle and history needs no other service. | TUIG-RUNTIME-R012.3.1.1 (begin_read ignores navigation while a read is pending and a close bumps the generation so a late completion is dropped). | TUIG-RUNTIME-R012.3.1.1 (a refused read clears the rows and keeps the navigation path for a retry). | TUIG-RUNTIME-R012.3.1.1 (P, N and R may be pressed again after a refusal and a repeated cursor on the path is not followed). | TUIG-RUNTIME-R012.3.1 (each page request asks for at most 50 tasks and keeps at most 100 entries). | TUIG-RUNTIME-R012.3.1 (tasks/list returns only the caller tasks and a refusal clears the page). | n/a: only the cursor path lives in memory and nothing is stored. |
| `TUIG-RUNTIME-R010.10` | TUIG-RUNTIME-R010.10 (InspectorSearch::char_ok refuses control characters and a query past 128 characters and Enter is ignored with no match). | n/a: search reads text the inspector already holds and needs no service. | n/a: key events run one at a time on the single event loop. | n/a: matches are recomputed from the current text at each draw so a stale selection is clamped. | n/a: search is local and repeating a key only moves the selection. | TUIG-RUNTIME-R010.10 (the query is bounded to 128 characters). | n/a: search sends no request and only filters text the caller may already see. | n/a: search state lives in memory and is cleared when the inspector closes or the graph mode toggles. |
| `TUIG-RUNTIME-R016` | TUIG-RUNTIME-R016 (the script stops with a parser error when the source revision is not forty lowercase hex digits). | TUIG-RUNTIME-R016 (the script needs an explicit binary path and serves its own fixture server for every read). | n/a: the script runs once in one process with its own fixture server. | n/a: the script writes assets only after it captured every screen. | n/a: the script rewrites the same assets so a rerun gives the same files. | n/a: the script sets its own wait bounds and the pytest run has a 60 second timeout. | TUIG-RUNTIME-R016 (the fixture server answers only fixture routes and the test checks that no credential is sent). | TUIG-RUNTIME-R016 (the manifest records fixture digests so a changed fixture fails the freshness test). |
| `TUIG-RUNTIME-R010.11` | TUIG-RUNTIME-R010.11 (ExecutionGraph::decode refuses extra or missing fields, another schema version, more than 64 nodes, more than 2016 edges and cycles). | TUIG-RUNTIME-R010.8 (get_execution_graph needs the advertised registry to list runs.execution_graph). | TUIG-RUNTIME-R010.9 (the inspector drops a graph reply whose generation or binding changed during the read). | TUIG-RUNTIME-R010.11 (a denied, wrong-digest or malformed graph shows unavailable and never falls back to another read). | TUIG-RUNTIME-R010.9 (a refresh rereads the graph and replaces the old snapshot). | TUIG-RUNTIME-R010.8 (the read stops after the shared transport timeout and covers at most 1000 events). | TUIG-RUNTIME-R010.8 (a graph for another run or task is refused as wrong run and protected values are cleared). | TUIG-RUNTIME-R010.11 (only schema arbora-execution-graph-v1 is decoded and the planned per-run cursor projections need a separate negotiation). |
| `TUIG-RUNTIME-R010.13` | TUIG-RUNTIME-R010.11 (the decoder today refuses a snapshot with can_read_transcript set so only flat step data shows). | TUIG-RUNTIME-R010.11 (records need a decoded graph and the text view prints Transcript unavailable without one). | TUIG-RUNTIME-R008.2.3.2.2.1 (fold state resets when the task, context or run binding changes). | TUIG-RUNTIME-R008.2.3.2.2.1 (a denied page pauses the read and clears protected content). | TUIG-RUNTIME-R010.8 (a late or duplicate event read is applied once and replay decoding keeps its cursor). | TUIG-RUNTIME-R008.2.3.2.2.1 (retained events are capped by count and by bytes). | TUIG-RUNTIME-R010.11 (revoked access clears records and private reasoning never renders). | TUIG-RUNTIME-R010.11 (replay-v1 decoding stays unchanged and new projections are negotiated separately). |
| `TUIG-RUNTIME-R010.14` | TUIG-RUNTIME-R010.11 (the client refuses a malformed graph so a fabricated tree cannot count as proof). | n/a: the pinned release serves no nested producer so the test asserts the unavailable state until one exists. | n/a: each journey owns its pseudo terminal and sandbox. | n/a: the journey asserts every recorded edge and one failed check fails it. | n/a: the journey only reads a graph so a rerun gives the same evidence. | n/a: the journey has no stated time limit and reconnect timing needs the released producer. | TUIG-RUNTIME-R010.13 (denial must clear protected content in the served journey). | n/a: existing inspector, presentation and transport acceptance stay open and nothing migrates. |
| `TUIG-RUNTIME-R012.7` | TUIG-RUNTIME-R012.7 (the action must stay disabled without can_message_active and the decoder today refuses snapshots that set it). | TUIG-RUNTIME-R010.11 (the action needs a decoded graph with a selected node). | TUIG-RUNTIME-R012.7 (a second send while one is pending must not start another message). | TUIG-RUNTIME-R012.7 (a lost response shows unknown and the message is not resent). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (each send uses one idempotency key and an unknown outcome is never replayed). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (the send uses the submission timeout). | TUIG-RUNTIME-R012.7 (an expired or foreign target binding must be refused and root and sibling nodes stay unchanged). | TUIG-RUNTIME-R010.11 (the current text view prints Message active child unavailable until the planned control replaces it). |
| `TUIG-RUNTIME-R012.8` | TUIG-RUNTIME-R012.8 (the action must stay hidden without can_continue_completed and the decoder today refuses snapshots that set it). | TUIG-RUNTIME-R012.3.2.1 (continuation needs the completed-text-history extension on the Agent Card). | n/a: the planned action runs one continuation at a time on the single event loop. | TUIG-RUNTIME-R012.3.2.1 (a missing or changed returned context makes the outcome unknown and no fresh agent is started). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (an unknown outcome is never resent). | TUIG-RUNTIME-R002.1.3.2.2.2.2 (the continuation uses the submission timeout). | TUIG-RUNTIME-R012.8 (an unsupported or unauthorized continuation must be refused and the completed execution stays unchanged). | TUIG-RUNTIME-R010.11 (the current text view prints Continue completed child unavailable until the planned control replaces it). |
| `TUIG-RUNTIME-R012.9` | TUIG-RUNTIME-R012.7 (the composer must refuse a target without an exact owner-issued binding). | n/a: the pinned release serves no nested producer so the test asserts the unavailable state until one exists. | TUIG-RUNTIME-R012.9 (capabilities are revalidated after a selection, lifecycle, owner or connection change so a race cannot reuse an old target). | TUIG-RUNTIME-R012.7 (a lost response shows unknown and never resends). | TUIG-RUNTIME-R002.1.5 (cancellation acknowledges only a canceled state and is not repeated). | n/a: the journey has no stated time limit and race timing needs the released producer. | TUIG-RUNTIME-R012.9 (cancellation addresses only the producer-authorized target). | n/a: the journey reads and writes through the existing client and nothing migrates. |
| `TUIG-RUNTIME-R008.3.1` | TUIG-RUNTIME-R008.3.1 (ThemeSelection::new maps an unknown theme name to the first theme and a nonempty NO_COLOR gives a reset style). | n/a: the palette is a constant table inside the binary. | n/a: theme selection runs on the single event loop. | n/a: one F6 press changes one index fully or not at all. | n/a: pressing F6 again only moves to the next theme. | n/a: the theme table holds five fixed entries and no time limit applies. | n/a: the theme choice is local colors and reads no protected data. | TUIG-RUNTIME-R008.2.3.2.1 (canopy is appended after the four baseline palettes so existing choices keep their position). |
| `TUIG-RUNTIME-R008.5` | TUIG-RUNTIME-R008.5 (a role with no dark hex value in the payload makes the generator refuse to render). | TUIG-RUNTIME-R008.5 (a tarball whose bytes drift from the pinned integrity raises before parsing). | n/a: the generator writes one file in one process. | n/a: the render is deterministic and a repeated run leaves no diff. | n/a: re-running the check re-renders the whole module and compares once. | TUIG-RUNTIME-R008.5 (the download carries a 30-second timeout and the pinned package is one small tarball). | n/a: the download reads the public npm registry and carries no credential. | n/a: no stored data; the pin lives in scripts/arbora-design-tokens.lock.json and the module regenerates from it. |
| `TUIG-RUNTIME-R008.5.1` | TUIG-RUNTIME-R008.5.1 (the scan refuses a generated module that carries no constants: with no values to scan it fails naming the module). | n/a: the scan reads source files in one process and keeps no state. | n/a: the scan is a pure read-only scan and runs in one thread. | n/a: one file's literals never suppress another's; every offender is reported. | n/a: the scan is deterministic; a rerun returns the same result. | n/a: the scan reads local files only and finishes well inside the test timeout. | n/a: the scan reads no credential and serves nothing. | n/a: a new panel file joins the scan automatically; no stored state migrates. |
| `TUIG-RUNTIME-R008.6` | n/a: the width comes from the test backend's area; every width maps to one render pass. | n/a: the views are the registered drawables the test constructs itself. | n/a: rendering runs on the test thread only. | n/a: each width is an independent draw; a failure names that width. | n/a: applying the draws twice is idempotent. | n/a: the buffer draws are synchronous and bounded. | n/a: the views hold no served data and check no credential. | n/a: no stored state; the draws are functions of the current area. |
| `TUIG-RUNTIME-R022` | TUIG-RUNTIME-R022 (an item whose gap does not fit the schema shows without a notice and stays in the list) | TUIG-RUNTIME-R022 (a producer without the field gives a list without notices) | TUIG-RUNTIME-R022 (the next read replaces the notice) | n/a: the row writes nothing | n/a: a read is repeated as the list is | n/a: the list read owns the time limit | TUIG-RUNTIME-R022 (a request of somebody else shows no params and no decision) | n/a: the client stores nothing |
| `TUIG-RUNTIME-R023` | TUIG-RUNTIME-R023 (no answer is selected in advance and an empty answer is not sent) | TUIG-RUNTIME-R023 (a producer without the operation shows no question) | TUIG-RUNTIME-R023 (a second answer elsewhere ends the question with IDENTITY_OWNER_CHOICE_ANSWERED) | TUIG-RUNTIME-R023 (a cancelled second factor sends nothing) | TUIG-RUNTIME-R023 (one idempotency key for each answer until it resolves) | n/a: the shared client owns the time limit | TUIG-RUNTIME-R023 (a caller who may not read the question sees nothing) | n/a: the client stores nothing |
| `TUIG-RUNTIME-R024` | n/a: the row takes no input | TUIG-RUNTIME-R024 (a producer without the operation shows no notice) | TUIG-RUNTIME-R024 (the next sign-in reads again) | n/a: the row writes nothing | n/a: one read at each sign-in | n/a: the shared client owns the time limit | TUIG-RUNTIME-R024 (a refused read shows nothing and blocks nothing) | n/a: the client stores nothing |
| `TUIG-RUNTIME-R012.2.3` | TUIG-RUNTIME-R012.2.3 (an answer that does not fit the schema shows the error state) | TUIG-RUNTIME-R012.2.3 (a door that does not answer keeps the last choice and says so) | n/a: one person chooses | TUIG-RUNTIME-R012.2.3 (a cut request is repeated with the same key) | TUIG-RUNTIME-R012.2.3 (the same choice sends the same wish) | TUIG-RUNTIME-R012.2.3 (the list comes in pages) | TUIG-RUNTIME-R012.2.3 (a value that the person may not use shows the refusal) | TUIG-RUNTIME-R012.2.3 (an unknown form of control offers free choice only) |
| `TUIG-RUNTIME-R025` | `TUIG-RUNTIME-R025` (a value that does not fit the schema shows the request without the sentence and keeps it in the list) | `TUIG-RUNTIME-R025` (a producer without the fields gives the question without the sentence) | n/a: the next read replaces the question | n/a: the row writes nothing | n/a: a read is repeated as the list is | n/a: the list read owns the time limit | n/a: the row adds no decision and no permission | n/a: the client stores nothing |
| `TUIG-RUNTIME-R026` | n/a: the row reads no free text. | TUIG-RUNTIME-R026 (an arbora that does not answer, planned). | n/a: one screen acts at a time. | n/a: one press is one served call. | n/a: a second press changes nothing. | n/a: the row sets no time limit. | TUIG-RUNTIME-R026 (somebody else sees nothing and changes nothing, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R026.1` | TUIG-RUNTIME-R026.1 (the_mode_is_shown_accepted_once_and_ended). | n/a: `TUIG-RUNTIME-R026` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R027` | n/a: the row reads no free text. | TUIG-RUNTIME-R027 (an arbora that does not answer, planned). | n/a: one screen acts at a time. | n/a: one press is one served call. | n/a: a second press changes nothing. | n/a: the row sets no time limit. | TUIG-RUNTIME-R027 (somebody else sees nothing and changes nothing, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R028` | TUIG-RUNTIME-R028 (a skill whose name differs from its folder, a long description or a private path fails the test). | n/a: the test reads one tracked file and takes no service input. | n/a: the test reads one file and holds no shared state. | n/a: a failed assertion names the broken field; nothing is half applied. | n/a: the test only reads, so a rerun gives the same result. | n/a: the test reads one small file and has no time limit. | n/a: the test needs no access and reads only tracked content. | n/a: the skill holds no stored data. |
| `TUIG-RUNTIME-R029` | TUIG-RUNTIME-R029 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R029 (an arbora that is not there shows its address and what helps, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R029 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R029 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R030` | TUIG-RUNTIME-R030 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R030 (a conversation that is gone shows that and leaves the list, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R030 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R030 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R030.1` | TUIG-RUNTIME-R030.1 (a_conversation_is_listed_loaded_taken_over_and_deleted). | n/a: `TUIG-RUNTIME-R030` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R031` | TUIG-RUNTIME-R031 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R031 (a question that was answered elsewhere closes and says so, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R031 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R031 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R032` | TUIG-RUNTIME-R032 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R032 (a renewal that is refused asks for a new sign-in and keeps the conversation, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R032 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R032 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R032.1` | TUIG-RUNTIME-R032.1 (a_local_secret_counts_only_when_nobody_else_can_read_it). | TUIG-RUNTIME-R032.1 (a_command_gets_no_credential). | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the row sets no time limit. | n/a: arbora decides what this person sees. | n/a: the row stores no format. |
| `TUIG-RUNTIME-R032.2` | n/a: the kept file is read as `TUIG-RUNTIME-R032` says. | TUIG-RUNTIME-R032.2 (an_address_that_refuses_or_is_silent_is_not_an_arbora_without_sign_in). | n/a: one process acts at a time. | n/a: the row sends nothing twice. | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R032.2 (work_without_a_window_sends_the_kept_sign_in_and_renews_it). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R033` | TUIG-RUNTIME-R033 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R033 (text that is no valid markup stands as it was written, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R033 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R033 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R033.1` | TUIG-RUNTIME-R033.1 (every_kind_of_text_is_drawn_as_what_it_is). | n/a: `TUIG-RUNTIME-R033` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R034` | TUIG-RUNTIME-R034 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R034 (a tab whose conversation can not open says why and can be closed, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R034 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R034 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R034.1` | TUIG-RUNTIME-R034.1 (tabs_open_move_close_and_show_who_waits). | n/a: `TUIG-RUNTIME-R034` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R035` | TUIG-RUNTIME-R035 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R035 (a terminal without the needed colours shows the last state, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R035 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R035 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R035.1` | TUIG-RUNTIME-R035.1 (nothing_moves_at_rest). | n/a: `TUIG-RUNTIME-R035` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R036` | TUIG-RUNTIME-R036 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R036 (a terminal that does not say its ground gets the dark palette, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R036 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R036 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R036.1` | TUIG-RUNTIME-R036.1 (every_role_is_readable_in_every_palette). | n/a: `TUIG-RUNTIME-R036` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R037` | TUIG-RUNTIME-R037 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R037 (without an answer of arbora the actions of the client and the files stay there, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R037 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R037 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R037.1` | TUIG-RUNTIME-R037.1 (every_action_has_a_key_and_stands_in_the_list). | n/a: `TUIG-RUNTIME-R037` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R038` | TUIG-RUNTIME-R038 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R038 (a model that is gone shows the refusal with the models that are there, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R038 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R038 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R038.1` | TUIG-RUNTIME-R038.1 (a_model_is_chosen_from_the_served_list). | n/a: `TUIG-RUNTIME-R038` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R039` | TUIG-RUNTIME-R039 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R039 (a refused change leaves the entry as it was and says why, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R039 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R039 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R040` | TUIG-RUNTIME-R040 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R040 (a plan that arbora refuses shows the refusal in place of a graph, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R040 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R040 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R040.1` | TUIG-RUNTIME-R040.1 (the_steps_of_a_plan_stand_with_their_state_while_it_runs). | n/a: `TUIG-RUNTIME-R040` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R041` | TUIG-RUNTIME-R041 (a malformed answer changes nothing, planned). | TUIG-RUNTIME-R041 (a bound that breaks fails the test with the measured number, planned). | n/a: one window acts at a time. | TUIG-RUNTIME-R041 (nothing is sent twice, planned). | n/a: a second try shows the same. | n/a: the row sets no time limit. | TUIG-RUNTIME-R041 (another person sees nothing of it, planned). | n/a: the row stores no format. |
| `TUIG-RUNTIME-R041.1` | TUIG-RUNTIME-R041.1 (a_key_shows_in_time_with_a_long_conversation). | n/a: `TUIG-RUNTIME-R041` states the failure of the service. | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the part sets no time limit. | n/a: arbora decides what this person sees. | n/a: the part stores no format. |
| `TUIG-RUNTIME-R042` | TUIG-RUNTIME-R042 (another_program_shows_a_conversation_and_answers_its_question). | TUIG-RUNTIME-R042 (the_window_ends_with_the_program_that_shows_it). | n/a: one window acts at a time. | n/a: the part sends nothing twice. | n/a: a second try shows the same. | n/a: the row sets no time limit. | n/a: arbora decides what this person sees. | n/a: the row stores no format. |
| `TUIG-RUNTIME-R043` | TUIG-RUNTIME-R043 (an unknown kind of field shows as text and can not be sent, planned) | TUIG-RUNTIME-R043 (an app that arbora cannot give shows the reason, planned) | TUIG-RUNTIME-R043 (the word of the person stays when both change a field, planned) | TUIG-RUNTIME-R043 (a form stays when sending fails, planned) | TUIG-RUNTIME-R043 (a second key press sends nothing, planned) | n/a: no limit of its own | TUIG-RUNTIME-R043 (control characters in a text of a connector are taken out, planned) | TUIG-RUNTIME-R043 (a newer version of the description names the update, planned) |
| `TUIG-RUNTIME-R043.1` | TUIG-RUNTIME-R043.1 (a broken address shows what is wrong with it, planned) | TUIG-RUNTIME-R043.1 (without arbora the window says so, planned) | n/a: a read | n/a: nothing is written | n/a: a read | n/a: no limit of its own | TUIG-RUNTIME-R043.1 (a foreign thing shows as not found, planned) | n/a: nothing is kept |
| `TUIG-RUNTIME-R044` | TUIG-RUNTIME-R044 (a_write_that_is_refused_says_why_and_changes_nothing; an arbora without the list answers 404 and the window says so). | TUIG-RUNTIME-R044 (a conversation removed elsewhere is read before a message and is never written into). | n/a: one window acts at a time, and arbora refuses a write over a changed record. | TUIG-RUNTIME-R044 (a lost answer to a message is named, looked for and not sent again). | TUIG-RUNTIME-R044 (a held write goes once more under the same key). | TUIG-RUNTIME-R044 (a running conversation is read every 4 seconds while its run works). | TUIG-RUNTIME-R044 (arbora lists only the conversations of the caller, and no request names an owner). | n/a: the terminal stores nothing. |
| `TUIG-RUNTIME-R045` | TUIG-RUNTIME-R045 (a refused answer or stop is said and changes nothing). | TUIG-RUNTIME-R045 (the answer is bound to the digest of what was shown). | TUIG-RUNTIME-R045 (a request that was decided elsewhere leaves at the next reading). | n/a: a lost answer is named and the request is read again. | TUIG-RUNTIME-R045 (a held write goes once more under the same key). | TUIG-RUNTIME-R045 (the run is read every 4 seconds while it works). | TUIG-RUNTIME-R045 (arbora decides who may answer; the window offers only what it allows). | n/a: the terminal stores nothing. |
| `TUIG-RUNTIME-R046` | TUIG-RUNTIME-R046 (a refused decision is said and the request stays). | TUIG-RUNTIME-R046 (the decision carries the digest of what was shown). | TUIG-RUNTIME-R046 (a request decided elsewhere is said and the list is read again). | n/a: a lost answer is named and the list is read again. | TUIG-RUNTIME-R046 (a second answer does not leave while one is on its way). | TUIG-RUNTIME-R046 (the count is read every 20 seconds, and at most 5 pages). | TUIG-RUNTIME-R046 (only requests whose content arbora gives to this person are listed). | n/a: the terminal stores nothing. |
| `TUIG-RUNTIME-R047` | TUIG-RUNTIME-R047 (a refused lift is said and the stop stays shown). | TUIG-RUNTIME-R047 (the state is read again, so a stop set at another device shows). | n/a: a stop that is on stays so, and arbora decides by its record. | TUIG-RUNTIME-R047 (a stop without an answer is said and the state is read again). | TUIG-RUNTIME-R047 (a held lift goes once more under the same key). | n/a: the state is one small read every 20 seconds. | TUIG-RUNTIME-R047 (only the stop of the person is lifted by an ordinary account). | n/a: the terminal stores nothing. |
| `TUIG-RUNTIME-R048` | TUIG-RUNTIME-R048 (a refused read or lead is said and the panel stays). | TUIG-RUNTIME-R048 (a run that cannot be led any more offers no key for it). | n/a: arbora decides about two leads of one run. | TUIG-RUNTIME-R048 (a lead without an answer is said and the run is read again). | TUIG-RUNTIME-R048 (each lead carries its own key). | TUIG-RUNTIME-R048 (at most 3 pages of runs and 200 calls are read). | TUIG-RUNTIME-R048 (arbora lists only the runs of the caller). | n/a: the terminal stores nothing. |
| `TUIG-RUNTIME-R049` | TUIG-RUNTIME-R049 (a refusal is said in words and no code panel opens). | TUIG-RUNTIME-R049 (a code that arrives after the person left is dropped). | n/a: arbora ends the older code when a new one is made. | TUIG-RUNTIME-R049 (an answer without words to send shows no code). | TUIG-RUNTIME-R049 (each change carries its own key). | n/a: the list holds the accounts of one person. | TUIG-RUNTIME-R049 (arbora makes a code only for the caller). | TUIG-RUNTIME-R049 (the terminal stores no code). |
| `TUIG-RUNTIME-R050` | TUIG-RUNTIME-R050 (a refusal is said in words). | TUIG-RUNTIME-R050 (a field outside its limits sends nothing). | TUIG-RUNTIME-R050 (the description is read again at each opening and kept by its digest). | TUIG-RUNTIME-R050 (a lost answer is named as unknown and nothing is sent again). | TUIG-RUNTIME-R050 (a confirmed change keeps its key). | TUIG-RUNTIME-R050 (at most 2000 lines of an answer are shown). | TUIG-RUNTIME-R050 (the list holds only what arbora describes to this person). | TUIG-RUNTIME-R050 (secret fields are masked, never printed and dropped after the call). |
| `TUIG-RUNTIME-R051` | TUIG-RUNTIME-R051 (a refusal is said in words). | TUIG-RUNTIME-R051 (a no deletes nothing). | n/a: arbora decides about two deletes of one memory. | TUIG-RUNTIME-R051 (a lost answer is said and nothing is sent again). | TUIG-RUNTIME-R051 (each delete carries its own key). | TUIG-RUNTIME-R051 (at most 5 pages are read). | TUIG-RUNTIME-R051 (arbora lists only the memories of the caller). | TUIG-RUNTIME-R051 (the terminal stores no memory). |
| `TUIG-RUNTIME-R052` | TUIG-RUNTIME-R052 (a refusal is said in words). | TUIG-RUNTIME-R052 (a file that is no picture sends nothing). | n/a: each send is its own message. | TUIG-RUNTIME-R052 (a lost answer is said and nothing is sent again). | TUIG-RUNTIME-R052 (each send carries its own message key). | TUIG-RUNTIME-R052 (arbora limits the size of a picture). | TUIG-RUNTIME-R052 (only the file that the person named is read). | TUIG-RUNTIME-R052 (the terminal stores no copy). |
| `TUIG-RUNTIME-R053` | TUIG-RUNTIME-R053 (a refusal is said in words). | TUIG-RUNTIME-R053 (a no deletes nothing). | TUIG-RUNTIME-R053 (the list is read again after each change). | TUIG-RUNTIME-R053 (a lost answer is said and nothing is sent again). | TUIG-RUNTIME-R053 (each change carries its own key). | TUIG-RUNTIME-R053 (at most 5 pages are read). | TUIG-RUNTIME-R053 (arbora lists only what the caller may see). | TUIG-RUNTIME-R053 (the terminal stores no schedule). |
| `TUIG-RUNTIME-R054` | TUIG-RUNTIME-R054 (a refusal is said in words). | TUIG-RUNTIME-R054 (nothing is sent without the person). | TUIG-RUNTIME-R054 (arbora is read again after a change). | TUIG-RUNTIME-R054 (a lost answer is said and nothing is sent again). | TUIG-RUNTIME-R054 (each change carries its own key). | TUIG-RUNTIME-R054 (each call has the time limit of the client). | TUIG-RUNTIME-R054 (arbora decides every right). | TUIG-RUNTIME-R054 (the terminal keeps only the last values). |
| `TUIG-RUNTIME-R055` | TUIG-RUNTIME-R055 (a refusal is said in words). | TUIG-RUNTIME-R055 (nothing is sent without the person). | TUIG-RUNTIME-R055 (arbora is read again after a change). | TUIG-RUNTIME-R055 (a lost answer is said and nothing is sent again). | TUIG-RUNTIME-R055 (each change carries its own key). | TUIG-RUNTIME-R055 (each call has the time limit of the client). | TUIG-RUNTIME-R055 (arbora decides every right). | TUIG-RUNTIME-R055 (the terminal keeps only the last values). |
| `TUIG-RUNTIME-R056` | TUIG-RUNTIME-R056 (a refusal is said in words). | TUIG-RUNTIME-R056 (nothing is sent without the person). | TUIG-RUNTIME-R056 (arbora is read again after a change). | TUIG-RUNTIME-R056 (a lost answer is said and nothing is sent again). | TUIG-RUNTIME-R056 (each change carries its own key). | TUIG-RUNTIME-R056 (each call has the time limit of the client). | TUIG-RUNTIME-R056 (arbora decides every right). | TUIG-RUNTIME-R056 (the terminal keeps only the last values). |
| `TUIG-RUNTIME-R057` | n/a: arbora bounds the answer. | TUIG-RUNTIME-R057 (no answer leaves the pages as they were). | n/a: one read. | n/a: arbora keeps the record. | n/a: one read. | TUIG-RUNTIME-R057 (each call has the time limit of the client). | TUIG-RUNTIME-R057 (arbora decides every right). | n/a: nothing is kept. |
| `TUIG-RUNTIME-R058` | n/a: arbora bounds the answer. | TUIG-RUNTIME-R058 (no answer leaves the pages as they were). | n/a: one read. | n/a: arbora keeps the record. | n/a: one read. | TUIG-RUNTIME-R058 (each call has the time limit of the client). | TUIG-RUNTIME-R058 (arbora decides every right). | n/a: nothing is kept. |
| `TUIG-RUNTIME-R059` | n/a: arbora bounds the answer. | TUIG-RUNTIME-R059 (no answer leaves the pages as they were). | n/a: one read. | n/a: arbora keeps the record. | n/a: one read. | TUIG-RUNTIME-R059 (each call has the time limit of the client). | TUIG-RUNTIME-R059 (arbora decides every right). | n/a: nothing is kept. |
| `TUIG-RUNTIME-R060` | n/a: arbora bounds the answer. | TUIG-RUNTIME-R060 (the same key each time) | n/a: one request after the other. | n/a: arbora keeps the record. | TUIG-RUNTIME-R060 (a broken connection is not retried) | TUIG-RUNTIME-R060 (at most 60 seconds in all) | n/a: one read. | TUIG-RUNTIME-R060 (a 503 without a time stays an error) |
| `TUIG-RUNTIME-R064` | TUIG-RUNTIME-R064 (a wrong input refuses, planned) | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | TUIG-RUNTIME-R064 (another person is refused, planned) |
| `TUIG-RUNTIME-R062` | TUIG-RUNTIME-R062 (a wrong input refuses, planned) | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | TUIG-RUNTIME-R062 (another person is refused, planned) |
| `TUIG-RUNTIME-R063` | TUIG-RUNTIME-R063 (a wrong input refuses, planned) | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | n/a: judged at the served operation. | TUIG-RUNTIME-R063 (another person is refused, planned) |
| `TUIG-RUNTIME-R073` | TUIG-RUNTIME-R073 (an answer of another shape lists nothing). | TUIG-RUNTIME-R073 (arbora's words are said). | n/a: reads only. | TUIG-RUNTIME-R073 (an answer for a list that is closed is dropped). | TUIG-RUNTIME-R073 (opening changes nothing). | TUIG-RUNTIME-R073 (folder by folder, a page at a time). | TUIG-RUNTIME-R073 (what arbora does not answer is not shown). | n/a: one surface. |
| `TUIG-RUNTIME-R074` | n/a: not part of this row | TUIG-RUNTIME-R074 (without the operations the client says so) | n/a: not part of this row | n/a: not part of this row | n/a: not part of this row | n/a: not part of this row | TUIG-RUNTIME-R074 (the client adds no right) | n/a: not part of this row |

## Row test entries

Each row and the test that proves it, as its Verification cell states.

- `TUIG-RUNTIME-R002.7`: `native/tuig/tests/discovery.rs::reads_real_http_card_with_caller_credential`, `native/tuig/tests/discovery.rs::refuses_http_errors_redirects_and_malformed_cards`, `native/tuig/tests/discovery.rs::cancels_pending_local_discovery`, `native/tuig/src/main.rs::discovery_failed_reads_and_terminal_tasks_do_not_arm_cancellation`.
- `TUIG-RUNTIME-R002.1.1`: `native/tuig/tests/correlation.rs::shared_wire_events_preserve_distinct_server_identifiers`, `native/tuig/tests/correlation.rs::malformed_and_unsupported_events_are_refused_without_mutation`, `tests/fixtures/a2a_task_correlation.json`.
- `TUIG-RUNTIME-R011.14`: `native/tuig/tests/acp.rs::scripted_v1_text_turn_and_close_preserve_wire_order`, `native/tuig/tests/acp.rs::sequential_turns_require_acknowledgement_and_monotonic_ids`, `tests/test_native_acp.py::test_native_acp_process_lifecycle`, `tests/test_native_local_session_pty.py::test_local_sequential_turns_are_bound_and_duplicate_enter_is_inert`.
- `TUIG-RUNTIME-R011.15`: `native/tuig/tests/work_screen.rs::one_connection_keeps_conversations_apart_and_survives_unknown_news`.
- `TUIG-RUNTIME-R011.15.1`: `native/tuig/tests/folder_host.rs::a_yes_is_spent_by_exactly_the_step_it_was_for`, `native/tuig/tests/folder_host.rs::an_old_or_unoffered_answer_changes_nothing`, `native/tuig/tests/folder_host.rs::stopping_a_turn_closes_its_questions_and_forgets_its_yes`.
- `TUIG-RUNTIME-R011.15.2`: `native/tuig/tests/folder_host.rs::a_file_that_changed_after_the_question_is_not_overwritten`.
- `TUIG-RUNTIME-R011.15.3`: `native/tuig/tests/folder_host.rs::a_yes_for_the_session_covers_plain_edits_in_the_folder_only`.
- `TUIG-RUNTIME-R011.15.4`: `native/tuig/tests/folder_host.rs::no_path_and_no_link_leads_out_of_the_folder`, `native/tuig/tests/folder_host.rs::reads_give_text_or_say_why_not`.
- `TUIG-RUNTIME-R011.15.5`: `native/tuig/tests/folder_host.rs::search_and_list_know_what_belongs_to_the_work`.
- `TUIG-RUNTIME-R011.15.6`: `native/tuig/tests/folder_host.rs::a_question_names_what_a_command_can_do`.
- `TUIG-RUNTIME-R011.15.7`: `native/tuig/tests/work_screen.rs::one_connection_keeps_conversations_apart_and_survives_unknown_news`, `native/tuig/tests/work_screen.rs::a_yes_after_the_stop_does_nothing`, `native/tuig/tests/work_screen.rs::leaving_cancels_and_closes_even_when_nobody_reads_the_news`, `native/tuig/tests/work_screen.rs::an_answer_to_nothing_ends_the_connection_and_sends_nothing_again`.
- `TUIG-RUNTIME-R011.16`: `native/tuig/tests/folder_host.rs::a_command_gives_its_last_output_and_its_end`.
- `TUIG-RUNTIME-R011.16.1`: `native/tuig/tests/folder_host.rs::a_command_gives_its_last_output_and_its_end`.
- `TUIG-RUNTIME-R011.16.2`: `native/tuig/tests/folder_host.rs::ending_a_command_ends_all_that_it_started`.
- `TUIG-RUNTIME-R011.17`: `native/tuig/tests/work_screen.rs::a_question_hides_nothing_of_the_change`.
- `TUIG-RUNTIME-R011.17.1`: `native/tuig/tests/work_screen.rs::typing_pasting_and_a_bare_enter_never_approve`, `native/tuig/tests/work_screen.rs::an_answer_counts_only_for_a_question_that_was_seen`.
- `TUIG-RUNTIME-R011.17.2`: `native/tuig/tests/work_screen.rs::a_question_hides_nothing_of_the_change`.
- `TUIG-RUNTIME-R011.17.3`: `native/tuig/tests/work_screen.rs::a_message_waits_for_the_end_of_the_turn`, `native/tuig/tests/work_screen.rs::a_message_has_a_byte_limit_and_is_empty_after_it_is_sent`, `native/tuig/tests/work_screen.rs::a_long_conversation_is_bounded_and_says_so`.
- `TUIG-RUNTIME-R008.2.3.2.1`: `native/tuig/tests/look.rs::f6_goes_round_the_palettes_and_keeps_the_draft`.
- `TUIG-RUNTIME-R010.8`: `native/tuig/src/run_inspector_client.rs::advertised_read_uses_credentials_exact_run_and_digest`, `absent_operation_does_not_dispatch_and_changed_digest_refuses`.
- `TUIG-RUNTIME-R010.9`: planned; the view is not in the window.
- `TUIG-RUNTIME-R002.1.3.2.2.3`: `native/tuig/tests/task_snapshot.rs::point_read_preserves_identity_and_rejects_retained_binding_mismatch`, `native/tuig/tests/terminal_event.rs::malformed_unsafe_and_unbound_events_are_refused`.
- `TUIG-RUNTIME-R008.3.1`: `native/tuig/tests/look.rs::every_role_is_readable_in_every_palette`.
- `TUIG-RUNTIME-R008.6`: `native/tuig/tests/look.rs::every_view_is_drawn_at_every_width`.
- `TUIG-RUNTIME-R010.12.1.1`: planned; the view is not in the window.
- `TUIG-RUNTIME-R010.12.1.2`: planned; the view is not in the window.
- `TUIG-RUNTIME-R008.4.1`: `tests/test_native_execution_graph_contract.py::test_native_graph_input_uses_level_triggered_supported_backend`, `tests/test_native_window_pty.py::test_a_new_size_keeps_the_draft_and_leaving_restores_the_terminal`.
- `TUIG-RUNTIME-R008.4.2`: planned: a resize with keys waiting, through the window.
- `TUIG-RUNTIME-R012.1.3.1`: `native/tuig/src/cli.rs::headless_is_explicit_and_preserves_argument_data`, `native/tuig/src/headless.rs::unsupported_flags_and_turn_combinations_are_rejected`, `native/tuig/src/headless.rs::only_completed_is_success_and_approvals_fail_closed`, `tests/test_native_headless.py::test_native_headless_submission_observes_without_replay`.
- `TUIG-RUNTIME-R022`: `native/tuig/src/approvals_view.rs::a_request_nobody_can_approve_shows_the_served_notice` (planned) proves the Outcome.
  - Fixture: a served `approvals.list` answer with one item with `approver_gap` and one without.
  - Asserts: the first item shows the served sentence unchanged and the way to fix it, and stands before the other; the second shows no notice; after a read without the gap the notice is gone.
  - Negative: a gap that does not fit the schema shows no notice and keeps the item; a request of somebody else shows no params and no decision.
- `TUIG-RUNTIME-R023`: `native/tuig/src/owner_approvers.rs::the_owner_is_asked_once_and_only_the_answer_is_sent` (planned) proves the Outcome.
  - Fixture: a door double that answers `unasked` with three groups, and then the four refusals in turn.
  - Asserts: the question and the three sentences are shown as served with nothing selected; accept asks for the second factor and sends one call with the shown digest; after `accepted` the question does not come back; closing it sends no call and it comes back at the next sign-in.
  - Negative: IDENTITY_OWNER_LIST_CHANGED loads the new list and sends nothing until a new answer; IDENTITY_OWNER_REAUTH_REQUIRED asks for the second factor again; IDENTITY_OWNER_CHOICE_ANSWERED and IDENTITY_OWNER_NOT_SOLE end the question with the served message; a refused read shows no question.
- `TUIG-RUNTIME-R024`: `native/tuig/src/sign_in_notices.rs::served_notices_show_after_sign_in_and_link_to_the_request` (planned) proves the Outcome.
  - Fixture: a door double with both notices, then with neither.
  - Asserts: both sentences show unchanged above the first page; the second links to its request; closed, it comes back at the next sign-in; the first has no way to close it; with neither served nothing shows.
  - Negative: a refused read shows no notice and the client works as before.
- `TUIG-RUNTIME-R012.2.3`: planned L2 `native/tuig/tests/model_choice.rs::the_picker_offers_the_values_of_the_model`.
- `TUIG-RUNTIME-R025`: `native/tuig/src/approvals_view.rs::a_tool_with_an_unstated_effect_shows_the_served_sentence` (planned). A request with `because` set to `unstated` shows the served sentence; one without the fields shows as before.
- `TUIG-RUNTIME-R026`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R026.1`: L2 `native/tuig/tests/bypass.rs::the_mode_is_shown_accepted_once_and_ended`, `native/tuig/tests/bypass.rs::an_end_at_arbora_takes_the_word_of_this_window_back`, `native/tuig/tests/bypass.rs::an_arbora_that_does_not_tell_it_is_named`.
- `TUIG-RUNTIME-R027`: L2 `native/tuig/tests/work_screen.rs::a_program_and_its_calls_are_one_group`, `native/tuig/tests/come_back.rs::one_line_says_what_was_asked_and_how_much_came`.
- `TUIG-RUNTIME-R028`: `tests/test_development_skill.py::test_skill_frontmatter_is_valid` checks the folder, name, description length, licence and metadata. `tests/test_development_skill.py::test_skill_body_names_nothing_private` checks the text for hosts, addresses and local paths.
- `TUIG-RUNTIME-R029`: L2 `native/tuig/tests/door.rs::a_broken_connection_goes_on_without_a_second_effect`, `native/tuig/tests/door.rs::a_refusal_names_its_reason_and_its_setting`.
- `TUIG-RUNTIME-R030`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R030.1`: L2 `native/tuig/tests/door.rs::a_conversation_is_listed_loaded_taken_over_and_deleted`, `native/tuig/tests/palette.rs::earlier_conversations_are_found_opened_taken_and_deleted`, `native/tuig/tests/palette.rs::the_newest_conversation_of_the_folder_goes_on`, `native/tuig/tests/come_back.rs::an_earlier_turn_that_was_stopped_or_failed_says_so`.
- `TUIG-RUNTIME-R031`: L2 `native/tuig/tests/folder_host.rs::a_question_of_a_connector_shows_the_whole_call`, `native/tuig/tests/folder_host.rs::a_link_to_a_file_with_secrets_is_asked_about`.
- `TUIG-RUNTIME-R032`: L2 `native/tuig/tests/sign_in.rs::a_person_signs_in_and_the_credential_is_renewed`, `native/tuig/tests/sign_in.rs::an_answer_with_another_state_is_refused`.
- `TUIG-RUNTIME-R032.1`: L2 `native/tuig/src/state_dir.rs::tests::a_local_secret_counts_only_when_nobody_else_can_read_it`, `native/tuig/tests/pipe_window.rs::a_command_gets_no_credential`.
- `TUIG-RUNTIME-R032.2`: L2 `native/tuig/tests/sign_in.rs::work_without_a_window_sends_the_kept_sign_in_and_renews_it`, `native/tuig/tests/sign_in.rs::an_address_that_refuses_or_is_silent_is_not_an_arbora_without_sign_in`.
- `TUIG-RUNTIME-R033`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R033.1`: L2 `native/tuig/tests/rich_text.rs::every_kind_of_text_is_drawn_as_what_it_is`, `native/tuig/tests/rich_text.rs::text_of_the_model_never_controls_the_terminal`, `native/tuig/tests/rich_text.rs::text_in_pieces_ends_as_the_whole_text`, `native/tuig/tests/rich_text.rs::no_text_is_wider_than_the_screen_or_gets_lost`.
- `TUIG-RUNTIME-R034`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R034.1`: L2 `native/tuig/tests/window.rs::tabs_open_move_close_and_show_who_waits`, `native/tuig/tests/window.rs::many_tabs_keep_the_shown_one_in_sight`, `native/tuig/tests/window.rs::a_tab_whose_conversation_can_not_open_says_why`, `tests/test_native_window_pty.py::test_a_turn_is_stopped_and_the_next_one_goes_on`.
- `TUIG-RUNTIME-R035`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R035.1`: L2 `native/tuig/tests/window.rs::nothing_moves_at_rest`.
- `TUIG-RUNTIME-R036`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R036.1`: L2 `native/tuig/tests/look.rs::every_role_is_readable_in_every_palette`, `native/tuig/tests/look.rs::states_differ_without_colour`.
- `TUIG-RUNTIME-R037`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R037.1`: L2 `native/tuig/tests/palette.rs::every_action_has_a_key_and_stands_in_the_list`, `native/tuig/tests/palette.rs::an_entry_writes_text_and_starts_nothing`, `tests/test_native_window_pty.py::test_an_answer_is_copied_and_every_action_is_listed`.
- `TUIG-RUNTIME-R038`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R038.1`: L2 `native/tuig/tests/palette.rs::a_model_is_chosen_from_the_served_list`, `native/tuig/tests/door.rs::a_model_that_is_gone_is_refused_with_the_ones_that_are_there`, `native/tuig/tests/come_back.rs::a_conversation_that_is_opened_again_keeps_its_model`, `native/tuig/tests/come_back.rs::a_model_that_is_gone_is_named_and_nothing_is_sent_before_a_choice`, `native/tuig/tests/come_back.rs::a_message_that_was_refused_for_its_model_is_sent_after_the_choice`.
- `TUIG-RUNTIME-R039`: planned L2 `native/tuig/tests/palette.rs::a_memory_is_corrected_and_deleted`.
- `TUIG-RUNTIME-R040`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R040.1`: L2 `native/tuig/tests/window.rs::the_steps_of_a_plan_stand_with_their_state_while_it_runs`.
- `TUIG-RUNTIME-R041`: planned; its open part needs its own test.
- `TUIG-RUNTIME-R041.1`: L2 `native/tuig/tests/budget.rs::a_key_shows_in_time_with_a_long_conversation`, `tests/test_native_budget.py::test_first_frame_rest_memory_and_threads`.
- `TUIG-RUNTIME-R042`: L3 `native/tuig/tests/pipe_window.rs::another_program_shows_a_conversation_and_answers_its_question`, `native/tuig/tests/pipe_window.rs::the_window_ends_with_the_program_that_shows_it`, `native/tuig/tests/pipe_window.rs::a_text_is_given_in_its_parts`.
- `TUIG-RUNTIME-R043`: L2 `native/tuig/tests/connector_app.rs::a_description_becomes_lists_details_and_forms` (planned).
- `TUIG-RUNTIME-R043.1`: L2 `native/tuig/tests/door_address.rs::each_kind_of_address_opens_or_names_a_door` (planned).
- `TUIG-RUNTIME-R044`: L2 `native/tuig/tests/shared_conversations.rs::the_list_holds_the_conversations_of_every_door` (planned), `native/tuig/tests/shared_conversations.rs::an_opened_conversation_goes_on_under_its_context`, `native/tuig/tests/shared_conversations.rs::a_running_conversation_is_read_until_it_ends_and_then_takes_the_next_message`, `native/tuig/tests/shared_conversations.rs::a_held_write_is_confirmed_once_under_the_same_key`, `native/tuig/tests/shared_conversations.rs::a_conversation_is_renamed`, `native/tuig/tests/shared_conversations.rs::a_conversation_is_removed_only_after_a_yes`, `native/tuig/tests/shared_conversations.rs::a_write_that_is_refused_says_why_and_changes_nothing`, `native/tuig/tests/shared_conversations.rs::a_conversation_removed_elsewhere_is_named_and_a_new_one_starts`, `native/tuig/tests/shared_conversations.rs::another_program_removes_after_the_same_yes`, `native/tuig/tests/shared_conversations.rs::a_conversation_that_is_gone_when_it_is_opened_is_named`, `native/tuig/tests/shared_conversations.rs::an_older_arbora_says_that_the_list_is_not_there`, `native/tuig/tests/shared_conversations.rs::a_message_is_never_sent_twice_by_itself`, `native/tuig/tests/shared_conversations.rs::the_list_and_a_conversation_fit_a_narrow_and_a_wide_window`, `native/tuig/tests/shared_conversations.rs::the_keys_name_the_list_and_still_end_with_the_way_out`.
- `TUIG-RUNTIME-R045`: L2 `native/tuig/tests/shared_waits.rs::a_waiting_run_shows_exactly_what_would_run_and_takes_a_yes` (planned), `native/tuig/tests/shared_waits.rs::a_request_that_cannot_be_approved_here_offers_no_yes_and_names_the_page`, `native/tuig/tests/shared_waits.rs::a_refused_answer_is_said_and_the_question_comes_back`, `native/tuig/tests/shared_waits.rs::escape_stops_the_running_turn_and_says_stopped`, `native/tuig/tests/shared_waits.rs::a_stop_that_arbora_refuses_is_said_and_the_turn_goes_on`, `native/tuig/tests/shared_waits.rs::a_turn_says_how_it_ended_in_plain_words`.
- `TUIG-RUNTIME-R046`: L2 `native/tuig/tests/approvals.rs::the_list_holds_what_the_person_may_answer_and_the_line_below_counts_it` (planned), `native/tuig/tests/approvals.rs::an_opened_request_shows_the_exact_call_and_a_yes_is_bound_to_its_digest`, `native/tuig/tests/approvals.rs::a_no_refuses_and_escape_decides_nothing`, `native/tuig/tests/approvals.rs::a_yes_that_belongs_to_the_page_keeps_the_request_with_its_address`, `native/tuig/tests/approvals.rs::a_request_decided_elsewhere_is_said_and_the_list_is_read_again`, `native/tuig/tests/approvals.rs::an_older_arbora_says_that_there_is_no_list`, `native/tuig/tests/approvals.rs::the_keys_fit_a_window_of_thirty_rows`, `native/tuig/tests/pipe_window.rs::the_window_counts_what_waits_and_takes_the_answer_of_another_program`.
- `TUIG-RUNTIME-R047`: L2 `native/tuig/tests/halt.rs::two_keys_stop_all_agents_from_anywhere_and_the_stop_stays_in_sight` (planned), `native/tuig/tests/halt.rs::the_agents_are_allowed_again_through_the_plan_that_arbora_asks_for`, `native/tuig/tests/halt.rs::a_stop_of_an_administrator_is_named_and_only_an_administrator_ends_it`, `native/tuig/tests/halt.rs::a_stop_without_an_answer_is_said_and_looked_for_again`.
- `TUIG-RUNTIME-R048`: L2 `native/tuig/tests/runs.rs::the_list_holds_the_runs_with_the_newest_first` (planned), `native/tuig/tests/runs.rs::one_run_shows_its_steps_its_calls_and_its_cost_in_words`, `native/tuig/tests/runs.rs::a_run_is_paused_goes_on_and_stops_after_a_second_key`, `native/tuig/tests/runs.rs::an_ended_run_offers_no_lead_and_escape_goes_back_to_the_list`, `native/tuig/tests/runs.rs::what_arbora_refuses_is_said_and_a_missing_part_leaves_the_rest`.
- `TUIG-RUNTIME-R049`: L2 `native/tuig/tests/chat_links.rs::a_code_is_shown_with_its_words_and_is_gone_with_its_panel` (planned), `native/tuig/tests/chat_links.rs::a_chat_account_is_disconnected_only_after_a_yes`, `native/tuig/tests/chat_links.rs::a_code_that_arbora_does_not_give_is_said_in_words`.
- `TUIG-RUNTIME-R050`: L2 `native/tuig/tests/all_operations.rs::everything_is_listed_by_area_and_found_by_title_and_id` (planned), `native/tuig/tests/all_operations.rs::fields_come_from_the_schema_and_a_held_change_is_sent_only_after_a_yes`, `native/tuig/tests/all_operations.rs::a_list_is_a_table_with_more_and_its_raw_form`, `native/tuig/tests/all_operations.rs::a_refusal_is_said_in_words_and_nothing_is_sent_again`, `native/tuig/tests/all_operations.rs::an_operation_with_a_page_of_its_own_goes_there_and_usage_has_a_key`.
- `TUIG-RUNTIME-R051`: L2 `native/tuig/tests/memories.rs::what_is_remembered_is_listed_and_forgotten_only_after_a_yes` (planned).
- `TUIG-RUNTIME-R052`: L2 `native/tuig/tests/send_picture.rs::a_picture_is_sent_with_words_and_another_file_is_refused` (planned).
- `TUIG-RUNTIME-R053`: L2 `native/tuig/tests/schedules.rs::a_chosen_schedule_shows_its_runs_is_paused_and_is_deleted_after_a_yes` (planned).
- `TUIG-RUNTIME-R054`: L2 `native/tuig/tests/saved.rs::a_save_that_goes_on_says_how_far_it_is_and_is_read_again` (planned).
- `TUIG-RUNTIME-R055`: L2 `native/tuig/tests/saved.rs::a_start_shows_the_steps_sends_the_inputs_and_keeps_them` (planned).
- `TUIG-RUNTIME-R056`: L2 `native/tuig/tests/saved.rs::an_ended_run_is_saved_and_continued_from_its_panel` (planned).
- `TUIG-RUNTIME-R057`: L2 `native/tuig/tests/rights.rs::the_rights_are_read_again_when_the_terminal_comes_to_the_front` (planned).
- `TUIG-RUNTIME-R058`: L2 `native/tuig/tests/rights.rs::a_page_that_the_person_can_not_use_says_who_can` (planned).
- `TUIG-RUNTIME-R059`: L2 `native/tuig/tests/rights.rs::the_list_shows_the_rest_only_on_request_without_arboras_own_steps` (planned).
- `TUIG-RUNTIME-R060`: L2 `native/tuig/tests/starting.rs::the_window_says_one_line_and_sends_the_same_key_again` (planned); L2 `native/tuig/tests/starting.rs::a_503_without_a_time_or_with_too_long_a_time_stays_an_error`; L2 `native/tuig/tests/starting.rs::printing_without_a_window_waits_too`.

## App rows

- `TUIG-RUNTIME-R064`: L3 `native/tuig/tests/apps.rs::apps_show_or_name_every_block` (planned).
- `TUIG-RUNTIME-R062`: L3 `native/tuig/tests/apps.rs::a_block_tells_its_state_and_data_never_acts` (planned).
- `TUIG-RUNTIME-R063`: L3 `native/tuig/tests/apps.rs::an_agent_joins_and_the_person_answers_the_questions` (planned).
- `TUIG-RUNTIME-R073`: L2 `native/tuig/tests/lists.rs::the_files_are_listed_and_an_entry_shows_its_text_and_changes_nothing` (planned).

- `TUIG-RUNTIME-R074`: `native/tuig/tests/connectors.rs::a_change_asks_for_approval` (planned).
