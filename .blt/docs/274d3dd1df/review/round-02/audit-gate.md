# Audit: B268, round 02 (gate)

## Verdict

changes needed

## Code state

Worktree `/config/workspace/Billet-b268` matches the handoff fingerprint:
HEAD `8fd4aff378390c62092afa0aaba31b2fad8c700c`, diff `509aa6017d02`,
untracked `e69de29bb2d1`. No code was changed in the audit. Probes ran with
their own `HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME` and `TMPDIR` under
`/config/workspace/Billet/tmp/`; the probe copies were removed.

## Findings

### gate-1 (P1) Shared notes still act as the channel in start/load and in ended cruise

- Kind: normal use
- Where: `src/loop/navigate.rs:2492` (`print_shared_start` calls
  `channel::with_unread` on the shared notes directory),
  `src/loop/cruise.rs:1135` (`ended_run_read` still calls
  `shared_dir_for_root`), `src/loop/navigate.rs:519`.
- Problem: Item 4 says `shared DIR` no longer turns on the channel, and item
  10 says the old shared-channel code goes. `print_shared_start` still reads
  and consumes a channel in the shared notes directory. It runs on start and
  load. `ended_run_read` still does the same in cruise. It also writes when
  `channel` is not set at all: it creates `DIR/channel/WRITER.json`,
  `STATE/blt-loop/machine-id` and `STATE/blt-loop/navigator/writers/…lock`.
  With a separate configured channel, start/load also read from the shared
  directory and mix both directories in the same read marks. The existing
  test at `tests/cli.rs:81073-81081` asserts the old `--- shared messages ---`
  and `Unread foreign messages: 2` output on load, so it locks in this bug.
- Reproduce: in a fresh project with own `HOME`/`XDG_*`, run
  `blt-loop navigate make`, `blt-loop navigate shared shared-dir`, then
  `blt-loop navigate` (channel not set). Output contains
  `--- shared messages ---` and `Unread foreign messages: 0`; after the
  command `shared-dir/channel/linux-…json` and
  `STATE/blt-loop/machine-id` exist.
- Expected: shared notes only notes; start/load and ended cruise read only a
  configured channel directory. When `channel` is not set, no
  `DIR/channel/` file, writer state, lock or machine ID is made, and no
  shared-messages section or shared-channel message is read or marked.

### gate-2 (P1) Own `person, through` messages show to the navigator that sent them

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:525-528` (`own_person` includes both
  `person` and `person-through`).
- Problem: Item 9 says a `person` message is not read for the navigator of
  its own project; the navigator's own messages and `person, through`
  messages are not shown to itself. The code treats own `person-through`
  messages as unread. The handoff says the opposite ("CA2 done. Both `person`
  and `person-through` are unread for the navigator of their own project"),
  which contradicts the contract rule.
- Reproduce: project A navigator runs
  `navigate say --person "via A person"`, then `navigate inbox`. The output
  contains `person, through app (…): via A person`.
- Expected: own `person, through` lines are not selected for that writer;
  own navigator lines are not selected; only own `person` lines are selected.
  When shown from another writer, a `person, through` line is still shown.

### gate-3 (P1) `load` never prints or reads the channel section

- Kind: normal use
- Where: `src/loop/navigate/save.rs:2401-2402` calls `print_start` only;
  `print_start` calls `print_shared_start`, not `print_channel_start`
  (`src/loop/navigate.rs:2275-2276` is only the `start` path).
- Problem: Items 4 and 6 and D12 require start and load to print the
  `--- channel ---` section and the `Listen: always` line, and load to read
  the inbox and set `seen`. `load` prints no channel section, shows no
  Writers/Not read/messages, does not mark unread messages read and does not
  update `seen` for the channel writer. A saved-state probe with a configured
  channel printed none of `--- channel ---`, `Channel:`, `Writers:`,
  `Not read:` or `Listen:`.
- Reproduce: configure a channel with writers, save a state, run
  `blt-loop navigate load` and `grep 'channel\|Channel\|Writers:\|Not read'`.
  It prints no channel lines.
- Expected: load prints the same channel section as start (with unread
  messages consumed and read marks and `seen` updated) and the `Listen:
  always` line when set. The shared notes section must not read as channel
  (gate-1).

### gate-4 (P1) Failed channel output still advances read marks and loses messages

- Kind: forced failure
- Where: `src/loop/navigate/channel.rs:649-661` (`with_unread_info` calls
  `collect(..., true)` before `emit`; `collect` writes read marks at
  `channel.rs:553-565` before the caller writes output).
- Problem: D5 says after a reader shows messages it sets its read marks. If
  writing output fails, the message is already marked read. The old check
  "failed output must not advance cursor" still holds and was deleted from
  `tests/cli.rs`.
- Reproduce: two writers in a channel; B sends a message. Run A's
  `navigate inbox` with stdout connected to a pipe whose read end is closed
  (Python `Popen(..., stdout=PIPE); proc.stdout.close()`). Exit code is 2
  with `blt-loop: cannot write channel output: Broken pipe`. The next
  `navigate inbox` prints nothing.
- Expected: a failed output write leaves read marks unchanged; the next
  inbox shows the message again. The same rule holds for `inbox --wait` and
  any other consumer of `with_unread`/`with_unread_info`.

### gate-5 (P1) Other names in `DIR/channel/` are read as writers, and short names crash

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:403-431` (`all_writers` accepts every
  `*.jsonl` and `*.json` except `channel`), `channel.rs:462`
  (`&writer.rsplit('.').next().unwrap_or(writer)[..3]`).
