# Architecture: B190

## Goal

One engine runs the loop of an issue in `work` and in cruise. The
two modes differ only in who answers a stop. Cruise runs up to N issues
at the same time and closes one at a time. All logic is in Rust. The
engine fully replaces `tmp/night/*.sh`. What the user sees is fixed in
`design.md` (decisions 1 to 21, V1 to V7, T1 to T10). This document
does not change it.

Read for it: `src/loop/work.rs`, `src/loop/cruise.rs`,
`src/loop/session.rs`, `src/loop/session_state.rs`,
`src/loop/session/process.rs`, `src/loop/close.rs`, `src/loop/status.rs`,
`src/loop/config.rs`, `loop/roles/supervisor.md`,
`loop/roles/navigator.md`, `tmp/night/*.sh`, and the cruise tests in
`tests/cli.rs` (`cruise_setup`, `loop_cruise_*`).

## Decisions

Decided by the navigator for the person (2026-12-17):

1. **One background driver process for each run.** `work ID` starts a
   driver for that issue. `navigate cruise` starts one driver for the
   cruise run of the project. A driver is a detached `blt-loop` process,
   started with `process::detach` as role sessions are today (Unix and
   Windows). It has a pid file. In a loop it reads `status`, the run
   files and the answers, starts sessions, and writes events and stops.
   The commands that wait (`navigate cruise`, `session wait ID`) and
   `answer` check the driver pid. If the driver is gone, they start it
   again. A new driver goes on from `blt-loop status ID` and the run
   files. It takes over sessions that still run (it waits for them and
   does not start them again). A run with the end mark (decision 7) is
   never started again: a wait call prints its events once (design
   decision 20), and `answer` on its issues is refused with T5
   `is not in a running run` (CA3).
2. **The close lock uses `std::fs::File::lock`** (already used in
   `src/store.rs` and `src/loop/navigate/batch.rs`; the MSRV 1.89 has
   it). One lock record for the project is in the loop state folder
   (`<state>/blt-loop/<root hash>/`). The file lock guards each read and
   change of the record. The record names the holder issue and its kind:
   a run (with the driver pid) or by hand. The lock is free when the
   record is missing; or the holder is a run or by hand and its issue
   has left the close step (`next_step_kind` is not `Close` or
   `Finish`); or the holder is a run whose driver is gone and no closer
   session of the holder runs; or the holder is an archive command
   whose process is gone. The lock is shared by `work` runs, the cruise
   run, closes by hand and archives.
3. **A close by hand takes the close lock and waits for it.** Every
   `blt-loop close ID ...` command (show the steps, `--rebase`,
   `--check-base`, `--gates-passed CHECK`, `--approve-conflict`,
   `--finish`, `--finish-conflict`) goes on when the lock is free or held
   by ID.
   When the command is free to go on and the lock is free, it takes the
   lock as `by hand`. When another issue holds it, the command waits
   (up to about 9 minutes, under the tool-call time limit of agents) and
   prints `waits for the close of ID` once. When the time ends, it
   refuses with `Next:` to run the same command again. A successful
   `--finish` or `--finish-conflict` frees a `by hand` lock. A closer
   session started by the engine passes, because its driver holds the
   lock for that issue. The archive forms (`close ID` of a closed issue
   with an uncommitted `summary.md`, and `close ID...` with several IDs)
   also commit on `main`, so they take the lock too: kind `archive`,
   holder the first ID, with the pid of the command. They wait the same
   way and free the lock when the command ends; the lock is also free
   when that process is gone (decision 2). A waiting command names the
   holder: `waits for the close of ID`. In every other way the loop by
   hand does not change (CA7).
4. **Out of scope, in other issues:** sessions of one agent at the same
   time (B192, proposed; it replaces `flock claude.lock`), peak hours of
   an agent (B186; it replaces `offpeak` in `drive.sh`), and Devin as a
   session agent (B83).
