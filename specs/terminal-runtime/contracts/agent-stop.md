# Seam: the stop of all agents of a person

Provider: arbora ARBORA-OPS-R022.2.36
Consumer: tuig TUIG-RUNTIME-R047

## Wire shape

`agents.autonomy.state` takes nothing. `agents.autonomy.stop` takes `scope` (`own`) and `reason`. `agents.autonomy.lift` takes `scope` (`own` or `all`). All three answer `{value: {own, all}}`, each `{stopped, since_ms, by, reason}`. A write carries `Idempotency-Key`. `lift` answers 428 `CONFIRMATION_REQUIRED` with `details.plan_ref`; the key that the person pressed is the confirmation, so the same request goes once more with `Arbora-Plan-Ref`.

## Refusal codes

`SCOPE_REQUIRED` when an account that is no administrator names the scope `all`. An arbora without these operations answers 404.

## Authoritative types

Arbora is authoritative for both stops. The terminal shows what the last reading said.

## Test vectors

`native/tuig/tests/halt.rs` holds the shapes that a stand-in serves.