- Problem: Item 2 says other names in `DIR/channel/` are not read. A stray
  `copy.json` + `copy.jsonl` is shown as writer `GhostProj` and its message
  appears in inbox/list. A very short non-writer name in a duplicate-name
  group panics: `a.json` and `b.json` with the same project and machine give
  `thread 'main' panicked at src/loop/navigate/channel.rs:462:65: end byte
  index 3 is out of bounds for string of length 1`, exit code 101, in
  `navigate channel` and `navigate`.
- Reproduce: put `copy.json` with `project: "GhostProj"` and a valid
  `copy.jsonl` in `DIR/channel/`; `navigate inbox` shows the ghost message.
  Put `a.json` and `b.json` with project `Same` and machine `m`; `navigate
  channel` panics.
- Expected: only files whose names are writer IDs in `WRITER.jsonl` /
  `WRITER.json` form are read; all other names are ignored. No input file
  name can panic a command.

### gate-6 (P2) Names do not use the shortest distinguishing hash part and can be identical

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:433-468` (`display_names` always
  takes the first three characters of the hash; when two writers have the
  same machine name and the same hash suffix, both names are identical).
- Problem: Item 5 requires the shortest part of H (at least 3) that tells two
  writers apart, and item 1 requires old writers to stay after
  `machine-id` is removed. A probe with synthetic writers
  `linux-aaa.3f9a2c` and `linux-bbb.3f9b1d` listed both as
  `app (omv, 3f9)`. After removing `machine-id` and writing again from the
  same checkout, old and new writers both listed as `app (omv, a83)`.
- Reproduce: see above; `navigate channel` prints two identical display
  names.
- Expected: with more than one writer for the same project and machine,
  compute the shortest hash prefix (at least 3 characters) that differs; if
  the hash is the same (old and new machine ID for one checkout), include
  enough of the full writer ID or otherwise show distinct names.

### gate-7 (P2) Machine name comes from the `HOSTNAME` environment variable

- Kind: rare system
- Where: `src/loop/navigate/channel.rs:84-93` (`machine_name` reads
  `HOSTNAME` on all non-Windows systems).
- Problem: On Linux/macOS the host name is not always exported as
  `HOSTNAME` (often unset in macOS shells, cron, systemd). The code writes
  `machine: "unknown"`, and overwrites a real machine name at each `seen`.
  With `env -u HOSTNAME` the probe wrote
  `{"machine":"unknown",...}` while `hostname` is `omv`; a later command with
  `HOSTNAME` set changed it back.
- Reproduce: `env -u HOSTNAME blt-loop navigate say TEXT` in a writer with
  state; read `WRITER.json`; `machine` is `unknown`.
- Expected: the `machine` field is the system host name on Linux and macOS
  (and `COMPUTERNAME` on Windows), not an optional environment variable.

### gate-8 (P2) First-use 20-message limit is skipped when `say` or the list is the first channel command

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:681-686` (`say_as` creates
  `WRITER.json`), `channel.rs:693-702` (`writer_status` calls `touch_seen`),
  `channel.rs:466-483` (`fresh` is only true when `WRITER.json` is missing).
