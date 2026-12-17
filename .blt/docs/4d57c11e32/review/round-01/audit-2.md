# Audit: B190, round 01 (2)

## Verdict

changes needed

## Code state

The blt-loop header says `Code: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 77c3dac653eb untracked e69de29bb2d1)`. I changed no worktree file.

## Findings

### 2-1 (P1) session wait on an issue in a cruise run starts a work driver and duplicates roles

- Kind: normal use
- Where: `src/loop/session.rs:1360` (`session_wait`), `src/loop/engine.rs:668` (`ensure_work_driver`), `src/loop/engine/driver.rs:358` (`drive_issue`).
- Problem: `session_wait` sends every engine run to `wait_work`, also `kind=cruise`. `wait_work` calls `ensure_work_driver` when `<state>/driver.pid` is missing, and `ensure_work_driver` does not check `run_kind()`. On an issue in a cruise run, `session wait ID` starts a second `_engine work ID` driver for the same issue. Both drivers process the same sessions and start the same roles again. `session start ID ROLE` refused for an engine run gives `Next: blt-loop session wait ID`, so the tool's own `Next:` leads here.
- Reproduce: in a temp copy, cruise run with one prepared issue and `CRUISE_SLEEP=dev:6`, `BLT_LOOP_WAIT=1`; call `session wait ID --timeout 1`: `<state>/driver.pid` appears and wait prints `running`. With `CRUISE_SLEEP=dev:2`, let the probe finish: `cruise-calls` has `dev claude B1` once, `lead claude B1` twice and `closer claude B1` twice; output has two `Step: lead B1, agent claude, round 01, accepted` lines, two `Step: closer B1, agent claude, round 01, closed` lines, 5 sessions in the report and two commit lines.
- Expected: `session wait` for an issue in a cruise run starts no work driver and no second run for that issue. It waits on the events of the cruise run (or refuses without starting a process). One session per role step and one report.

### 2-2 (P2) A stopped issue stays in the cruise queue and cannot be added again

- Kind: normal use
- Where: `src/loop/cruise.rs:409` (add path checks `queue.contains`), `src/loop/cruise.rs:626` and `:650` (`stop_command` keeps the queue and writes `state=stopped`), `src/loop/engine/driver.rs:133` (`tick_cruise` reads the queue).
- Problem: V6 and V3 say `navigate cruise stop` and the answer `stop` take the issue out of the run. The ID stays in the queue and only the issue state becomes `stopped`. `navigate cruise ID` then prints `Already in the run: ID` and starts nothing. Also by code read: after the stop, `work ID` passes the cruise refusal at `src/loop/work.rs:272` (state is not `running`); the new work run sets state `running`, and the cruise driver still has the ID in the queue, so it drives the issue too.
- Reproduce: probe with two prepared issues, `navigate cruise B1 B2` with `CRUISE_SLEEP=dev:5`, `BLT_LOOP_WAIT=1`; `navigate cruise stop B1` prints `Stopped: B1 (dev, round 01, session ended)` and `Next: run blt-loop navigate cruise again`; then `navigate cruise B1` with `BLT_LOOP_WAIT=1` prints first `Already in the run: B1` and `B1  stopped`; B1 does not start.
- Expected: a stopped issue is no longer in the active run. `navigate cruise ID` adds it again and starts it. The cruise driver never drives it while it is stopped. `work ID` and cruise refuse each other for an issue in a live run.

### 2-3 (P2) A new cruise run after reopen prints no close report and a stale stats line

- Kind: normal use
- Where: `src/loop/engine.rs:572-585` (`reset_issue_state`), `src/loop/engine/driver.rs:523` (report only when no `reported` marker), `:314-317` (end line uses the old `statsline`).
- Problem: `reset_issue_state` clears `stop`, `answer`, `engine`, `events`, `end`, `driver.*` and `sessions`, but not `reported`, `statsline` and `stopped` (compare `session::new_run` at `src/loop/session.rs:360-377`, which clears them). After a close and reopen, the next cruise run finds the old `reported` marker and appends no report; the end line uses the old `statsline`.
- Reproduce: probe: close B1 in a cruise run; `blt reopen B1 --reason again`; run cruise B1 again. The second output has `Step: closer B1, agent claude, round 02, closed`, `Commit: ...`, `Run ended: 1 issue: 1 closed, 0 stopped`, `Closed B1: 1 review round, 3 sessions, wall time 0s`, and no `Run of B1:` report text.
- Expected: every close appends the `blt-loop report ID` output and writes the stats line of the current run. A new cruise run clears `reported`, `statsline` and `stopped`.

