# Sessions and state

Task, context and run identifiers are separate opaque server values. The native
client validates their bindings during observation. Reading `AGENT_TASK_ID` or
`--observe-task` does not reload prior turns or resume a conversation.

The former Python SQLite session store, offline queue and workspace snapshots
are retired. Arbora keeps the conversations of the window. F2 lists them, opens them
again and deletes them, and `tuig --resume` goes on with the newest one of a folder.
A conversation that is open in another window is taken over only on your word.
A conversation goes on with the model that you chose for it. When that model is not there
for you any more, tuig names it and asks you to choose before it sends anything.
No local store is introduced as a second authority.