- Problem: Item 3 says only at its very first use of a channel a new writer
  marks older messages read: it shows the last 20 of the whole list and
  `N older messages not shown`. If the first command is `say` or
  `navigate channel`, the state file is created with empty read marks and a
  later start/inbox has `fresh = false`; it shows all old messages and no
  older line. Probes: 25 messages from B; fresh C start showed 20 + `5 older
  messages not shown`, fresh F inbox showed 20 + `6 older messages not
  shown`; fresh D ran `say` first then `inbox` and showed all 25 messages
  with no older line; fresh E ran `navigate channel` first then `inbox` and
  showed all 25 with no older line.
- Reproduce: create 25 messages in a channel, make a new checkout with the
  same channel, run `say TEXT` (or `navigate channel`) first, then `inbox`.
- Expected: the first message-reading command for a new writer applies the
  last-20 rule and prints `N older messages not shown` regardless of earlier
  `say` or list commands; the skipped messages are marked read.

### gate-9 (P2) `navigate channel` list suppresses a bad-line warning for a writer JSONL

- Kind: forced failure
- Where: `src/loop/navigate/channel.rs:693-715` (`writer_status` discards
  the warnings returned by `collect`, then only rechecks `state_warning`).
- Problem: Item 3 says a bad line in one writer's file gives one warning line
  that names the file and line. `inbox` does print the warning on stderr
  (`Warning: .../….jsonl line 3: invalid JSON: …`), but `navigate channel`
  prints no warning for the same broken line. State warnings are printed,
  JSONL warnings are not.
- Reproduce: append `broken\n` to one writer's JSONL; run
  `blt-loop navigate channel` for another writer. No warning on stdout or
  stderr; `inbox` shows the warning.
- Expected: the list command prints the same warning line (naming file and
  line) while still showing the other writers and read counts.

### gate-10 (P2) `Listen: always` suggestion never names `cruise --wait` during a cruise run

- Kind: normal use
- Where: `src/loop/navigate.rs:2382-2387` hardcodes
  `b" navigate inbox --wait\n"`; there is no check for a cruise run.
- Problem: Item 4 requires start and load to print
  `Listen: always; start now in the background: LOOP navigate inbox --wait`
  or `LOOP navigate cruise --wait` when a cruise run goes on. The code has
  only the inbox form. (Load prints no listen line at all; gate-3.)
- Reproduce: set `listen always` and a channel; `blt-loop navigate` prints
  the inbox form. In a cruise run the same hardcoded line is printed.
- Expected: print `inbox --wait` normally and `cruise --wait` when a cruise
  run is active. Add the line to load too (gate-3).

### gate-11 (P2) The `Done when` tests are largely missing

The only new/changed channel test is
`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`
(`tests/cli.rs:83636-83718`, 82 lines). It has no concurrency, no wait, no
race, no no-commit check and only a few assertions. There is no new test
function; `grep` finds no test containing `machine-id`, `listens now`,
`older messages`, `person, through`, `Listen: always`, `Reads at its next
start`, `Not read:` or `Channel: not set`. Missing test cases from `Done
when` (line by line):

- two and three projects: no three-project test; the two-project test only
  sends two person messages and runs one inbox.
- two writers of the same project name, two checkouts on one machine: setup
  exists (`same-name/a/app`, `same-name/b/app`) but no assertion of the
  displayed names.
- a writer whose files say another machine: no test and no such writer
  fixture.
- each setting alone and together, `config --show`: no test sets `channel`
  alone, `listen` alone, or asserts `Channel:` / `Listen:` values;
  `Channel: off (refused)`, `Channel: DIR`, `Listen: always` are untested.
- refusals with other projects' DIRs: no test for the channel `Next:` line
  naming another project's channel DIR (only shared notes tests exist).
- start line of item 4 only in its two cases: no test contains
  `Channel: not set; ask the person` at all.
- machine ID made once and used by all projects, new one after removal: no
  test; no test checks the file path or format.
- listening and not listening after normal end and after a kill, for both
  waits: no test asserts `listens now` or its change for inbox --wait or
  cruise --wait; the two cruise waiters test does not query the list.
- read marks and counts, including own project `person` messages: only the
  single own-person inbox/empty case is tested; no channel list read counts,
  no missing-mark zero rule, no `person` versus `person-through` case.
