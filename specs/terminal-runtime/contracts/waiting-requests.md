# Seam: what waits for the person

Provider: arbora ARBORA-OPS-R918
Consumer: tuig TUIG-RUNTIME-R045
Consumer: tuig TUIG-RUNTIME-R046

## Wire shape

`agents.tasks.get` takes `task_id` and answers a record whose `open_questions` is a list of `{approval_id, state, op, server, tool}`; `open` waits for the person. `agents.tasks.cancel` takes `task_id`. `approvals.get` takes `approval_id` and answers `{item}`. An item holds `state`, `plan_digest`, `why_asked`, `asked_by`, `call` and `decide`. `call` is `{kind, target, name, arguments, always_open, payment, note}` and is there only for who decides about it. `decide.approve` and `decide.deny` are `{allowed, code, reason, next_step, console_url}`. `approvals.decide` takes `approval_id`, `decision` (`approved` or `denied`), `plan_digest` and `reason`. The terminal sends the reason `Answered in the terminal`.

`approvals.list` takes `state`, `cursor` and `limit` (at most 100) and answers `{items, next_cursor}`. The terminal lists the pending items that hold a `call`, which arbora gives only to who decides.

The `approvals` operations answer without a `value` wrapper; the agent operations answer with one.

## Refusal codes

`NOT_FOUND`, `PLAN_MISMATCH`, `PLAN_EXPIRED`, `ALREADY_DECIDED`, `APPROVAL_REQUIRED`, `SELF_APPROVAL`. A refusal may name `details.console_url`, a path of arbora's own pages.

## Authoritative types

Arbora is authoritative for what waits, who may answer and what an answer does. The terminal opens or names only a path under `/console/`.

## Test vectors

`native/tuig/tests/shared_waits.rs` and `native/tuig/tests/approvals.rs` hold the shapes that a stand-in serves.
