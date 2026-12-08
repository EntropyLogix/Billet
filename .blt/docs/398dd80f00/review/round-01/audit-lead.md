# Audit: B105, round 01 (lead)

## Verdict

changes needed

## Code state

matches the handoff (HEAD 90f21c6495ffe0cc8c1f7f747986a32c69bf892b diff 78355fb84edb untracked e69de29bb2d1)

## Findings

### lead-1 (P1) `work` stops the run and deletes a session waiting for an answer at the contract audit limit

- Where: `loop/bin/loop:6732-6749` (`role_work`), `loop/bin/loop:6644-6647` (`contract_audit_is_next`)
- Problem: When a contract audit session at the contract audit limit asks a question and exits with code 0, `session_run` writes `exit: "0"` to `sessions.jsonl` and creates `$dir/exit`, while `question_pending "$dir"` is true. `role_work` checks only `session_running "$dir"`, sees no running process, and calls `work_limit_stop`. Because `contract_audit_count` equals `ca_lim`, `holder` is `contract-auditor`, and `contract_verdict` is `in progress` (`!= 'changes needed'`), `contract_audit_is_next` returns true. `role_work` marks the run `stopped` and calls `new_run`, which runs `rm -rf "$STATE/sessions"`, deleting the waiting session directory so `blt-loop session answer` fails and the session cannot be resumed.
- Reproduce: Start `blt-loop work ID --rounds 1`. Start `blt-loop session start ID audit` where the session runs `blt-loop audit ID`, writes `.blt/docs/<key>/questions/01-contract-audit.md`, and exits 0. Run `blt-loop session wait ID` (prints `00-contract-audit: question for the person in ...`). Run `blt-loop work ID --rounds 5` (prints `Run:   new; contract audits: 1 of 5, review rounds: 0 of 5` and `run started <time> stopped at its limit of 1 contract audits`). Run `printf 'Yes\n' | blt-loop session answer ID .blt/docs/<key>/questions/01-contract-audit.md` (fails with `blt-loop: no session of ID has the question file ...`).
- Expected: While any session in `$STATE/sessions` is running or has an unanswered question (`question_pending`), `work` attaches to the existing run and keeps `$STATE/sessions` intact so `session answer` resumes the waiting session.

### lead-2 (P2) `work` marks the old run `stopped` before validating `--profile`, loop file, and agents

- Where: `loop/bin/loop:6732-6749` (`role_work`)
- Problem: When `work_limit_stop` matches, `role_work` runs `set_value "$RUN_FILE" state stopped` at line 6739 before `read_loop_file "$profile"` and `choose_roles "$profile" ...` at lines 6745-6746. If `work` then refuses (for example an unknown `--profile` name, an invalid loop file, or a missing agent), the refused command has already mutated the existing run to `state=stopped`. A retry with a valid `--profile` then sees `run_state` as `stopped`, leaves `stopped_run` empty, and omits the required line naming the old run as stopped at its limit.
- Reproduce: Reach `1 of 1` review rounds with `rework` so `dev` is next. Run `blt-loop work ID --profile bogus` (refused with `no profile named "bogus"`, while `$RUN_FILE` changes from `state=running` to `state=stopped`). Run `blt-loop work ID --profile other --rounds 4` (prints `Run:   new; contract audits: 0 of 4, review rounds: 0 of 4` with no `run started <time> stopped at its limit of 1 review rounds` line).
- Expected: Validate the loop file, `--profile`, and agents before changing `$RUN_FILE`, so a refused `work` leaves the running run untouched and a valid retry prints `Run:   new` with the stopped-run line.

### lead-3 (P2) `contract_audit_is_next` ignores unfinished `designer` or `architect` roles from `preparation`

- Where: `loop/bin/loop:6649-6673` (`contract_audit_is_next`)
- Problem: When `preparation` marks `designer` or `architect` as `needed` together with `contract audit needed`, and `contract-audit.md` has `no findings`, `accepted with notes` (with a later note from only one role), or no verdict yet, `contract_audit_is_next` does not check whether the other needed preparation role has run yet. In `loop/roles/supervisor.md` steps 1-2, contract audit runs only after the needed designer and architect roles finish. At the contract audit limit (`1 of 1`), `work` stops the run and starts a new run when `architect` (or `designer`) is still next.
- Reproduce: Start `blt-loop work ID --rounds 1`. Add note `supervisor: preparation: designer needed, architect needed, contract audit needed: big change`. Write `contract-audit.md` with verdict `no findings`, add note `contract-auditor: contract audit: no findings` (`1 of 1`), and add note `designer: design ready: done` with no architect note. Run `blt-loop work ID --rounds 5` (prints `Run:   new; contract audits: 1 of 5, review rounds: 0 of 5` and `run started <time> stopped at its limit of 1 contract audits`, even though the architect is next).
- Expected: When `preparation` marks `designer` or `architect` as `needed` and that role has no role note yet, `contract_audit_is_next` returns false so `work` attaches.