- output of `say`, list and start, with the names of item 5: `say` is only
  asserted as `Message N sent`; no `Listens now`, no `Reads at its next
  start`, no list output, no `--- channel ---`/`Writers:`/`Not read:` start
  output, no duplicate-name formatting.
- messages in the right order; older time that comes later shown once: no
  test.
- unknown field kept in both files: only unknown field in state is
  attempted (and gate-13 shows it is not reliably tested); unknown JSONL
  field is not tested. Broken writer file: only a bare message check, no
  warning line, no broken state warning, no lines-before/after rule.
- three signatures and `--allow` rules: no `--person`, no
  `person, through`, no navigator NAME display, no `talk ask` refusal for a
  navigator, no person-without-allow case.
- old `channel.jsonl` not read: covered by the gutted test; old read
  positions not read/removed: no test.
- first use with more than 20 messages; a writer that comes later: no test.
- two waits of one writer and one message: only two `cruise --wait`
  processes are tested in `loop_cruise_two_waiters_and_one_message_return_it_once`;
  no `inbox --wait`, no inbox+cruise pair.
- first commands of several projects at the same time give one machine ID:
  no concurrency test at all.
- many `say` processes of several writers at the same time lose nothing and
  give each writer numbers 1..N: no concurrency test at all.
- Linux, macOS and Windows: all Navigator/channel tests are `#[cfg(unix)]`;
  no Windows channel test exists.

- Kind: normal use

### gate-12 (P2) Old checks that still hold were deleted with the channel test

`tests/cli.rs` lost 577 lines and gained 141; the old channel test lost 519
lines and became the 82-line test above. Checks that still hold and are now
gone:

- broken stdout/closed pipe must not advance the read mark (still in D5;
  currently fails, gate-4);
- invalid `say` text (empty, newline, control character) is refused and
  appends no record (D3; probe confirms it still works, no test);
- `inbox --wait` does not hold the notes lock or the writer/cursor lock
  while polling;
- `inbox --wait` returns at once when unread messages exist and advances the
  mark;
- when another reader wins a message while `inbox --wait` polls, the wait
  keeps waiting and does not show that message twice;
- 12 concurrent `say` processes lose no message and equal basenames get
  distinct sender IDs (now per-writer numbering 1..N);
- 8 parallel shared topic edits lose no topic;
- shared notebook edits do not commit, do not use a fake git, and leave the
  project repos clean;
- the old test's setup also checked `navigator_commit: on` does not let
  navigator edits commit; no replacement check.
- In `loop_navigator_shared_setup_refusal_config_and_compatibility`, the old
  navigator `talk is ask` refusal and `Next: say --allow` check was removed;
  the still-valid navigator rule has no test now (the new `person_say`
  assertion covers only the no-agent case).

- Kind: normal use

### gate-13 (P2) Mutant test: dropping unknown state fields is not caught

- Kind: normal use
- Where: `tests/cli.rs:83689-83706` (test picks the first `.json` file in
  `channel_dir` without matching the writer that `run(&proj_a, ["say",
  "keeps state"])` will rewrite).
- Problem: The required mutant check found an uncaught mutant. In a copy of
  the repository, `write_state` was changed to ignore its old object and
  rebuild an empty map (dropping unknown fields). Running only
  `cargo test --locked --test cli loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`
  passed (1 passed, 1018 filtered out). The test edits one arbitrary writer's
  state file; if it picks the other writer's state, the rewritten writer is
  not the edited one and the assertion still passes.
- Reproduce: apply that mutant in a copy; run the test above. It passes.
- Expected: the test edits the state file of the writer that the next `say`
  rewrites (or edits both states), so dropping unknown fields fails the
  test.

### gate-14 (P2) Agent documents and help do not match the new rules

- Kind: normal use
- Where: `loop/README.md:837-865`, `loop/roles/navigator.md:41-46`,
  `src/loop/help.rs:190`, `src/loop/text.rs:103-104` and
  `tests/snapshots/usage.json`.
