# Seam: one list of conversations at every front door

Provider: arbora ARBORA-OPS-R909
Consumer: tuig TUIG-RUNTIME-R044

## Wire shape

`chats.list` takes `cursor` and `limit` (at most 100) and answers `{chats, next_cursor}`, the newest first. A chat is `{id, title, updated_at, turns, open, doors}`; `doors` names the clients that the person used, the last one first. `chats.get` takes `chat_id` and `limit` and answers `{chat}` with `messages` in the order of asking and `left_out`, the number of older messages that are not in the answer. A message is `{task_id, asked, asked_at, agent, state, answer, message}`. `chats.update` takes `chat_id` and `title`. `chats.delete` takes `chat_id`. The terminal goes on with a conversation by sending its `id` as the `contextId` of the message of `agents.run`, with `blocking` false; a message without one begins a new conversation, and the answer names it.

A write carries `Idempotency-Key`. An answer 428 `CONFIRMATION_REQUIRED` names `details.plan_ref`; the same request goes once more with the header `Arbora-Plan-Ref` and the same key.

## Refusal codes

`NOT_FOUND` for a conversation that does not exist or belongs to another person. `REVISION_CONFLICT` when a run still works or its record changed meanwhile. A request never names an owner. An arbora without these operations answers 404 to `chats.list`.

`agents.run` accepts the context of a removed conversation. The terminal therefore reads the conversation with `chats.get` before each message.

## Authoritative types

Arbora is authoritative for the list, the names and the messages. The terminal keeps only which conversation a tab shows.

## Test vectors

`native/tuig/tests/shared_conversations.rs` holds the shapes that a stand-in serves.
