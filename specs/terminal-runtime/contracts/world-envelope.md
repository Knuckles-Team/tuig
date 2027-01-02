# Seam: the served world envelopes at the terminal door

Provider: arbora ARBORA-WORLD-R001
Provider: arbora ARBORA-WORLD-R002
Provider: arbora ARBORA-WORLD-R003
Provider: arbora ARBORA-WORLD-R004
Provider: arbora ARBORA-WORLD-R005
Provider: arbora ARBORA-WORLD-R006
Provider: arbora ARBORA-WORLD-R007
Provider: arbora ARBORA-WORLD-R008
Consumer: tuig TUIG-RUNTIME-R018
Consumer: tuig TUIG-RUNTIME-R019
Consumer: tuig TUIG-RUNTIME-R020

## Wire shape

The terminal sends one authenticated `POST /api/v1/ops/<op>` through the existing `ArboraClient::invoke_operation` (native/tuig/src/session.rs) for each of the six served operations `world.nearby`, `world.bbox`, `world.track`, `world.timeline`, `world.layers.rollup` and `world.entity.resolve`. Arbora wraps every served envelope as `{"ok": true, "result": {"value": <envelope>}, "meta": ...}`; `Session::spawn_world` unwraps the value and hands it to `world_view::render`. Each envelope is version 1 with its echo key; an item carries `id`, `class`, optional `name`, `geoLatitude`, `geoLongitude`, `observedAt`, a string `estimateKind` and optional `source`, plus `distance_km` on nearby reads and `fixSequence` on track reads — the same shapes the browser and desktop surfaces validate.

## Refusal codes

A refusal is served as `{"ok": false, "error": {code, source, message, retryable, details}}`. A refused read passes through as `OPERATION_REFUSED` like every other read; the status line reflects no served detail beyond that. A draft that names an unknown query, misses an argument or holds a malformed number, an out-of-range point or radius, an antimeridian-crossing box or an inverted window never reaches the network and surfaces as the status line, never a submitted task. The stable refusal codes are defined by the provider rows above.

## Authoritative types

The served envelope builders in `arbora/api/ops/world.py` are the authority. The terminal's types are the envelope rendering of native/tuig/src/world_view.rs; drift at this seam is caught by the view's render tests. The command that sends a query is not built.

## Test vectors

The consumer vectors are `native/tuig/src/world_view.rs::tests::items_render_the_served_facts_and_mark_the_gaps` and its sibling: one envelope renders as aligned text, with honest empty, truncated and unreadable answers. The provider vectors ship with arbora's world-query tests.
