# Seam: the chat accounts of a person

Provider: arbora ARBORA-MESSAGING-R007.3
Consumer: tuig TUIG-RUNTIME-R049

## Wire shape

The answers carry no `value` wrapper. `messaging.links.list` takes `everybody` and answers `{links}`; a link is `{link_id, platform, account, account_id, linked_at_ms, person}`. `messaging.links.code` takes nothing and answers `{code, ends_at_ms, write}`; `write` is what the person sends to the bot. `messaging.links.remove` takes `link_id` and answers `{removed}`; arbora holds it for a confirmation, which the terminal gives after the yes of the person.

## Refusal codes

`UNAVAILABLE` with the reason `chats_not_composed` or `nobody_signs_in_here`, `PRINCIPAL_NOT_ALLOWED` for a caller that is no person, and `NOT_FOUND` for a link that the caller does not hold.

## Authoritative types

Arbora is authoritative for the code, its end and the links. The terminal keeps the code only while its panel is open.

## Test vectors

`native/tuig/tests/chat_links.rs` holds the shapes that a stand-in serves.
