# TUIG-RUNTIME — Research

## Grounding

- Entry point: `native/tuig/src/main.rs:732` (`main`) starts the terminal and calls `run` at `native/tuig/src/main.rs:547`.
- Client: `native/tuig/src/lib.rs:185` (`ArboraClient::new`) builds the served client for `TUIG-RUNTIME-R001` and `TUIG-RUNTIME-R002`.
- Approval: `native/tuig/src/coding_approval.rs:278` (`CodingApprovalState::decide`) owns approval for `TUIG-RUNTIME-R011`.
- Refusal text: `native/tuig/src/host_effects.rs:371` (`refusal_reason`) maps approval errors to the codes the R011 rows name.
- World door: `native/tuig/src/world_command.rs:53` (`WorldCommand::parse_command`) and `native/tuig/src/world_view.rs:12` (`render`) serve `TUIG-RUNTIME-R018` and `TUIG-RUNTIME-R019`.
- Constitution: `.specify/memory/constitution.md:15` (R-I native only), `:23` (R-II Arbora owns the lifecycle), `:31` (R-III fail closed), `:39` (R-IV keyboard access).
- Contracts: `contracts/world-envelope.md:1`, `contracts/workstream-peer.md:1`, `contracts/coding-session-admission.md:1`, `contracts/client-capability-toolset.md:1`, `contracts/harness-config.md:1`.
- Store: none; the terminal keeps session state in memory and the saved session record in `native/tuig/src/workstream.rs:1`.
- Existing rows: `TUIG-RUNTIME-R001` to `TUIG-RUNTIME-R020`.
- Cross-repo rows: `ARBORA-ACP-R001.4`, `ARBORA-HARNESS-PLUGINS-R004.2` and `MEDULLA-ORCH-VOCAB-R009`, found with the spec id index. `MERISTEM-HARNESS-R014` in `TUIG-RUNTIME-R010.4` is not in the index (C-5).

## Assumptions

- A-1: A one-word refusal such as UNAVAILABLE is not a gate-valid code. Status: decided D-1. Decision: the Outcome and matrix cells name it and the row says `Refuses: none.`.
- A-2: The tuig client returns message strings and typed enums, not upper-snake codes. Status: resolved-by-fact `native/tuig/src/host_effects.rs:371`. Decision: only rows whose code returns a declared code name one.
- A-3: Environment variable names are configuration, not refusal codes. Status: decided D-2. Decision: rows that refuse a bad variable value say `Refuses: none.`.
- A-4: `TUIG-RUNTIME-R012.4.2` is retired and owns no behavior. Status: decided D-3. Decision: `TUIG-RUNTIME-R015.47` depends on the active parent `TUIG-RUNTIME-R012.4`.
- A-5: The Arbora world rows are not yet in the cross-repo index. Status: decided D-4. Decision: `TUIG-RUNTIME-R018` carries `Depends: none.` and the seam stays in `contracts/world-envelope.md`.
- A-6: Row dependencies must form no cycle. Status: decided D-5. Decision: where two rows named each other, the later row carries `Depends: none.`.
- A-7: Several rows still say planned for code that exists. Status: decided D-6. Decision: the clauses follow the code and the status words stay unchanged, because status is computed.

## Gap sweep

- crud: TUIG-RUNTIME-R001
- consumers: TUIG-RUNTIME-R019
- config: TUIG-RUNTIME-R002
- docs: TUIG-RUNTIME-R005
- observability: TUIG-RUNTIME-R010
- security-privacy: TUIG-RUNTIME-R011
- performance: TUIG-RUNTIME-R008
- deploy: TUIG-RUNTIME-R007
- non-goals: TUIG-RUNTIME-R003

## Contradictions

- same-repo: C-1, C-2, C-3
- cross-repo-index: C-4
- constitution: none found against R-I to R-IV; every row keeps the runtime native and reaches operations through Arbora
- ecosystem-boundaries: none found; tuig owns terminal presentation and Arbora owns the served operations
- C-1: `TUIG-RUNTIME-R011.3` names `PATH_OUTSIDE_ROOT` but `contained_path` at `native/tuig/src/coding_approval.rs:439` returns `CapabilityNotGranted`. Resolution: decided D-7.
- C-2: `TUIG-RUNTIME-R015.62` requires exact pins but two hooks in `.pre-commit-config.yaml` use `rev: main`. Resolution: decided D-8.
- C-3: `TUIG-RUNTIME-R002.2` and `TUIG-RUNTIME-R002.3` named each other as dependencies, and so did 11 other pairs. Resolution: decided D-5.
- C-5: `TUIG-RUNTIME-R010.4` names `MERISTEM-HARNESS-R014`, and no repository in the index defines that ID. Resolution: decided D-9.
- C-4: `TUIG-RUNTIME-R018` named `ARBORA-WORLD-R001` and no row with that ID exists in any repository. Resolution: decided D-4.

## Decisions

