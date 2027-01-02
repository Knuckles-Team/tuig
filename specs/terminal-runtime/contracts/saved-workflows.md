# Seam: saved workflows at the terminal door

Provider: arbora ARBORA-FLEET-R099.13
Provider: arbora ARBORA-FLEET-R099.17
Provider: arbora ARBORA-FLEET-R099.22
Provider: arbora ARBORA-FLEET-R099.23
Provider: arbora ARBORA-FLEET-R099.25
Consumer: tuig TUIG-RUNTIME-R054
Consumer: tuig TUIG-RUNTIME-R055
Consumer: tuig TUIG-RUNTIME-R056

## Wire shape

The shape of the browser door: `workflows.save_run`, `workflows.saved.list`, `.get`, `.delete`, `agents.run` with `workflow: {id, inputs}` and `agents.tasks.continue`.

## Refusal codes

`INVALID_ARGUMENT` with its `reason`; `CONFIRMATION_REQUIRED` for the delete; `HISTORY_REVISION_CONFLICT` for a turn.

## Authoritative types

Arbora is authoritative. The terminal keeps the last inputs and nothing else.

## Test vectors

`native/tuig/tests/saved.rs` reads these shapes.
