# Seam: the runs of the agents of a person

Provider: arbora ARBORA-OPS-R967
Consumer: tuig TUIG-RUNTIME-R048

## Wire shape

`agents.tasks.list` takes `cursor` and `limit` (at most 100) and answers `{value: {items, next_cursor}}`. `agents.tasks.get` takes `task_id` and answers `{value}`, one record: `task_id`, `agent_id`, `state`, `updated_at_ms`, `run_id`, `message`, `open_questions`, `graph` and `budget`; only this read says `budget.spent`. `runs.calls` takes `run_id` and `limit` and answers `{run_id, calls, has_more}` without a `value` wrapper; a call is `{op, server, tool, outcome, at_ms}`. `runs.execution_graph` takes `run_id` and `schema_version` and answers `{value: {availability, snapshot}}`. `agents.tasks.pause` and `agents.tasks.resume` take `run_id`; `agents.tasks.cancel` takes `task_id`.

## Refusal codes

`NOT_FOUND` and `RUN_NOT_FOUND` for a run that does not exist or belongs to another person.

## Authoritative types

Arbora is authoritative for the states, the cost, the steps and the calls. The terminal shows them in its own words.

## Test vectors

`native/tuig/tests/runs.rs` holds the shapes that a stand-in serves.