### 2-4 (P2) session stop on an engine run writes a failed stop block

- Kind: normal use
- Where: `src/loop/session.rs:1608-1625` (`session_stop` sets state `stopped` after it kills the sessions), `src/loop/engine/driver.rs:588-705` (`process_completed`), `src/loop/engine.rs:878-931` (`wait_work`).
- Problem: `session stop ID` kills the sessions and writes `exit` and then `state=stopped`. A driver tick between the kill and the state write sees the session as ended with no work, appends `Step: ROLE ... not done` and `Stop: ... failed`, and writes a stop file. `status ID` and `session wait ID` then show a `failed` stop with `Next: blt-loop answer ...` lines, but `answer` refuses because the run is no longer running.
- Reproduce: probe O: work run with one prepared issue and `CRUISE_SLEEP=dev:4`; `session wait ID --timeout 1` shows `Step: dev ... started`; `session stop ID` prints `Stopped: 01-dev` and `The run of B1 is stopped`; `session wait ID --timeout 3` prints `Step: dev B1, agent claude, round 01, not done`, `Stop: B1 round 01: failed`, the log line and `Next: blt-loop answer B1 again --reason TEXT, or ...`; `status B1` prints the same failed block. The same step/stop appeared when I stopped a cruise closer with `session stop` in probe F.
- Expected: a run stopped with `session stop` records the stopped issue and ends without a `failed` stop block or answer lines for a role the person stopped. End lines show the stopped issue.

### 2-5 (P2) A failed blt rework in work mode loops forever with no stop

- Kind: forced failure
- Where: `src/loop/engine/driver.rs:581-582` (`process_completed` work changes needed), `:1008-1009` (`decide_and_act` Lead branch), also `:432` (`process_answer` rework). All ignore the error of `engine::run_blt`.
- Problem: if `blt rework` fails, the issue stays in `review` with decision `changes needed`. The next tick enters the work changes-needed branch, calls `blt rework` again and returns `Ok(())` with no event and no stop. The driver repeats this every 100 ms. `session wait` returns `running` with only the old steps; the run is stuck and spawns `blt rework` in a tight loop.
- Reproduce: probe K: work run on a prepared issue with `--rounds 2` and `CRUISE_VERDICT_R01=changes needed`; put a `blt` wrapper in PATH that forwards all commands but exits 2 for `rework`. `work ID`, then `session wait ID --timeout 3` with `BLT_LOOP_WAIT=1`: output ends with `Step: lead B1, agent claude, round 01, changes needed`, `running`, `Next: blt-loop session wait B1`; the wrapper log has 26 `rework` calls in about 3 seconds; no `Stop:` line.
- Expected: a failed `blt rework` stops with `failed` (with an error or log line), like other failed steps. It does not retry silently in a tight loop. A failed rework after an answer is reported and does not drop the answer.

### 2-6 (P2) No test: an issue with a new answer goes before issues that did not start

- Kind: normal use
- Where: `tests/cli.rs` (no test); code `src/loop/engine/driver.rs:207-211`. Contract: visible behaviour and README Navigator "an issue with a new answer goes before issues that did not start".
- Problem: a mutant that replaces the candidate sort key `(if answered { 0 } else { 1 }, idx)` with `idx` alone survives the full product test suite (`cargo test --test cli`, added probe tests filtered out: 675 passed, 0 failed, 1 ignored). No test checks this rule.
- Reproduce: apply that mutant in a temp copy and run the full cli suite; all tests pass.
- Expected: a test with a full place limit, an issue with a new answer and an issue that did not start, and an order where the answered issue has the larger index, shows the answered issue starts first.

