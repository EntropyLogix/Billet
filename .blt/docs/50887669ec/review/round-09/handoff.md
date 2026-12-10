# Handoff: B129, round 09

## Summary

Stage 2: port `status ID [ROUND]` and `report ID`. Record the cases
from `v1.5.0` before the port. Fix the Windows path match from run
`48519116923` in this round, as the person asked in the last B129 note.

## Changes

- The shell hands off both commands. Rust reads the issue, the main
  registry, the round files and the session state. It runs no shell or
  `jq` for these commands.
- `status` uses `SessionState::start_block` for optional open roles.
  The review hint still uses the 1.5.0 rule for the roles file. The
  port of `session start` will use the same checks in stage 13.
- `report` reads session parts and agent logs, and checks the accepted
  change against main. The moved-tree check uses its own Git index.
- The golden normalizer matches both the given and the canonical
  Windows path. It still only replaces known roots.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 08 D1: record first and hand off | Linux `BLT_LOOP_GOLDEN=record cargo test --quiet --locked --test loop_golden loop_goldens -- --exact` passed before the port. No old expected file changed. The recorded cases pass against the shell and the Rust hand-off; `tests/loop_golden.rs:924` also checks both commands reach the hand-off and `navigate` does not. |
| Status forms and `Next:` | `tests/golden/loop/status/{refusals,rounds,open-next,review-next,closed-next,linked}/expected.json` check exact refusals, round output, code state, and next steps for open, claimed, proposed, review and closed issues. |
| B138 / P5 | `tests/golden/loop/status/supervisor-next/expected.json` checks no run, stopped, one-role and active runs; running, failed and repeat sessions; contract audit limits; review roles files; and the main `dev`, `audit` and `close` steps. `tests/cli.rs:14182` checks the `Next:` line against `session start` on the same issue. `src/loop/session_state.rs:446` checks the retry rule for an extra report. |
| B147 / E4 | `tests/golden/loop/status/unix-cwd-line-break-override/expected.json` checks the recorded override case. `tests/golden/loop/status/unix-cwd-line-break/expected.json` checks the same issue ID in two real registries, with no override. `src/loop/issue.rs:687` checks a linked worktree whose main folder ends in a line break. |
| Report forms and data | `tests/golden/loop/report/{refusals,run,commits}/expected.json` check exact refusals, no sessions, time and token rows, failures, verdicts, questions, and commits. They include a moved tree and a registry-only commit. `tests/cli.rs:25905` checks the full report table; `tests/cli.rs:26343` checks an overlap of wait and work. |
| Report edge cases | `src/loop/report/transcript.rs:336` checks that each Codex token record keeps its own model and effort. `src/loop/report.rs:919` checks that an invalid time is ignored. `src/loop/report/proof.rs:537` checks that the temporary index does not touch an existing folder. |
| Windows path match | `tests/loop_golden.rs:1375` checks canonical Windows spellings for the same root token. `src/loop/session_state.rs:413` checks live PID detection. Native Windows runs are not verified here. |

## Contract notes

- Q3: the stage 1 fix is at `eede75e`. Its Windows golden failed.
  The last B129 note says to fix it with stage 2. No stage 3 work,
  commit, push, or install from the branch.
- New written case: `status/unix-cwd-line-break` (B147, E4).
  The shell can lose the last line break and select the other
  registry. Rust must pick the actual working directory.
- The three earlier written cases are unchanged:
  `fingerprint/unix-top-path-line-break` (E4, the shell refuses),
  `flow/no-readme` (E2, the text is built in), and
  `usage/built-in-version` (E6, use the built-in version).
- Done when 2: stage 2 adds 12 cases with 117 calls, one case written.
  Done when 3: B147 and the status side of B138 are covered here.
  Done when 4 and 10: the stage gates passed on Linux.
  The full command set, the `session start` port, the other P5 items,
  release checks and native CI are not verified in this round.

## Checks run

- Passed: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked
  --all-targets -- -D warnings`, `cargo test --quiet --locked`,
  `cargo +1.89 test --quiet --locked`, and `git diff --check`.
  The full test run passed 430 CLI tests and 17 golden harness tests.
- Passed: `cargo check --quiet --locked --target x86_64-pc-windows-msvc
  --bin blt-loop --test loop_golden` and Clippy with the same target
  and `-D warnings`. Native Windows and macOS runs are not verified.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD eede75e65b64dbcabde1b82334be1052400b1da8 diff 9f6fd0ce0564 untracked cd4be7ad1752
