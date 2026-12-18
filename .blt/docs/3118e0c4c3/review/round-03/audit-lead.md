# Audit: B192, round 03 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff d94580a1187b untracked e69de29bb2d1). `blt-loop fingerprint` gives the same value after the probes. Probes and mutants ran in copies in the ignored `tmp/` of the worktree (AGENTS.md: temporary files go to the project's `tmp/`); the copies are deleted.

The product code does what round 02 D1 and D2 ask. The two findings are missing tests for code that this round wrote again: mutants in it pass all related tests.

## Findings

### lead-1 (P2) No test for when a usage limit mark of an entry ends

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1606` (`used_prefix`, `used_key`), `:512` (`process_answer` clears the marks for `again`); `tests/cli.rs:57646`, `:57724`
- Problem: Round 02 D1 counts a usage limit only "in that round", and `again` after `no agent left` must let the role try its list again. The code does both, but no test checks them. Two mutants pass the tests:
  - The mark has no round in its key. An agent with a usage limit in round 01 is then not used in round 02. If the other agent gets a limit there, the issue stops with a false `no agent left`.
  - `again` does not clear the marks. The issue then stops with `no agent left` at once and starts no agent, so `again` can never help.
- Reproduce: In a copy, make one of the two changes and run `cargo test --locked --test cli -- loop_engine_ loop_cruise_ loop_modes loop_close_`. No test fails because of the change. Probes show that the behavior is wrong with each mutant and right with the real code:
  - `dev` list `claude`, `codex`, usage limit of `dev:claude`, `changes needed` in round 01, answer `rework`. Real code: `dev claude` starts in both rounds (2 calls). Mutant: 1 call.
  - Usage limit of both agents, then `blt-loop answer ID again`. Real code: `dev claude` and `dev codex` start again. Mutant: no new start.
- Expected: A test fails for each of the two mutants.

### lead-2 (P3) No test that the close lock is free after a closer start that starts no session

- Kind: rare system
- Where: `src/loop/engine/driver.rs:1209-1218` (`Ok(false)` after `close_lock::acquire_run`)
- Problem: Another session can take the agent after the close step sees it free and before the closer starts. The closer then waits, and the engine must give back the close lock. The code does this, and the handoff says it, but no test checks it. The new D2 tests only use a closer that waits before it takes the lock.
- Reproduce: In a copy, make the `Ok(false)` arm do nothing and run the same tests: none fails because of the change. With a 4 s pause put between the two steps and a `claude` session started by hand in that time, the mutant holds `close.lock` while the issue waits for `claude`. The real code has no `close.lock` then, and `blt-loop close` of another issue goes on at once.
- Expected: A test fails when the `Ok(false)` arm does not release the lock.

## Verified claims

- Round 02 D1: done. Read `pick_role_setting`, `start_named_role` and the usage limit part of `process_completed`; `loop_engine_session_limit_keeps_busy_agent_for_round` and `loop_engine_session_limit_no_agent_left_after_all_used_with_sessions` read and run.
- Round 02 D2: done. Read the close step and `close_lock.rs`; `loop_engine_session_limit_waiting_closer_does_not_hold_close_lock` and `loop_engine_session_limit_manual_closer_closes_while_cruise_waits` read and run.
- Mutants:
  - a busy first entry makes the role wait, with no look at the next entry: caught at `tests/cli.rs:57238` and `:57671`;
  - used mark with no round: not caught (lead-1);
  - `again` does not clear the used marks: not caught (lead-1);
  - no release of the close lock on `Ok(false)`: not caught (lead-2).
- Probes on the real code, all right:
  - closer list `claude`, `codex`, `claude` busy, usage limit of `codex`: the closer waits for `claude` with no close lock, a close by hand of another issue goes on at once, the cruise issue says `waits for the close of B3` while that close has the lock, then closes with `claude`; no `no agent left`;
  - the three cases in lead-1 and lead-2.
- Points with no mutant: `loop/README.md` and `config --show` (text and configuration; not changed in this round).
- Gates in the worktree, default `TMPDIR`, first run: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0: unit tests 14 and 63, `tests/cli.rs` 752 passed and 1 ignored, doc tests 23.
- Contract notes: the header gives no `Contract notes:` IDs; none missing.

## Not verified

- Three tests can fail on a loaded machine (about 24 tests at the same time; the normal full run passed). Same tests in copies of the base commit and of this code, 6 runs each, side by side:
  - `loop_engine_auditors_after_preparation_and_first_part`: base 2 of 6, this code 2 of 6; `loop_engine_answer_reads_issue_again_under_lock`: base 1 of 6, this code 0 of 6 (but 1 time in an earlier run). These are older than B192.
  - `loop_engine_closer_waits_for_close_lock`: base 0 of 6, this code 3 of 6. It gives the dev, lead and closer steps 1 s in total, and in the failures the run was not yet at the closer line. Alone, 80 runs of each version side by side passed, with the same time (median 1.93 s and 1.97 s with 24 at the same time). I found no sign that B192 causes it. More runs of the full set on both versions would confirm it.
- Windows was not run.