- Problem:
  - `loop/README.md` still says shared notes "start and load also show ...
    unread messages" and "A navigator reads the shared inbox
    (`blt-loop navigate inbox [--wait]`)", which contradicts the separate
    channel (gate-1), and says `navigate channel DIR` "use[s] that
    directory"; the channel paragraph does not mention `say --person`.
  - `loop/roles/navigator.md` says "Neither signature is permission to push,
    release, remove or approve", but item 9 requires the role text to say the
    signature is no proof, both person forms are a wish or information from
    the person, never a permission, and those permissions are given in the
    navigator's own session. That required statement is missing.
  - `help.rs`'s `navigate say` command entry and `text.rs`'s internal forms
    omit `say --person TEXT`; `NAVIGATE_USAGE` has it, but the common help
    and usage snapshot do not.
- Reproduce: read the named lines; run `blt-loop help navigate say` and
  `blt-loop` usage output; no `--person` form.
- Expected: docs state the separate channel, no shared channel/inbox,
  the required no-proof/own-session signature rule, and all help forms show
  `say --person TEXT`.

### gate-15 (P3) Start/load `Writers:` line includes the own writer

- Kind: normal use
- Where: `src/loop/navigate.rs:2360-2370` uses `writer_status`, which lists
  every writer including own with `(you)`.
- Problem: Item 6 and D11 say the start/load `Writers:` line has the same
  facts for the other writers. Probe start output:
  `Writers: app (omv, 898) (you): seen …, read all, app (omv, 91c): seen …,
  read all`.
- Reproduce: two writers in a channel; run `navigate` start as one.
- Expected: start/load `Writers:` lists only other writers; the
  `navigate channel` list still lists all writers with `(you)`.

### gate-16 (P3) `config --show` shows `Listen: start` for an unset value

- Kind: normal use
- Where: `src/loop/config.rs:2344-2349`.
- Problem: D10 defines `Listen: start (not set)` / `VALUE`, and item 4 says
  it shows `Listen:` as it shows `Shared notes:` and `Talk:` (which mark
  unset). Probe default output is `Listen: start`.
- Reproduce: fresh loop file; `blt-loop config --show | grep Listen`.
- Expected: `Listen: start (not set)` when missing; `Listen: start` or
  `Listen: always` when set.

### gate-17 (P3) Cruise waits do not update `seen` and ended-run `cruise --wait` holds no listen lock

- Kind: normal use
- Where: `src/loop/cruise.rs:730-755` (`wait_for_reason`),
  `src/loop/cruise.rs:836-875` (`wait_cruise`) call `hold_listen` but never
  `touch_seen`; `src/loop/cruise.rs:1188` (`read_ended_run` with `--wait`)
  calls `wait_end_return` without `hold_listen`.
- Problem: D12 requires `seen` to be written at the start and end of each
  wait, and item 6 says `listens now` is true while `cruise --wait` runs on
  this machine. Starting a cruise wait with an existing writer state leaves
  `seen` unchanged; an ended-run cruise wait does not hold the listen lock.
  (Code read; not exercised with a live cruise run in this audit.)
- Reproduce: configure a channel, create writer state, start an active
  `navigate cruise --wait`, inspect `WRITER.json` `seen` and run
  `navigate channel` from another project; for an ended run, the same check
  during `navigate cruise --wait`.
- Expected: both cruise wait paths write `seen` at wait start and end and
  hold the listen lock for the whole wait, including the ended-run wait.

### gate-18 (P3) Handoff omits the required Windows-target check, which fails on a pre-existing test line

- Kind: rare system
- Where: `tests/cli.rs:80075` (`loop_local_file_blt_check_and_git_rules` is
  not `#[cfg(unix)]` but calls `git_repo`, which is `#[cfg(unix)]`).
