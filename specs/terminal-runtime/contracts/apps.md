# Seam: apps

Provider: arbora ARBORA-OPS-R861.14
Consumer: tuig TUIG-RUNTIME-R064
Provider: arbora ARBORA-OPS-R861.21
Consumer: tuig TUIG-RUNTIME-R063

## Wire shape

The operations `apps.*` and the session of an app. One stored description holds the blocks; each front door reads it and shows or names every block.

## Refusal codes

A front door shows the code of the operation unchanged and adds none.

## Authoritative types

The description of an app in scion-sdk and the answer models of arbora own the types. A front door holds no copy.

## Test vectors

`native/tuig/tests/apps.rs` (planned).