### 2-7 (P2) No test: a conflict at close is a question of the closer

- Kind: normal use
- Where: `tests/cli.rs` (no test); code `src/loop/engine/driver.rs:485-507`. Contract: design decision 11, V2 `question of the ROLE`, visible behaviour "a conflict at close stays a closer question".
- Problem: a mutant that adds `&& role != "closer"` to `if question_pending` (so a closer question becomes `not done` + `failed`) survives the full cli suite (675 passed, 0 failed, 1 ignored). No test starts a closer question in the engine. Probe J showed the current code does write `Stop: B1 round 01: question of the closer`, and `session answer` resumes the closer and closes; that behaviour has no test.
- Reproduce: apply that mutant in a temp copy and run the full cli suite; all tests pass.
- Expected: a test where the closer writes a question (a conflict key), the stop kind is `question of the closer` with the `session answer` command, and after `session answer` the closer resumes and the issue closes.

### 2-8 (P2) No test: auditors stop for a review issue with no full preparation note

- Kind: normal use
- Where: `tests/cli.rs` (no test); code `src/loop/engine/driver.rs:845-861`. Contract: design decision 10 and visible behaviour "next step the developer or the lead, after preparation (status review, or claimed by the developer), with no full note ... stop auditors".
- Problem: a mutant that removes the `issue.status == "review"` condition (keeps only claimed by `dev`) survives the full cli suite (675 passed, 0 failed, 1 ignored). The existing test covers only `claimed by dev` (`loop_engine_auditors_after_preparation_and_first_part`).
- Reproduce: apply that mutant in a temp copy and run the full cli suite; all tests pass.
- Expected: a test with an issue in `review`, no full preparation note (for example the old note `preparation: the issue was already claimed`), stops with `auditors`, and its answer writes `designer not asked, architect not asked, contract audit not asked` and the auditors.

### 2-9 (P2) No test: the go-to-dev answer

- Kind: normal use
- Where: `tests/cli.rs` (no test); code `src/loop/answer.rs:269-270`. Contract: V3 answers and visible behaviour "`blt-loop answer` answers every stop ... one-more-audit, go-to-dev ... It writes a note ... in the forms of V3".
- Problem: a mutant that writes `contract audit: one more audit: REASON` for a `go-to-dev` answer instead of `contract audit: go to dev: REASON` survives the full cli suite (675 passed, 0 failed, 1 ignored). The stop block text with `go-to-dev` is tested, but no test calls `answer ID go-to-dev`. Probe I showed the current code writes the right note and starts the developer; that behaviour has no test.
- Reproduce: apply that mutant in a temp copy and run the full cli suite; all tests pass.
- Expected: a test that answers `go-to-dev` at a `contract audit limit` stop, checks the note text, and checks that the developer starts.

### 2-10 (P2) No test: close commands other than show and finish take the lock when it is free

- Kind: normal use
- Where: `tests/cli.rs` (no test); code `src/loop/close.rs:1665` (`--finish`/`--finish-conflict`), `:1726` (`--rebase`/`--approve-conflict`), `:1783` (`--check-base`/`--gates-passed`). Contract: visible behaviour "every `blt-loop close ID ...` command ... takes the close lock when it is free".
- Problem: a mutant that removes `take_close_lock` from `close_finish` survives the full cli suite and the `loop_prompts` snapshots (all pass). The tests always run `blt-loop close ID` (show) first, which creates the by-hand lock record; `--finish` and the other forms find the record of the same ID and then `release_by_hand` clears it. No test starts `--finish`, `--finish-conflict`, `--rebase`, `--approve-conflict`, `--check-base` or `--gates-passed` with no lock record, and no test has another issue hold the lock while one of these runs.
- Reproduce: apply that mutant in a temp copy and run `cargo test --test cli -- --skip probe_` and `cargo test --test loop_prompts`; all pass.
- Expected: a test for each close form that starts with a free lock (and one held by another issue) and checks the lock record kind `by hand`, holder ID, wait line or timeout.