5. **Rust only.** No shell script is part of the engine or its tests.
   The scripts of the night run map to the engine like this:
   - `drive.sh` (dev, fingerprint, lead, next agent at a usage limit):
     the engine steps.
   - `queue.sh` (issues at the same time, one close at a time):
     `--parallel N` and the close lock.
   - `answer.sh` (resume a lead with the navigator's answer, then the next
     round): `session answer` for questions; the engine starts the rework
     after `answer ID rework`.
   - `closeds.sh`, `close4.sh` (closer again with `--approve-conflict`):
     a conflict is a closer question (design decision 11). The navigator
     answers it with `session answer`. The closer session resumes.
   - `record.sh` is not part of the loop (it split the history of B129).

Decided by the architect:

6. **One step function.** One function decides the next action of one
   issue from `status::next_step_kind`, the run file, the stop file and the
   answer: start a role (with its agent entry), wait, take the close lock,
   stop with a kind, or end. `work` and cruise both call it. The mode
   changes only two things: whether `changes needed` is a stop (cruise
   only), and who signs the notes (`supervisor` or `navigator`).
   `NextStep::Other` and the states of design decision 19 (proposed,
   deferred, claimed by a name that is not a loop role, an open blocker)
   give the stop `not ready` in both modes; the engine writes no
   `preparation: the issue was already claimed` note. The
   logic of `work_limit_stop` and `contract_audit_is_next` (now in
   `work.rs`) moves into the engine. The engine runs every role of the
   loop: designer, architect, contract audit, developer, extra auditors
   (all at once, then the lead) when the preparation note says
   `auditors extra`, lead, closer.
7. **State files.** Per issue, the engine keeps today's state folder
   (`run`, `roles`, `sessions/`) and adds a stop file (kind, round,
   detail lines, the answers it takes) and an answer file. Per run, an
   append-only event file holds the `Step:` and `Stop:` lines and the
   close reports. Each reader (`navigate cruise` for the cruise run,
   `session wait ID` for a work run) keeps its own read offset, so it
   prints every event since its last call. The cruise run has its own
   folder in the project state folder: run settings (`profile`,
   `parallel`, `rounds`, `started`, driver pid), the queue, and the
   events. At the end of a run the driver writes the end events (report,
   `Run ended:`, stats lines) and an end mark, and exits. The run folder
   stays until one wait call (`navigate cruise`, or `session wait ID`
   for a work run) has printed all events after the end mark; then that
   call removes it (design decision 20, CA4). A new `navigate cruise`
   with IDs first prints such an ended run, then starts a new one.
8. **`blt-loop answer`** is a new command module. It reads the stop
   file, checks the answer, keys and reason (T5), writes the note with
   `blt note ID --by supervisor|navigator` in the Root registry, writes
   the answer file, and removes the stop. The driver reads the answer at
   its next pass. The preparation note gets the auditors part
   (`auditors lead` or `auditors extra`), in the forms of design V3.
15. **Note parsers read both signers (CA1, CA2).**
    `status::preparation_note`, `RunState::contract_audit_decision` and
    `contract_audit_limit` read notes by `supervisor` and by `navigator`;
    the last one counts, as today.
    - **Where the choices are.** Every parser of a preparation note
      (`prepared_for`, `prepared_audit`, the full-note check, the auditors
      part) reads only the text between `preparation: ` and the first
      `: ` after it. The reason after that is never read. Today
      `prepared_for` (`src/loop/review_role.rs:515`) searches the whole
      note; it changes to this rule (CA2).
    - **Full note.** It names all three choices (`designer`, `architect`,
      `contract audit`), each `needed`, `not needed`, `done by hand` or
      `not asked`. `not asked` gives the same results as no choice today:
      `prepared_for` gives `not reviewed, not asked`, `prepared_audit`
      gives `not decided`. Only the engine writes `not asked`.
    - **Stops, by step** (design decision 10; the person decided
      2026-12-17 that its rule wins over the narrower V2 row `auditors`):
      - preparation step (open, or claimed by the designer, architect or
        contract auditor) and no full note: stop `preparation`, with the
        old note on the `Preparation:` line when one exists;
      - next step the developer or the lead (status `review`, or claimed
        by the developer) and no full note: stop `auditors`; its answer
        writes `designer not asked, architect not asked, contract audit
        not asked` and the auditors;
      - every step except the close step: a full note with no
        `auditors lead` or `auditors extra` gives the stop `auditors`
        (also at the preparation step, so the person answers once at the
        start); its answer writes a new full note that copies the three
        choices;
      - the close step gives neither stop.
    - For a full note with the choices in the first part, the results of
      `prepared_for` and `prepared_audit` do not change.