### lead-4 (P2) Tests miss the running-session guard and the designer+architect partial-fix guard

- Where: `tests/cli.rs:12714-13004` (`loop_work_keeps_its_run_and_round_limit`, `loop_work_starts_a_new_run_at_its_limit`)
- Problem: Two mutants in a temporary copy of the repository survived `cargo test --locked --test cli -- loop_work_keeps_its_run_and_round_limit loop_work_starts_a_new_run_at_its_limit --exact`: dropping `[ -z "$running" ] &&` at `loop/bin/loop:6737`, and dropping the `designer architect` partial-fix check at `loop/bin/loop:6656-6660`.
- Reproduce: In a temporary copy of the repo, apply either mutant to `loop/bin/loop` and run `cargo test --locked --test cli -- loop_work_keeps_its_run_and_round_limit loop_work_starts_a_new_run_at_its_limit --exact`; both pass.
- Expected: Add tests in `tests/cli.rs` covering: (1) `work` attaches at a limit while a session is running (and while a session has a pending question, see `lead-1`); (2) at the contract audit limit with `changes needed` and both `designer` and `architect` as authors where `architect` also owns findings, `work` attaches after `designer` alone has a later note and starts a new run after `architect` also has a later note.

## Verified claims

- Review round limit with developer next stops the old run, starts a new run with `--profile` and `--rounds`, and prints `Run:   new` and the stopped-run line: confirmed by reading `loop/bin/loop:6676-6687,6732-6763` and `tests/cli.rs:12827-12852`, and running `cargo test --locked --test cli -- loop_work_keeps_its_run_and_round_limit loop_work_starts_a_new_run_at_its_limit --exact` (2 passed).
  - Mutant 1 (`loop/bin/loop:6678`: review limit `-ge` -> `-gt`): CAUGHT.
  - Mutant 6 (`loop/bin/loop:6761-6762`: drop `stopped_run` header line): CAUGHT.
- Contract audit limit with contract audit next stops the old run and starts a new run with `--profile` and `--rounds`: confirmed by reading `loop/bin/loop:6634-6674,6688-6692` and `tests/cli.rs:12919-12941`, and running the named tests.
  - Mutant 2 (`loop/bin/loop:6689`: contract audit limit `-ge` -> `-gt`): CAUGHT.
- Run with remaining review rounds or contract audits attaches as before: confirmed by reading `tests/cli.rs:12786-12801,12854-12887` and running the named tests, plus probe confirming `one more audit` raises the limit from 1 to 2 (`1 of 2` attaches, `2 of 2` starts a new run). No separate mutant needed: covered by Mutant 1/2 and the probe.
- Run at limit attaches when next step is not developer / not contract audit: partially confirmed (`tests/cli.rs:12720-12726,12803-12825,12889-13003` pass; probe confirmed running session attaches and `designer architect` partial fix attaches), with gaps reported in `lead-1`, `lead-3`, and `lead-4`.
  - Mutant 3 (`loop/bin/loop:6679-6686`: drop `case $(next_step)` guard for review limit): CAUGHT.
  - Mutant 4 (`loop/bin/loop:6643`: drop `go to dev` guard in `contract_audit_is_next`): CAUGHT.
  - Mutant 5 (`loop/bin/loop:6737`: drop `[ -z "$running" ] &&` guard in `role_work`): SURVIVED (see `lead-4`).
  - Mutant 7 (`loop/bin/loop:6656-6660`: drop `designer architect` partial-fix check): SURVIVED (see `lead-4`).
- README gates pass: confirmed by running `sh -n loop/bin/loop`, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --quiet` in `/config/workspace/Billet-b105` (all exited 0; 13 lib tests + 332 cli tests passed). No mutant needed (gate check, not product behavior).

## Not verified

None.
