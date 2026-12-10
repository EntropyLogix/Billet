# Handoff: B129, round 10

## Summary

Fix D1-D5 from round 09. This is still stage 2 (`status` and `report`).
Stage 3 waits.

## Changes

- Read documents and state by byte and split on LF only. Count questions
  after joining files in name order.
- Read report times like jq 1.7 on Linux. Build contract audit keys with
  jq string rules, including object key order and decimal numbers.
- Extend the supervisor cases and add five recorded golden cases.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/golden/loop/status/supervisor-next/recipe.json` has a done designer session for each of B1-B3: no run, stopped run, and running `kind=one`. All three still list `design` in `Next:`. In a scratch copy, after `cargo build --quiet --locked --bin blt-loop`, M1 failed the hand-off at call 0 and M6 at call 2. |
| D2 | `status/document-bytes` checks that CR stays in `status B1` and `status B1 1`, a worktree name with CR is not found, CRLF verdicts are unrecognized, and the detail keeps the invalid UTF-8 bytes. `report/question-bytes` checks counts `0`, `1`, `0` for CRLF, invalid UTF-8, and a missing final LF before the next file. Both cases pass in shell and hand-off. |
| D3 | `report/stamp-rollover` checks Feb 31 and second 60: two sessions, `1450h05m` wall time, and `5m02s` active time. `src/loop/report.rs:901` tests second 61, a leading space with a one-digit field, and refusal of second 62. The two extra accepted forms are tested in Rust only because Darwin's `strptime` rejects them. |
| D4 | `status/audit-count-json` prints `  audits: 2 of 3` for the two numeric rows and for a set with ordered objects, arrays, `true`, `false`, and a later exit for the same key. `src/loop/jq_text.rs:205` checks compact values, object key order, and decimal forms. |
| D5 | `status/unix-missing-tools` checks four exit-2 refusals: missing `blt` and missing `git`, for `status` and `report`. All four pass in shell and hand-off. |
| Stage 2 | `tests/loop_golden.rs:935` checks that both commands reach Rust and `navigate` does not. The stage 2 goldens and the full CLI suite pass. `tests/loop_golden.rs:1386` has the Windows path test from round 09; it builds for Windows. |

## Contract notes

- Q3: no stage 3 work, contract change, commit, push, or install.
- Done when 2: the recorder used `git archive v1.5.0 loop`. No new
  written case. The reason for the written `status/unix-cwd-line-break`
  case stays B147 / E4: the shell can lose the final LF and find the
  other registry. The earlier written cases are unchanged:
  `fingerprint/unix-top-path-line-break` (E4, the shell refuses),
  `flow/no-readme` (E2, built-in text), and
  `usage/built-in-version` (E6, built-in version).
- Done when 3: `status` coverage for B138 is stronger; `session start`
  still runs in the shell. B147 and B153 cases are unchanged. Navigator
  work waits for stage 3.
- Done when 4 and 10: the Linux gates pass. Final command coverage,
  install and release checks, and native CI are not verified here.
- No `b129-ci` run: the round decision says no commit or push, and
  there was no separate push request in this session.

## Checks run

- `BLT_LOOP_GOLDEN=record cargo test --quiet --locked --test loop_golden
  loop_goldens -- --exact`: passed.
- `cargo fmt --all -- --check`, `cargo clippy --quiet --locked
  --all-targets -- -D warnings`, and `git diff --check`: passed.
- `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked`:
  each passed 13 library, 13 binary, 430 CLI, and 17 golden harness tests.
- `cargo clippy --quiet --locked --target x86_64-pc-windows-msvc --bin
  blt-loop --test loop_golden -- -D warnings`: passed. Not a native run.
- M1 and M6 each failed the new supervisor checks. The scratch copy was
  removed and `git status --short` showed only the issue changes.

## Disputed

None. M8 is equivalent, as stated in the decision.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD eede75e65b64dbcabde1b82334be1052400b1da8 diff 23ab876d5c79 untracked 5e4c6c723b89