16. **The test that compares the modes (CA5)** runs `work` and cruise
    with the same stub agents on the same issue states and compares
    only their `Step:` and `Stop:` lines. States that must give the same
    lines: `preparation`, `auditors`, `not ready`, a role question,
    `contract by hand`, `contract audit limit`, `fingerprint`, `failed`
    (with `retry after exit code N` first), `no agent left`,
    `round limit`, and `accepted` through the closer to `closed`. The one
    named difference is `changes needed`: cruise prints its `Stop:`
    block; `work` prints no stop and the next line is
    `Step: dev ID, agent AGENT, round NN, started` of the next round.
    Headers (`Stops:` and others), `Next:` lines and note signers differ
    by design and are not compared.
9. **`status ID` at a stop** reads the stop file and prints the block and
   `Next:` (V5). With no stop file, `status` does not change.
10. **`session start ID ROLE` while an engine run holds the issue** is
    refused with `Next: blt-loop session wait ID`. A role started by hand
    is refused as today. `session start` stays for issues with no
    engine run.
11. **Usage limit and retry.** The usage-limit classifier moves from
    `cruise.rs` to its own module with no change in behavior. On a usage
    limit the engine takes the next entry of the role's list. On another
    non-zero exit it starts the same role once more in that round
    (`retry after exit code N`), then stops with `failed`. Exit 0 with
    the role's work not done stops with `failed`.
12. **Scheduling in cruise.** N places (`--parallel`, else profile key
    `parallel`, else 1). An issue at a stop or waiting for the close lock
    takes no place. An issue with a new answer goes before issues that
    have not started. Other issues keep the order of their IDs.
13. **Cruise and a `work` run on the same issue.** The engine never runs
    one issue in two runs. `navigate cruise` with an ID that has a
    running `work` run (or a running session) refuses as today
    (`has a running run or session; cruise starts no second one.`) and
    adds no ID. `work ID` for an issue in the cruise run is refused the
    same way.
14. **Dev preparation is serialized.** The creation of a worktree before
    a developer session (`prepare_dev`) runs under a short project lock
    (the same `File::lock` method). Reason: parallel `git worktree add`
    on one repository can fail on Git's own lock files.

## Approach

- `src/loop/engine.rs` (with submodules as the developer chooses) holds
  the step function, the stop kinds, the state files, the event file,
  the scheduler and the driver loop. The driver is a hidden internal
  subcommand, as `session _run` is today.
- `src/loop/close_lock.rs` (or inside `engine`) holds the close lock.
  `close.rs` calls it for the close by hand. The engine calls it before
  it starts a closer and frees it when the issue is closed with no finish
  left, or when the closer stops.
- `work.rs` keeps its checks and header, adds the `Stops:` line, and
  starts the driver instead of telling the supervisor to start roles.
- `cruise.rs` becomes the front end of V1, V6 and T1 to T3, T8 to T10:
  options, start or add, wait and print, `stop`.
- `session wait ID` prints the events of a work run (V4). For a session
  with no engine run (by hand), it does not change.
- `config.rs` reads, checks (whole number 1 to 99) and shows the profile
  key `parallel` (V7).
- Role texts `supervisor.md` and `navigator.md` and `loop/README.md`
  (`## Supervisor`, `## Navigator`) say: one engine, two modes; wait
  and answer stops; no `session start` steps. Basic English.
- The driver polls at a short interval (about 1 second) and never longer
  than the shortest sensible test wait. Waiting commands return at the
  first new stop, close or run end, or after about 540 seconds.