- D-1: A refusal code needs an underscore. One-word outcomes such as UNAVAILABLE appear in the Outcome and the matrix cells only.
- D-2: Environment variable names never count as refusal codes.
- D-3: A dependency on a retired row moves to its active parent row.
- D-4: A row that depends on a row no repository defines carries `Depends: none.` until the owner adds the row, and the seam contract keeps the provider IDs.
- D-5: Mutual dependencies break by dropping the edge that is no prerequisite in the code, so the row that needs the other keeps its `Depends:` and the other gets `Depends: none.`. The reviewer reversed five pairs by this rule: `R002.2` and `R002.3`, `R015.37` and `R015.38`, `R015.39` and `R015.40`, `R015.19` and `R015.56`, and set `R015.34` to `none`.
- D-6: Clauses follow the code, and a row that says planned for built code keeps its text.
- D-7: `PATH_OUTSIDE_ROOT` stays the code for write targets and working directories in `host_effects.rs`, and the read path keeps `CAPABILITY_NOT_GRANTED`.
- D-8: The exact-pin requirement stays in the row text, and the two `rev: main` hooks stay as the open gap the bound test must expose.

- D-9: `TUIG-RUNTIME-R010.4` is a rollup parent and carries no `Depends:`. Its prose names `MERISTEM-HARNESS-R014` as a missing public export, and the owner repository defines the row when it ships that export.

## Alternatives

- Name environment variable names as refusal codes. Rejected: they are inputs, not refusals the caller sees.
- Rewrite the stale line numbers in every row. Rejected: the brief limits row edits to readiness findings.
- Drop the world dependency row. Rejected: the seam contract needs the provider IDs recorded.

## Review

- Author: spec-readiness author agent TA-A
- Reviewer: spec-readiness reviewer agent REV-TUIG
- Hand-checked rows: R015.1-R015.71 (every R015 row, against ci.yml, .pre-commit-config.yaml, pyproject.toml and the tests under tests/), all 40 rows of chunk 03 (R015.59-R015.71, R012.3.2.1, R012.3.2.2, R002.1.3.2.2.2.1 to .4, R008.2.3.2.2.1 to .4, R012.6.1, R012.6.2, R012.1.1, R012.1.2, R002.1.3.3, R008.2.3.2.2.2.2.1, R008.2.3.2.2.2.2.2.1, R008.2.3.2.2.2.2.2.2, R012.3.1.1, R010.10, R016, R010.11, R010.13, R010.14, R012.7, R012.8, R012.9, R008.3.1), R011.1-R011.14, R001.1, R001.2, R001.9, R001.10, R002.2, R002.3, R002.4, R002.7, R002.1.3.2.1, R002.1.3.2.2.3, R008.2.2, R008.2.3.2.1, R008.1, R007, R009, R010.5, R012.5.2.1 to R012.5.2.6, R013.1, R017, R018, R019, R020.
- R-1: `TUIG-RUNTIME-R015.47` named `ACCESS_DENIED`, which only a test fixture holds. The inspector refuses with the typed `ReadRefusal::Denied` (run_inspector_client.rs). Closed by: TUIG-RUNTIME-R015.47
- R-2: `TUIG-RUNTIME-R015.61` described a hook outcome, but the reconciliation test fails for a bound ID that no row declares or that a retired row holds. Closed by: TUIG-RUNTIME-R015.61
- R-3: `TUIG-RUNTIME-R015.59` claimed the strict build fails on a stale example. The build checks links, nav entries and theme drift only. Closed by: TUIG-RUNTIME-R015.59
- R-4: `TUIG-RUNTIME-R011.6` listed `GATEWAY_UNAVAILABLE` for `terminal/output`, and `TUIG-RUNTIME-R011.8` listed it for the router. `HostRouter::new` marks the state connected, so neither path can emit it. Closed by: TUIG-RUNTIME-R011.6
- R-5: `TUIG-RUNTIME-R015.31` called `Cargo.toml` not yet a mirror, but the `[tool.autoversioner]` configuration declares it and `Cargo.lock`. Closed by: TUIG-RUNTIME-R015.31
- R-6: Five dependency pairs ran against the code, so the row that is the prerequisite carried the edge to its dependent. Reversed or cleared by D-5. Closed by: decided D-5
- R-7: The grounding listed `MERISTEM-HARNESS-R014` as found in the index, and it is not there. Closed by: decided D-9
- R-8: Line numbers in caller chains, `ci.yml` step lines and bound test paths were stale in many rows, and 19 bound `test_native_source_quality.py` names live in other test files. The reviewer renumbered them from the code and corrected the paths. Closed by: TUIG-RUNTIME-R015.1
- R-9: Rows `TUIG-RUNTIME-R001.1`, `R001.3`, `R011.1` to `R011.9` and `R012.5.2.1` still called built code planned or new. The reviewer removed those words from the Caller chain and Shape text, and left the status markers alone. Closed by: TUIG-RUNTIME-R011.1
- R-10: `TUIG-RUNTIME-R012.6.2` said the coding session composer, but the `/usage` command runs from the general session composer in `session.rs`. `TUIG-RUNTIME-R008.2.3.2.2.2.2.2.1` omitted the task history viewport that `route_mouse` also scrolls. Closed by: TUIG-RUNTIME-R012.6.2
- R-11: The failure-mode cells for `R011.8`, `R015.59`, `R015.61` and `R015.47` cited behavior the code lacks, such as a retired row and a stale example check. The reviewer rewrote them. Closed by: TUIG-RUNTIME-R011.8
- R-12: The 22 split rows lost no prose: a word-level diff against `requirements.pre-split.bak` shows nothing removed. The 13 cycle edges now follow D-5, and `ARBORA-WORLD-R001` is absent from the index, so `TUIG-RUNTIME-R018` keeps `Depends: none.` under D-4. Closed by: TUIG-RUNTIME-R018