- Problem: The round-02 dev note requires `clippy` also for the Windows
  target and its result in the handoff. The handoff `Checks run` has no
  Windows command. Running
  `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
  fails with E0425 at `tests/cli.rs:80075`. The same line is in `HEAD` on
  `main`, so it is pre-existing, but the handoff records "Unrelated problems
  recorded: None".
- Reproduce: run the Windows clippy command above on the branch or on
  `main`.
- Expected: record the failed/absent Windows check in the handoff (or fix
  the pre-existing cfg line if within the task); Linux gates alone are not
  the whole requested check set.

## Verified claims

- Reproduced probes in `HOME`/`XDG_*` temp dirs (all removed):
  - start with shared-only, no channel: prints `--- shared messages ---` and
    creates `shared/channel/…json`, `STATE/blt-loop/machine-id` and writer
    lock (gate-1).
  - channel set, two projects: `say` output has `Message N sent`,
    `Listens now:` and `Reads at its next start:`; signatures `person`,
    `person, through NAME`, `NAME`; own `person` read by own navigator, own
    `person-through` wrongly shown (gate-2).
  - `navigate channel` list shows `(you)`, `seen TIME`, `read all` / `N not
    read`, and `listens now`; wait start/end/kill changes `listens now`;
    two `inbox --wait` of one writer with one message consume it once
    (works); `inbox --wait` with `listen always` prints the Next line; with
    `listen start` it does not (works).
  - 25-message first use: direct `start`/`inbox` showed last 20 and older
    count; first `say` or list then `inbox` showed all 25 (gate-8).
  - machine-id: one file `linux-75b`, shared by two projects, new
    `linux-7b0` after removal with old writers still in the list (works);
    older-time-late message sorted and shown once (works); invalid say text
    refused without append (works); unknown JSONL field preserved (works);
    broken JSONL warning in inbox names file and line, list drops warning
    (gate-9); bad state shows writer ID and warning (works).
  - stray names read as writers and short names panic (gate-5); name
    collisions produce identical names (gate-6); `HOSTNAME` unset writes
    `unknown` (gate-7); config shows `Listen: start` (gate-16); refusals
    with other projects' channel DIR and overlap refusals work; start
    `Channel: not set; …` line appears with shared notes or another
    project's channel and not otherwise (works).
  - failed stdout (broken pipe) still advances read marks (gate-4).
- Checks run:
  - `cargo fmt --all -- --check` passed.
  - `cargo clippy --locked --all-targets -- -D warnings` passed (Linux).
  - `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
    failed at `tests/cli.rs:80075` (pre-existing, gate-18).
  - `cargo test --locked -q` passed: 1018 CLI tests passed (1 ignored), 23
    `loop_prompts` tests passed, other suites passed.
- Previous round 01 rework items:
  - all 13 failing tests from round 01 now pass (full suite green) — yes;
  - a test for the new behavior — mostly absent (gate-11);
  - old checks that still hold kept — false (gate-12);
  - item 9 own `person-through` rule — false (gate-2);
  - nothing written when channel is not set — false (gate-1);
  - probes in own XDG — handoff says so; audit probes used own dirs;
  - Linux gates pass; Windows check absent/failing (gate-18).
- Contract audit CA1-CA4 status:
  - CA1 first-use rule: works for direct start/inbox; fails after say/list
    first (gate-8).
  - CA2 resolved by item 9, not by the old CA2 wording: code implements the
    old wording and shows own person-through (gate-2).
  - CA3 two waits: same-writer two `inbox --wait` probe consumes one message
    once; existing two-cruise-wait test exists; output-failure ordering bug
    remains (gate-4).
  - CA4 machine ID: code uses create-new temp + hard-link; one ID shared by
    all projects and new after removal confirmed by probe; no concurrency
    test exists (gate-11).
- Mutants:
  - One mutant was made in a temporary copy: `write_state` drops unknown
    state fields. It was not caught by
    `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`
    (test passed; gate-13).
  - Points checked by probes need no mutant: machine ID creation/removal,
    listener lock end/kill, read marks/order, first use, broken output,
    stray names, bad-line warning, shared-channel coupling, stray/write
    behavior.
  - Points about text, documents, configuration and help need no mutant
    (gate-14, gate-16, gate-18); the `Writers:` line and cruise wait checks
    are small output/state paths (gate-15, gate-17).

## Not verified

- macOS runtime behavior was not run here; only Linux was executed.
- Windows runtime tests were not run; all Navigator/channel tests are
  `#[cfg(unix)]`. The Windows target clippy failure is above.
- Concurrent creation of `machine-id` by several first commands was read
  from code (hard-link winner) but not stress-tested with parallel
  processes; the Done when test is absent (gate-11).
- Many concurrent `say` processes of several writers were not run in this
  audit; code uses one local writer lock and read-modify-write of its own
  file, but the Done when test is absent (gate-11).
- Live `cruise --wait` `seen` and listen-lock behavior was read from code,
  not observed with an active run (gate-17); what would confirm it: start a
  cruise run with an existing channel writer, read `seen` before/during/after
  the wait and run `navigate channel` from another project.
