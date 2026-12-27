# Native features

## Work in a folder

`tuig` in a folder opens a conversation about it at the Arbora of `AGENT_URL`.
`tuig FOLDER` opens another folder, `--resume` goes on with the newest conversation of
the folder, and `--prompt TEXT` says something first. Write a message and press Enter.
Alt+Enter starts a new line. A message that you send during a turn waits for its end.
Escape stops the turn, and Ctrl+C at rest leaves.

The model can read, list and search the folder without a question. Each edit shows
its diff and each command its line, folder and dangers, and both run only after your
yes. Tab goes to the question, or click an answer. Nothing is chosen before you choose,
and typing a message never answers. "Yes, in this session" covers plain edits inside the
folder until the session ends. It never covers commands or files with secrets. A path
outside the folder is refused with `PATH_OUTSIDE_ROOT`. A file that changed after you saw
the diff is not overwritten. A call of a connector that needs your word shows the whole
call. When only the page of Arbora can decide, the step shows the address of exactly this
question, and the turn goes on by itself afterwards.

When the connection breaks, `tuig` makes it again and loads the conversation from Arbora.
Nothing is sent a second time. An effect whose outcome nobody knows is named.

## Conversations, models and actions

| Key | What it does |
| --- | --- |
| Ctrl+T, Ctrl+W | Open and close a tab |
| Alt+Left, Alt+Right, Alt+1 to Alt+9 | Go to a tab |
| F2 | Earlier conversations: open, search, delete |
| F3 | Choose the model from the list of Arbora |
| F4 | Bypass of approvals: see it, use it here, end it |
| F5 | Take a yes for the session back |
| F6 | Next colours |
| F7 | Open another folder |
| Ctrl+P or `/` | Every action by its name |
| `@` | Name a file of the folder |
| Ctrl+O | Open the last details |
| Ctrl+Y | Copy the last answer |
| Page Up, Page Down, wheel | Read back |
| F1 | Every key |

A click does the same as the key. A tab shows whether its conversation works, waits for
you or failed, and the title of the terminal says who waits.

Answers are drawn as rich text: headings, lists, tables, quotes and code with colours.
A link shows its real address, and a picture is named and never fetched. Control
characters of the model are taken out.

## Bypass of approvals

Arbora can answer for you for a time. It is switched on only at the page of Arbora, after
a fresh sign-in there. F4 shows the address, what the mode covers and what it never covers.
Each window asks you once before the mode counts in it, and shows it the whole time. One
key ends it everywhere. The bounds of the folder stay.

## Without a window

`--headless --prompt TEXT` submits one text task and prints unary snapshots.
`--observe-task TASK_ID` prints the state of a task and never cancels it.

## The window in another program

`tuig --pipe [FOLDER]` runs the same window for a program that draws it. The program reads
lines of JSON from standard output and writes lines of JSON to standard input. A line
from Tuig has a `kind`:

| `kind` | Holds |
| --- | --- |
| `state` | The tabs with their state and question, the open list, the bypass, a short message. |
| `entries` | The changed entries of the shown tab: `parts` holds pairs of a place and an entry. `whole` says that the older ones are gone. |
| `back` | A message that never arrived, for the message box. |
| `copy` | Text for the clipboard. |
| `files`, `credential` | The answer to such a wish, with its `number`. |

A line to Tuig has a `do`: `say`, `answer`, `stop`, `take`, `show` and `close` name a `tab`.
`open` names a `folder`. `act` names an action of the window. `choose`, `delete` and
`filter` work in the open list. `accept`, `off`, `look` and `dismiss` belong to the bypass
and the panels. `files` and `credential` ask, and `quit` ends. Tuig also ends when the
program closes its end.

## One-shot tool tasks

`tuig --one-shot` reads one JSON object from standard input. It needs `operation`
and `parameters`. It may carry `idempotency_key` and `preapproval_ref`. Tuig
submits one governed tool task through Arbora and prints its lifecycle, output
and evidence. It never sends a retry. Ctrl+C detaches and does not cancel the task.

Tuig refuses before submission when the Agent Card lacks the tool-task extension.
A preapproval counts only when Arbora attests it for the same task and it has not
expired. Without that attestation, the permission prompt stays in force and an
input-required task ends the command with an error. The `--override` flag grants
nothing here and cannot be combined with `--one-shot`.