## Affected code

- New: `src/loop/engine.rs` (+ submodules), the answer command, the close
  lock, the usage-limit module (moved from `cruise.rs`).
- Changed: `src/loop/main.rs` (commands `answer`, the internal driver),
  `work.rs`, `cruise.rs`, `navigate.rs` (dispatch of `cruise stop`),
  `session.rs` (`session wait`, `session start` refusal, dev preparation
  lock), `session_state.rs`, `status.rs` (stop block, preparation note
  with auditors), `close.rs` (close lock), `config.rs` (`parallel`),
  `loop/roles/supervisor.md`, `loop/roles/navigator.md`, `loop/README.md`,
  `tests/cli.rs`, `tests/snapshots/usage.json` and other snapshots that
  show usage or role texts.

## Steps

1. Move the usage-limit classifier out of `cruise.rs` into its own
   module. No change in behavior; the current cruise tests pass.
2. Close lock: the lock record, its free rules, `blt-loop close ID ...`
   takes it and waits for it, `--finish` frees it. Tests: two issues, a
   close by hand waits for the other's lock; a lock of an issue that left
   the close step is free; a lock of a gone driver is free.
3. Engine core: state files, stop file, event file, step function, the
   driver process and its restart, retry and usage limit, fingerprint
   check, extra auditors then lead, closer under the close lock, report
   after a close, serialized dev preparation.
4. `blt-loop answer` (V3, T4, T5), the preparation note with auditors,
   the parsers of decision 15, the `preparation`, `auditors` and
   `not ready` stops, `status ID` at a stop (V5).
5. `work` on the engine (V4): `Stops:` line, `session wait` prints events
   and stop blocks, `changes needed` starts the rework at once, the round
   limit stops, `session start` refused while the run holds the issue,
   the ended run read once more by `session wait ID`, `supervisor.md`
   (no `already claimed` note).
6. Cruise on the engine (V1, V6, T1 to T3, T8 to T10): start, add, wait
   only, options on a running run refused, `--parallel` and profile key
   `parallel` with `config --show` (V7), `navigate cruise stop`, run end
   lines, the ended run read once more, `navigator.md` (asks the person
   at every stop until B189; keeps today's `changes needed` rule).
7. The test of decision 16, the README sections, the usage snapshots.
8. Gates of the README: `cargo fmt`, `cargo clippy -D warnings`, the full
   test suite.

## Risks and open questions

- **A close by hand left in the middle** (for example stopped at a
  conflict) keeps the lock while its issue is at the close step. Engine
  closers wait for it, with `waits for the close of ID`. The person must
  finish that close or send the issue back to rework; both free the lock.
  This is the cost of decision 3.
- **A driver that dies** leaves sessions running. The restarted driver
  must take them over and not start a role again. Tests must kill the
  driver and check this.
- **Two drivers for one run** (two waits start it again at the same
  time): starting a driver must take the run's pid file under a file lock.
- **Parallel Git work**: worktrees are separate, but `git worktree add`
  and the closer's rebase touch shared Git files. Decisions 2 and 14
  cover them; other parallel Git calls in role sessions are the agents'
  own.
- **Registry writes from parallel issues** go through `blt`, which has
  its own store lock.
- **Test time**: the engine runs in the background, so tests must wait
  on events, not on fixed sleeps, and stay unix-only as the cruise tests
  are today.
- **Size**: this is the largest change of blt-loop so far. The steps
  above keep the tests passing after each step.

## Contract audit answers

Audit 2 (`contract-audit-prev.md`): CA1 to CA7 answered by decisions 1,
2, 3, 6, 7, 15, 16 and design decisions 6, 10, 19, 20, 21.

Audit 3 (`contract-audit.md`):

- CA1: design decision 10 (designer); decision 15 (stops by step,
  `not asked`). Rule of decision 10 over the V2 row: the person's
  decision.
- CA2: decision 15 (where the choices are).
- CA3: decision 1 (an ended run is never started again); `work` end
  lines in design V4 and T8 (designer).

No open questions.
