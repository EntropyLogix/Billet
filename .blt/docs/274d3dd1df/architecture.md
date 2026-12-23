# Architecture: B268

Status: agreed with the person (`questions/01-architect.md`). The
contract is the issue description.

## Goal

The channel between navigators has one set of files for each writer, its
own settings, and shows who listens now and who has read. Basis: the issue
text and the navigator notes (small and simple; reuse the locks and the
atomic write that exist).

## Decisions

D1. Place. All channel files are in `DIR/channel/`, where DIR is the
`channel` setting. The notes layout ignores the name `channel` in shared
notes, as it ignores `files` today (`shared_files_dir` in
`src/loop/navigate.rs`), so DIR may be the shared notes directory, also a
new one. DIR must not overlap the project notes or the loop file (same
check as `validate_shared_path`).

D2. IDs. The machine ID is a short label of the system (`linux`, `macos`,
`windows`), `-`, and three random characters from `a-z0-9` (for example
`linux-k4p`), from the system random source (reuse the code of
`src/ident.rs` or `src/loop/session/process.rs`). It is made once, for all
projects of the machine, and kept in one file, `STATE/blt-loop/machine-id`
(STATE is `session_state::state_root()`, `~/.local/state`; not
`~/.config`, which people copy between machines). It does not change when
the machine gets a new name. If the person removes the file, a new ID is
made and the old writer stays in the list. Later the same ID numbers
decisions and threads of the notebook (`linux-k4p.12`); not in this issue.
The writer ID is `MACHINE-ID.H`: H is 6 hex characters of a hash of the
canonical checkout root, so two checkouts of the same name on one machine
differ (for example `linux-k4p.3f9a2c`). No file maps checkouts to IDs.

D3. Files of one writer, in `DIR/channel/`:
- `WRITER.jsonl`: its messages, one JSON object for each line: `n` (whole
  number from 1, one more than the line before), `time` (UTC, as
  `billet::clock::now_iso`), `by` (`project`, `person` or
  `person-through`), `project` (name of the checkout directory when sent),
  `text` (one line).
- `WRITER.json`: its state, one JSON object: `id`, `project`, `machine`,
  `seen` (time of its last channel command), `read` (object: writer ID to
  the last `n` it has read of that writer; its own ID too).
A reader accepts unknown fields. A writer keeps them: it copies its own
old lines byte for byte and adds the new line; it keeps unknown fields of
its state when it writes it again. Names that are not `WRITER.jsonl` or
`WRITER.json` (temp files, copies from sync tools) are not read.

D4. Writes. A writer writes only its two files, with the `write_atomic`
that exists (temp file in the same directory, then rename). All writes of
one writer go under one local lock file,
`STATE/blt-loop/navigator/writers/WRITER.lock` (file lock, as `cursor_lock`
today). There is no lock in the channel directory: no other writer writes
these files, and locks on shared or synced disks are not safe. All
processes of one writer are on one machine, so the local lock is enough.

D5. Reading and read marks. A reader reads all `WRITER.jsonl` and `WRITER.json`.
Not read for reader R: each message of writer W with `n` greater than
`R.read[W]`; of R's own file only messages with `by` = `person`. The list
is shown in order of `time`, then writer ID, then `n`. After it shows them, R sets
`read[W]` to the highest `n` it read of each W. Time is only for order;
so a wrong clock or a late file loses no message, and none shows twice.
`say` does not change read marks.
A bad line in `WRITER.jsonl` (not JSON, wrong field, `n` not one more, no
newline at the end): the lines before it count, it and the lines after it
do not, and one warning line names the file and the line. A bad `WRITER.json`:
that writer shows with its ID in place of its name, with a warning. The
other writers are not touched. Read marks of R never go past a bad line.

D6. Names. A writer shows as its project name: `Billet`. If two writers
have the same project name: `Billet (Mac)`, its machine name in brackets.
If that is still the same: `Billet (Mac, 3f9)`: the shortest start of H,
at least 3 characters, that tells them apart. Machine name: the
`machine` field (`COMPUTERNAME` on Windows, the host name on Linux and
macOS, written at each `seen`).

D7. Signatures. `navigate say TEXT` with no agent
in the environment (`session::own_agent()` is empty): `by` = `person`,
shown `person`; no `--allow` needed. `navigate say --person TEXT`:
`by` = `person-through`, shown `person, through NAME`; no `--allow`.
`navigate say [--allow] TEXT` from an agent: `by` = `project`, shown
`NAME`; `talk` works as today. A `person` message is also not read for the
navigator of its own project (the person writes to all navigators).

D8. Listening. A local lock file
`STATE/blt-loop/navigator/writers/WRITER.listen`. `inbox --wait` and
`cruise --wait` take a shared file lock on it while they run (only when
the channel is set). A check takes an exclusive lock without waiting:
if it cannot, the writer `listens now`; if it can, it lets it go at once.
The system frees the lock when the process ends, also after a kill: no
server, no timer. Only writers with that file on this machine can show
`listens now`; for the others only `seen TIME` shows.

