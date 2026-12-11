# Handoff: B129, round 29

## Summary

Stage 8 ports `archive`, `archive --finish`, archive `audit`, and archive
`close` to Rust. The base is the accepted stage 7 commit `27af55f`.

## Changes

- The shell hands these forms to Rust. The shell still runs them when the
  hand-off is off. Later stages stay in the shell.
- Archive checks the saved documents and summary. Finish swaps in each
  summary and records a note. Close checks the commit made by Git and its
  hooks before it moves `HEAD`. A failed write restores the saved files
  and index. A note already written by finish stays, as in 1.5.0.
- Three new golden recipes use the 1.5.0 recorder. No written cases.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1, Done when 2: record first | `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=archive/ cargo test --locked -q --test loop_golden loop_goldens -- --exact` recorded all three recipes from `v1.5.0` before the port. `archive/lifecycle` pins the old commit and uses the new branch tip for the archive commit. No blob or tree ID is masked. |
| D1: start, finish, audit, close | `tests/golden/loop/archive/lifecycle/expected.json` checks the role text, `git show` links, aliases, removed documents, written notes, one and two audit IDs, the archive commit, the audit warning, and a repeat run. `tests/cli.rs:21316` checks the commit parent and exact six changed paths, and that the other staged file stays staged. |
| D1: refusals | `tests/golden/loop/archive/refusals/expected.json` and `unix-unsafe/expected.json` check usage, bad and mixed IDs, open issues, missing and bad summaries, saved bytes, dirty and hidden files, no Git repo or commit, and unsafe links. Refusals have empty file deltas. `tests/cli.rs:21434` checks a failed Git index read in both modes. |
| D1: finish failure and retry | `tests/cli.rs:21224` fails the second `blt note` on the shell and the hand-off. Both original directories and the index match their saved bytes, `HEAD` stays, the first note stays, no temp folder stays, and retry succeeds in both modes. `tests/cli.rs:21505` checks that a failed late read reports only the first issue, with no `Next:`, after both summaries are in place. |
| D1: close failure and retry | `tests/cli.rs:21316` fails `git update-ref` after the index write on the shell and the hand-off. The index, `HEAD`, summary bytes and times match the saved state. Retry makes one commit. `tests/cli.rs:20876` and `:21841` check hooks that change the commit or archive files. |
| D1: rollback on TERM | `tests/cli.rs:21582` and `:21645` send TERM at the second note and after Git reset. They check the saved state, no temp folder, and retry. They run on Unix with the hand-off. HUP and INT use the same code; no separate signal tests ran. |
| D1: hand-off and checks | `tests/loop_golden.rs:1232` checks the new forms reach Rust and `session` stays in the shell. `cargo test --locked -q` replays all Linux goldens on the shell and with the hand-off where ported, and runs all CLI tests. |
| D1, QA: mutants | The note exit check, index restore, alias dedup and directory restore mutants failed their tests. The golden cases also check the effects of dropping the role output, accepting a bad summary or an open issue, writing through a link, or committing the wrong files. Those mutants were not run; the full stage mutant audit is not verified here. |
| Done when 3, 4, 10 | No new navigator, path or session change. Both full test runs passed, including the earlier goldens. Session start parity is for stage 13. All local gates passed. |
| Done when 1, 5-9, 11 | Not verified here: package and install, shell removal, native replay on macOS and Windows, and full prompt coverage. These checks are for later stages. Windows Clippy passed. |

## Contract notes

No `Contract notes:` line was printed. Under Q3 and QB, this round adds
only stage 8 after `27af55f`. The 2026-12-11 05:08:03 note leaves CI to
the navigator after the stage commit. No commit, push, CI run or install
from this branch.

## Checks run

- `cargo fmt --check`: passed.
- `cargo clippy --locked -q --all-targets -- -D warnings`: passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: passed;
  each ran 449 CLI tests and 24 golden target tests.
- `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: passed.
- `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 27af55f8fe197d7ac7e20eb554ab59f7ec3e4e71 diff 187d94276831 untracked 21ac0eb3fd30