### 2-11 (P2) No test: archive close forms wait for the close lock

- Kind: normal use
- Where: `tests/cli.rs` and `tests/snapshots/loop/**` (no contention test); code `src/loop/close.rs:1616-1621` (`archive_close_locked`), `src/loop/close_lock.rs:190-246` (`acquire_wait`). Contract: visible behaviour "the archive forms ... take the lock for the time of the command, with the first ID as holder, wait the same way, and free it at the end; their lock is also free when the command's process is gone".
- Problem: a mutant in `acquire_wait` that returns `Ok(())` for `kind == "archive"` after writing the record, without looking at the holder or waiting, survives `cargo test --test cli archive -- --skip probe_` and `cargo test --test loop_prompts` (23 passed). Existing archive tests and snapshots only run archive closes with a free lock. No test checks the wait line, the timeout refusal, the record kind `archive` with the first ID as holder, or the free rule when the archive process is gone.
- Reproduce: apply that mutant in a temp copy and run the archive cli tests and `loop_prompts`; all pass.
- Expected: a test where issue A holds the close lock and an archive close of B1 (single and multiple IDs) prints `waits for the close of A`, times out with `Next:`, waits until the lock is free, and holds/clears a record with kind `archive` and holder B1.

### 2-12 (P2) No test: close lock free when the engine driver is gone

- Kind: normal use
- Where: `tests/cli.rs` (no test); code `src/loop/close_lock.rs:118-121` (`record_free`, kind `run`). Contract: architecture decision 2 and visible behaviour "A lock is free when ... its engine is gone and no closer session of it runs".
- Problem: a mutant that makes the `run` branch return `false` whenever the issue is at the close step (instead of `!pid_running` and `!closer_session_running`) survives the full cli suite (675 passed, 0 failed, 1 ignored). Tests free engine locks by letting the driver finish or by rework; no test kills a driver that holds the close lock and then lets another closer go on.
- Reproduce: apply that mutant in a temp copy and run the full cli suite; all tests pass.
- Expected: a test where an engine closer has the close lock, its driver is killed and no closer session runs; another close then takes the lock without waiting.

### 2-13 (P2) No test: worktree preparation runs one at a time

- Kind: normal use
- Where: `tests/cli.rs` (no test); code `src/loop/session.rs:664-714` (`prepare_dev`, `dev-prepare.lock`). Contract: visible behaviour "Two issues in parallel that both need a new worktree for the developer both get one (worktree creation runs one at a time)" and architecture decision 14.
- Problem: a mutant that removes the `dev-prepare.lock` file and its `File::lock` survives `loop_engine_cruise_parallel_and_stop` (the test for this point). The test checks that both worktrees exist, not that the preparations do not overlap; two concurrent `git worktree add` calls can pass in a normal run.
- Reproduce: apply that mutant in a temp copy and run `loop_engine_cruise_parallel_and_stop`; it passes in 2.4 s.
- Expected: a test that makes the two developer preparations overlap (for example a slow `blt-loop dev` preparation, or a check of the lock) and fails without the serialization. A second mutant that skips `prepare_dev` is caught by the same test.

### 2-14 (P3) An empty or invalid stop file leaves the run stuck at the stop

- Kind: forced failure
- Where: `src/loop/engine.rs:216-220` (`read_stop` returns `None` for bad JSON) and `src/loop/engine/driver.rs:250-252` (`issue_at_stop` checks only that the file exists).
- Problem: `status`, `answer` and wait use `read_stop`; the driver only checks `stop_path(state).is_file()`. If the stop file is empty, truncated or not tool JSON, the readers see no stop, but the driver thinks the issue is at a stop and does not decide again. `answer` refuses `has no stop to answer.` and the run cannot go on.
- Reproduce: probe H: cruise run to the `preparation` stop; write 0 bytes to `<state>/stop`; `status B1` prints no `Stop:` block and `Next: blt-loop dev B1, optionally ...`; `answer B1 stop --reason x` prints `blt-loop: B1 has no stop to answer.`; the driver still does not drive the issue.
- Expected: an unreadable or invalid stop file is treated as missing (the driver writes the stop again) or refused with a clear recovery path. A run does not stop without an answerable block.