D9. Start when the channel is not set. Only when `channel` is not set
(not `false`), and another project in the loop file has a `channel` path
or this project has a `shared` path, start and load print
`Channel: not set; ask the person (LOOP navigate channel DIR or LOOP
navigate channel --no[; other projects: DIR, ...])`. Otherwise they print
nothing about the channel. `--no` ends the line.

D9a. No Git checks. No code checks whether the ID file or channel files
are in Git, warns about it or guards it. Where the files go is the
person's choice.

D10. Settings in the person's loop file (not the local `.blt/loop.json`), key `navigator.<root>`: `shared` (as
today), `channel` (path, or `false` for `--no`), `talk` (as today),
`listen` (`start` or `always`; none means `start`). `config --show` gets
`Channel: off (not set)` / `off (refused)` / DIR and `Listen: start (not
set)` / VALUE. `say`, `inbox` and `channel` (list) refuse when `channel` is
not set or refused; the `Next:` line names the DIRs of other projects
(as `other_shared_notes`).

D11. Output.
- `say`: `Message N sent`, then `Listens now: NAME, ...` (or `none`), then
  `Reads at its next start: NAME (seen TIME), ...` (or `none`). Only other
  writers.
- `navigate channel` (no option): `Channel: DIR`, then one line for each
  writer: `- NAME[ (you)]: listens now|seen TIME, read all|N not read`.
- start and load: a `--- channel ---` section with `Channel: DIR`, one
  short `Writers:` line with the same facts as the list for other writers,
  `Not read: N`, and the messages. With `listen` = `always`, one more line:
  `Listen: always; start now in the background: LOOP navigate inbox
  --wait` (or `LOOP navigate cruise --wait` when a cruise run goes on).
- `inbox --wait` with `listen` = `always` ends with
  `Next: start LOOP navigate inbox --wait again in the background`.
- Message line: `NAME (TIME): TEXT` (NAME is the signature of D7).
The developer may change words, not the facts; snapshots fix them.

D12. `seen` is written by each channel command of the writer: start,
load, `say`, `inbox`, the list, and the start and end of each wait.

## Approach

Write `src/loop/navigate/channel.rs` again as the store: writer ID, the
two record types, read of all writers, read marks, the write lock and the
listen lock. Commands in `navigate.rs` and `cruise.rs` call it with the
channel DIR in place of the shared notes DIR.

What of the old code goes:
- `channel.jsonl` with one `seq` for all writers: `channel_path`,
  `parse_line`, `read_messages`, the 5-field check, `sender_id`.
- The cursor files `STATE/blt-loop/navigator/channels/<pair key>` and
  their lock, and the old cursor logic in `say`.
- The notes scope lock (`acquire_notes_scope`) for the channel.
- `channel_notes()` that maps the channel to the shared notes; the
  `--- shared messages ---` part of `print_shared_start`; the use of
  `shared_dir_for_root` for messages in `cruise.rs`.
Old files on disk are not read and not removed (no transition).
`read_current` and `write_current` (current shared chapter) stay; they
are not about the channel and may move to another module.

## Affected code

- `src/loop/navigate/channel.rs`: new store.
- `src/loop/navigate.rs`: commands `channel`, `listen`, `say`, `inbox`;
  start and load output; routing (`Route::Project`); layout ignores
  `channel`; overlap check for the channel DIR; usage.
- `src/loop/cruise.rs`: wait on the channel DIR; listen lock; read marks.
- `src/loop/config.rs`: `channel`, `listen`, other projects' channel
  DIRs, `config --show`, loop file check of the new keys.
- `src/loop/help.rs`, `loop/README.md`, `loop/roles/navigator.md`,
  `loop/roles/config.md`, `tests/snapshots/...`, `tests/cli.rs`.

## Steps

1. Settings: `channel` and `listen` in the loop file, `config --show`,
   the commands, the refusal with other DIRs; `shared` no longer turns on
   the channel.
2. Store: IDs, files, records, read marks, write lock, bad-file rules.
3. Commands: `say` with signatures and its output; `inbox`; the list;
   start and load section.
4. Listening: listen lock in both waits, the checks, the `Next:` line of
   `inbox --wait`, the `listen always` line.
5. Remove the old code (list above).
6. Documents, help, snapshots; the README part on two machines.
7. Tests of the issue's `Done when`, on Linux, macOS and Windows.

## Risks and open questions

- Windows: a rename over a file that another process has open fails if
  that process did not allow it. Rust opens files with share-delete, so
  blt-loop readers are safe; a sync tool may not be. The write gives a
  clear error; it does not retry without end.
- Files only grow. Accepted for now.
- Sync tools may make conflict copies; their names do not match and are
  not read.
- A lost machine ID file makes new writers; the old ones stay in the list.
- Three random characters: two machines may get the same machine ID.
  Then H must also be the same to mix two writers; the person can remove
  the ID file on one machine.
- Clock differences change only the order of display.
