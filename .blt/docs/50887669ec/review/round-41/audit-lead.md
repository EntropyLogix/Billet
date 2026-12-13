# Audit: B129, round 41 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129` and `blt-loop status B129`: `Code: matches the
handoff (HEAD fd0a9f0476ec2781a778c64b6adb77674b9d8c77 diff 09cee7c48499
untracked 7eda44c192ed)`. After all my runs, `blt-loop fingerprint` in the
worktree gives the same line, and `git status --porcelain` is the same as
before my runs.

## Findings

### lead-1 (P2) The two macOS `renamed_file` tests fail again

- Kind: rare system
- Where: `tests/cli.rs:9859` (`closer_git` assert), called from
  `contribute_replays_two_receives_in_order` (`tests/cli.rs:30383`) in
  `loop_contribute_again_replays_two_receives_past_changes_to_the_renamed_file`
  and `..._past_adds_and_deletes_of_the_renamed_file`, on `billet-mac`.
- Problem: round 39 decision (rejected point lead-1) says: if these two tests
  fail again on macOS in a later remote run, that is a change of the next
  decision. They failed again in round 40
  (`tmp/remote/billet-mac-20261213-061752.log`, `changes_to_the_renamed_file`,
  `git push`: "Could not read") and in round 41
  (`tmp/remote/billet-mac-20261213-084429.log:296,558-564`,
  `adds_and_deletes_of_the_renamed_file`, `git add -A`: "unable to create
  temporary file: Invalid argument", "moved.txt: failed to insert into
  database"). Full `cargo test --locked` runs on `billet-mac`, by log line 1
  and the `renamed_file` result lines:
  - B129 before round 38 (`074814`, `075242`, `080541`, `112116`,
    `124815`, `164602`): both tests `ok` in all 6.
  - B129 from round 38 on (`230118`, `230713`, `031302`, `061752`,
    `084429`): one of the two fails in 4 of 5.
  - `main` 49c5ce0 (`062732`, `085244`): both tests `ok` in 2 of 2 (each run
    fails one other test: `loop_session_does_not_start_a_gone_role_again`,
    and `loop_closer_conflict_handles_two_stops_in_one_rebase`).
  So the Done when 4 and 5 rule "all tests in `tests/cli.rs` pass" is not
  met on macOS, and the cause is not known. The handoff's claim "not caused
  by Stage 12" is true (see Verified claims); its claim "host/Git
  flakiness" is not proven: the test body and its helpers are the same as
  on `main`, but the failures start with the round 38 code and `main` did
  not fail them in 2 runs.
- Reproduce: `grep -nE "renamed_file .*(ok|FAILED)|^host:" tmp/remote/billet-mac-*.log`
  in the main checkout.
- Expected: the handoff names the proven cause (for example from
  `git --version`, `git config --show-origin --get-regexp 'maintenance|gc'`
  and `GIT_TRACE2_EVENT` of a failing run on `billet-mac`) and fixes it, or
  makes these tests not depend on it; then full `cargo test --locked` runs
  on `billet-mac` on the handoff fingerprint pass with no `renamed_file`
  failure.

## Verified claims

- Previous decision D1 (state directory path boundary): done.
  - Code: `src/loop/receive/preflight.rs:24-26` `path_same_or_inside` is
    `path == base || path.strip_prefix(base).is_ok()`; used at
    `preflight.rs:1287` on `rw_real` (canonical path) and `self.main`. Same
    rule as `v1.5.0` `receive_workspace` (`fd0a9f0:loop/bin/loop:5218-5227`:
    equal, or `"$rw_real/"` in `"$RECEIVE_MAIN"/*`).
  - The handoff is right that the old `Path::starts_with` was already
    component-based (also probed by report 2); this round adds the tests.
  - Tests: unit `preflight.rs:1420`, CLI `tests/cli.rs:40672`
    (sibling `owner-state` with `--audit-only` and `--no-audit`, inside
    `owner/state`, equal), golden `tests/golden/loop/receive/state-boundary`
    (`source: recorded`, `ported: true`, 4 calls).
- Mutant (my own, in a copy in a temp directory, crate rebuilt with
  `cargo clean -p blt`): `path_same_or_inside` as a plain string prefix
  (`path.to_string_lossy().starts_with(&*base.to_string_lossy())`, no
  equality). Caught by the unit test (`preflight.rs:1427`, exit 101), the
  CLI test (`tests/cli.rs:40690`, exit 2 for the sibling, test exit 101),
  and golden `receive/state-boundary [handoff] call 0` (exit 101). Note: a
  first run with the copied `target/` used the worktree's binary (the CLI
  test binary was not rebuilt, `env!("CARGO_BIN_EXE_blt-loop")` kept the
  old path); only the run after the rebuild counts.
- The handoff names no other changed behavior point; the round 40 state is
  not saved, so I could not diff against it. Points without new tests need
  no mutant in a later round.
- Gates, my runs in the worktree, all exit 0: `cargo fmt --check`;
  `cargo clippy --locked --all-targets -- -D warnings`;
  `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`;
  `cargo test --locked -q` (13 lib, 0, 45 blt-loop, 488 cli, 31 golden, 0
  doc); `cargo +1.89 test --locked -q` (same counts); `tests/cli.rs` with
  no `blt` and no `blt-loop` on `PATH`: 488 passed.
- Handoff claim "macOS failures not caused by Stage 12": confirmed. The
  failures at 23:01 and 23:07 ran `118b0b4 + worktree changes` (round 38),
  where `receive 7` without `--audit-only` still ran the shell
  (`fd0a9f0:loop/bin/loop:11436-11440` is the Stage 12 hand-off; round 38
  had none). Each failure is a `git` call of the test in `f.owner`
  (`closer_git` at `tests/cli.rs:9859`), not a blt-loop call.
- Handoff claim "the test is unchanged from main": confirmed; the bodies of
  `contribute_replays_two_receives_in_order`, the two test functions, and
  the helpers `commit_all`, `owner_push`, `fork_git`, `receive_setup`,
  `write_pr`, `write_runs`, `tracked_run`, `receive_fail_stdin`, `base_sha`
  are byte-equal on `main` and the worktree (Python compare of the function
  texts).
- Windows: navigator note `2026-12-13 07:52:31` and
  `tmp/remote/billet-win-20261213-084429.log`: green (cli 75, golden 20).
- Report 2 (`audit-2.md`, no findings): its D1, mutant and gate results
  agree with mine; its macOS view ("look like host or git flakiness") is
  not proven, see lead-1.
- Navigator notes after round 40: `07:10:16` (check the macOS tests: done
  by the handoff, judged in lead-1) and `07:52:31` (judge the claim: done
  here). No other open note names a change for this stage.

## Not verified

- The cause of lead-1. To confirm, on `billet-mac`: `git --version`; `git
  config --show-origin --get-regexp 'maintenance|gc|core\.'`; the full run
  with `GIT_TRACE2_EVENT` on the failing test; the two tests run many times
  alone and in the full suite; a few more full runs of `main` for a fair
  count. The macOS system log at the failure times would show a host fault.
- The new boundary tests on macOS: the round 41 Mac run stopped at the cli
  failure, so `tests/loop_golden.rs` (with `receive/state-boundary`) did not
  run there.