### 2-15 (P3) A missing or empty cruise queue leaves a run that cannot end or be stopped

- Kind: forced failure
- Where: `src/loop/cruise.rs:546-562` (start writes settings before queue, not atomically), `:378` (`run_exists` checks only settings), `:600-712` (`stop_command`), `src/loop/engine/driver.rs:150-152` (`tick_cruise` returns `true` on an empty queue without end events or end mark).
- Problem: a crash between `write_settings` and `write_queue`, or an empty/lost queue file, leaves a run folder with settings and no queue. `navigate cruise` sees a running run, starts a driver that exits at once without an end mark, waits for its timeout and prints `Issues:` and `Next: run ... again`; every call repeats. `navigate cruise stop` finds no targets and prints `Next: none`, but does not end or remove the run. Only adding an ID again or deleting the state folder recovers.
- Reproduce: probe M: cruise B1 with dev sleep; kill the driver; delete `<hash>/cruise/queue` (the state a crash after settings leaves); `navigate cruise` with `BLT_LOOP_WAIT=1` prints `Issues:\nNext: run blt-loop navigate cruise again`; `navigate cruise stop` prints `Next: none`; the settings file still exists; `navigate cruise` repeats the same output.
- Expected: a run start is all or nothing (or an empty/missing queue ends the run with end events and `Next: none`); `navigate cruise stop` clears a run with no active issues. No run folder stays stuck.

### 2-16 (P3) Some answer refusal texts are not in design T5

- Kind: normal use
- Where: `src/loop/answer.rs:139`, `:172`, `:195`, `:227`, `:246`, `:252`, `:280`; design T5 at `.blt/docs/4d57c11e32/design.md:337-344`. Issue text: "What the user sees (commands, step lines, stop blocks, answers, texts) is in `.blt/docs/4d57c11e32/design.md`."
- Problem: the code prints texts that T5 does not list: `changes needed takes no keys.`, `{key} is not a prepare key; ...`, `auditors=X is not valid; use lead or extra.`, `prepare needs auditors=lead or extra.`, `the stop of ID (...) is a question of a role; use session answer.` and `could not write the note for ID.` A test locks one of them in (`tests/cli.rs:56844`).
- Reproduce: at a `changes needed` stop, run `blt-loop answer B1 rework foo=bar --reason x`: stderr has `blt-loop: changes needed takes no keys.`; design T5 has no such line.
- Expected: design T5 lists these refusal texts, or the code uses the texts of T5.

## Verified claims

