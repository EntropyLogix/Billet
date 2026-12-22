# Audit: B263, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B263` and `blt-loop status B263`: `Code: matches the handoff (HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 7fd6105d6bcd untracked e69de29bb2d1)`. Audited the diff of the worktree against `main` (`git diff` in `/config/workspace/Billet-b263`: `src/loop/cruise.rs`, `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/session.rs`, `tests/cli.rs`).

## Findings

### lead-1 (P2) No test covers a retry of this run's own role over its own `in progress` report

- Kind: normal use
- Where: `tests/cli.rs:81640` `loop_cruise_normal_lead_and_retry_are_not_refused`; code under test `src/loop/engine.rs` `external_role_in_progress` (`if !(own_run && this_run_owns_role(state, role_key, round))`).
- Problem: the contract point "A role that this run started itself is not refused by the check" has no test that reaches the check. The handoff says the retry test leaves `audit-lead.md` `in progress`, but the fake agent fails with `CRUISE_FAIL_ONCE` before it writes any file, and the engine writes no report template, so at the retry no report is `in progress` and the ownership branch is never used. Mutant: change that condition to `if true {` (this run never owns a role). `loop_cruise_normal_lead_and_retry_are_not_refused` still passes (1 passed). The case group is "this run's own role whose report or decision is `in progress` when the run starts it again": a retry after a failed start or exit (`lead`, `gate`, `audit-{n}`, `contract-audit`).
- Reproduce: in a copy of the worktree, apply the mutant above in `src/loop/engine.rs`, run `cargo test --locked --quiet --test cli -- loop_cruise_normal_lead_and_retry_are_not_refused`: passes. A probe test in the copy, in which the failing first lead writes the `audit-lead.md` and `decision.md` templates before it exits 1, passes on the real code (2 lead calls, `Run ended: 1 issue: 1 closed, 0 stopped`) and fails with the mutant. So the code is right; only the test is missing.
- Expected: a test in which this run's role leaves its report (and for `lead` the decision) `in progress` and then fails; the run starts the role again with no `in progress` stop and ends with the issue closed. The mutant above must make this test fail.

## Verified claims

Gates (run by me in `/config/workspace/Billet-b263`):
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0 (14, 0, 91, 951 + 1 ignored, 23 passed; 0 failed).

Handoff evidence rows:
- Hand `blt-loop audit ID` then cruise: no second lead, stop names role, round and sources, answers `wait` and `again`; `wait` goes on after the hand lead ends: `tests/cli.rs:81519`. Read the assertions (`Stop: {id} round 01: in progress: lead`, two `Source:` lines, `Answer:` lines with `wait` and `again`, 0 `lead claude` calls, then closed with 0 lead calls and 1 closer call). Passed.
- `again` starts the lead: `tests/cli.rs:81599`, asserts 1 `lead claude` call and the issue closed. Passed.
- Normal cruise lead is not refused: `tests/cli.rs:81640` asserts plain `Added:   {id}` and no `in progress: lead`. Passed. The retry part of this row is not proved: see lead-1.
- `navigate cruise ID` says it in the `Added:` line, new run (`tests/cli.rs:81519`) and running run (`tests/cli.rs:81669`). Passed.
- `work` mode stop and `wait`: `tests/cli.rs:81710`. Passed.
- Live session of another source: `tests/cli.rs:81766`. Passed.
- Fault proof without the fix: not run again by me; the mutants below give the same proof.

Mutants (copy of the worktree in the main checkout's ignored `tmp/`, clean build of the copy; tests named are the 6 new tests unless said):
- M1 stop check off (`check_external_role` returns `Ok(true)` at once), point "does not start the role and gives a stop": 5 of 6 tests fail (all but the normal lead test). Caught.
- M2 `wait` never ends (`refresh_external_waits` does not clear its key), point "`wait` goes on when that role ends": `loop_cruise_stops_on_live_foreign_session_for_role` fails (timeout). Caught. Note: the two hand-lead `wait` tests do not catch it alone, because after an `accepted` hand lead the next role is the closer, not the lead.
- M3 `again` sets no permission, point "`again` starts the role anyway": `loop_cruise_again_starts_lead_over_hand_lead` fails. Caught.
- M4 this run never owns its role, point "a role this run started itself is not refused": `loop_cruise_normal_lead_and_retry_are_not_refused` passes. Not caught: lead-1.
- M5a `Added:` line of a new run without the in-progress text, point "`navigate cruise ID` says this already": `loop_cruise_stops_when_hand_lead_is_in_progress_and_wait_continues` fails. Caught.
- M5b same for a running run: `loop_cruise_adds_issue_to_running_run_with_hand_lead_in_progress` fails. Caught.
- M6 live sessions not checked, point "a live session of another run or of a hand start": `loop_cruise_stops_on_live_foreign_session_for_role` fails. Caught.
- M8 `wait` records no wait, point "`wait` starts nothing": both hand-lead `wait` tests (cruise and `work`) fail. Caught.
- Points without a mutant: the `Source:` text and the `waits for <role>, round <round>` line are text, checked by the assertions above.

Cases (first round):
- files: missing, unreadable, not made by the tool, empty: checked by reading `issue::verdict` (`src/loop/issue.rs:514`): a missing file is not checked (`path.is_file()`), an empty or unreadable file gives `missing Verdict section`, not `in progress`, so the engine starts the role as before. A report not made by the tool with an empty Verdict section counts as `in progress`: checked by a probe (probe 1 below writes such files by hand from the fake agent).
- a tool or command failing in the middle of a change: checked by a probe (probe 1: the lead fails after it wrote the templates; the run starts it again and closes the issue). Failed-start path: `src/loop/engine/driver.rs` sets `in-run-{role}-{round}` when the failed start made a report or session; read only.
- parallel work: the check runs again after the issue lock is taken before launch (`start_named_role`, second `check_external_role`); read only. The running-run addition is covered by `tests/cli.rs:81669`. Not probed further, because a race between the check and a hand start cannot be timed from a test.
- the repository (submodules, nested checkouts, renames, long histories): not used here, because the change reads only the loop state folder and the round files of one issue.
- the system (other OS, git version, long paths, letter case): not used here, because the change adds no path building beyond `review/round-{round}/audit-*.md` used before, and no git calls.
- a run started again or stopped in the middle: a new run moves the old `sessions` and `engine` files aside (`ISSUE_RUN_FILES` in `src/loop/engine.rs`), so a report left `in progress` by an old run counts as another source, as the contract says (read only). Probe 2: hand lead `in progress`, cruise stop, `wait`, then the hand lead ends with `changes needed` and `blt rework`: cruise goes on with dev round 02 and lead round 02 (1 dev call, 1 lead call, issue closed). Checked by a probe.

## Not verified

- After `wait`, if the hand session dies and leaves its report `in progress`, the run waits with no open stop; the way out is `blt-loop navigate cruise stop ID` and a new run, then `again`. I did not run this path. A test that waits on a report that never ends, then stops and adds the issue again, would confirm it.
- `cargo clippy --target x86_64-pc-windows-msvc`: not run (Linux machine).
