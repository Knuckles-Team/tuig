# Seam: what a person may do

Provider: arbora ARBORA-IDENTITY-R050.6
Provider: arbora ARBORA-IDENTITY-R050.7
Consumer: tuig TUIG-RUNTIME-R057
Consumer: tuig TUIG-RUNTIME-R058
Consumer: tuig TUIG-RUNTIME-R059

## Wire shape

`identity.self.get` takes `all` and answers `user`, `rights`, `roles`, `approver` and, with `all`, `others`: `op`, `summary` and `who` (`editor`, `administrator`, `approver`, `nobody`).

## Refusal codes

`SCOPE_REQUIRED`.

## Authoritative types

Arbora is authoritative for every right. The window keeps the last answer in memory.

## Test vectors

`native/tuig/tests/rights.rs` reads these shapes.