- Gates in `/config/workspace/Billet-b190`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` pass (lib 14, blt-loop unit 62, cli 678 passed 1 ignored, loop_prompts 23 passed).
- Handoff claims: I read the named tests and ran the full suite. The mode test, restart test, parallel/profile tests, close-lock tests, preparation/answer tests, not-ready tests, retry/failed tests, fingerprint test, contract/extra roles tests, cross-mode refusal test, session-start refusal test, status stop-block tests and README/role snapshots all pass. Cross-mode no-ID-add on the add path is true by code read (`cruise.rs:409-437` checks all IDs before `append_queue`).
- Files (missing, unreadable, not made by the tool, empty): empty/invalid stop file checked by probe H (finding 2-14); missing/empty cruise queue checked by probe M (finding 2-15); missing stop file gives `has no stop to answer.` (existing test and probe H); a malformed `close.lock` record is treated as missing by `record_free`/`read_record` and overwritten (code read); a missing handoff gives the fingerprint stop with `(missing)` (code read in `fingerprint_stop`).
- A tool or command failing in the middle of a change, all or nothing: probe L shows a failed note write in `answer` refuses (`could not write the note for ID.`), leaves the stop file and writes no answer file (good). Probe K shows a failed `blt rework` loops silently (finding 2-5). Start is not all or nothing (finding 2-15).
- Parallel work, other loops and other issues changing main: probe E with two accepted issues in one cruise run (`--parallel 2`, `CRUISE_SLEEP=closer:1`) prints `Step: closer B2 ..., waits for the close of B1` and then closes both one after the other. Close lock record is one file per project and shared by `work` runs, the cruise run, closes by hand and archive forms (code read). Registry writes go through `blt` with its own store lock (code read). Probe A2 shows a parallel second driver on one issue from `session wait` (finding 2-1).
- Repository (submodules, nested checkouts, renames, long histories): not used here, because the change puts state and the close lock under the existing per-root state folder (`session_state::root_hash(root)` from `git hash-object` of the root path) and does not read submodules, nested checkouts or git history; a rename of the root changes the state folder as it does for existing runs. Worktree creation uses the existing `worktree_add` path (and serialization has no test, finding 2-13).
- System (other OS, other git version, long paths, a file system that ignores letter case): not used here beyond this Linux host. Engine tests are unix-only as the cruise tests were. The change uses `std::fs::File::lock` (MSRV 1.89) and the existing `process::detach`; Windows, long paths and case-insensitive file systems are not verified.
- A run started again or stopped in the middle: the restart test passes for `work` and cruise and starts no second dev session; probe D kills the cruise driver at a stop and `answer` starts it again and closes the issue; probe O shows `session stop` writes a failed stop (finding 2-4); missing queue after an interrupted start leaves a stuck run (finding 2-15).
- Mutants: I made mutants in a copy in `/tmp` and ran only the tests for the point; the copy is deleted.
  - Caught: mode parity (`M1`, `loop_modes_same_steps_and_stops`); background start for work (`M2`) and cruise (`M3`); restart takeover (`M4`); ended-run wait (`M5`); cruise add/options refusal (`M6`); work refusal of a cruise issue (`M7`); parallel limit (`M9`); config `parallel` check (`M10a`) and show (`M10b`); waiting closer takes no place (`M_waiting`); engine closer lock (`M12`); by-hand wait/timeout (`M13`); finish frees lock (`M14`); lock free when the issue leaves the close step (`M15`); preparation note first `: ` (`M19`); full note needs three choices (`M20`); auditors parser (`M21`); close step gives no stop (`M22`); answer auditors choices (`M23`), prepare words (`M24`), signer (`M25`); navigator preparation note is read (`M26`); not-ready blocker (`M27`); usage limit next agent (`M28`); retry (`M29`); usage classifier (`M42`); fingerprint stop (`M30`); extra auditors (`M31`); designer needed (`M32`); navigate-stop sessions (`M34`); answer wrong answer (`M35`), missing reason (`M36`), keys on other stops (`M37`); status stop block (`M38`); end stopped rows (`M39`); session-start refusal (`M40`); dev preparation skipped (`M44b`).
  - Survived (findings): answered-issue priority (`M11` -> 2-6); closer question stop (`M33` -> 2-7); auditors stop for review with no full note (`M41` -> 2-8); go-to-dev answer note (`M48` -> 2-9); `--finish` taking the lock (`M43` -> 2-10); archive lock waiting (`M17` -> 2-11); lock free when driver gone (`M16` -> 2-12); worktree preparation serialization (`M44` -> 2-13).
  - Points without mutants: text, document and configuration points (README Supervisor and Navigator, `loop/roles/supervisor.md` and `loop/roles/navigator.md`, usage and help snapshot, stop block and refusal texts, `config --show` text) need none; I checked them by reading and the `loop_prompts` snapshots.

## Not verified

- I did not run a real crash between `write_settings` and `write_queue`; finding 2-15 uses the state that such a crash leaves (missing queue) by deleting the queue file.
- I did not probe a work closer and a cruise closer at the same time in one project; probe E covered two cruise closers and the hand-lock tests cover a by-hand holder. They use the same lock record and `File::lock` by code read.
- Archive lock free when its command process is gone and the other close forms (`--rebase`, `--approve-conflict`, `--check-base`, `--gates-passed`, `--finish-conflict`) taking the lock have no test or mutant that checks them; the missing tests are in 2-10 and 2-11.
- Other OS, other git version, long paths and case-insensitive file systems were not tested; a Windows run and a case-insensitive file system would confirm them.
