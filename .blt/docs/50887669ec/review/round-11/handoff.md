# Handoff: B129, round 11

## Summary

Fix D1 and D2 from round 10. This is still stage 2 (`status` and
`report`). Start CI for this tree on `b129-ci` (D3).

## Changes

- Split issue notes on LF only. Keep CR as part of the note.
- Reject epoch `-1` in report sessions and transcripts, as jq 1.7 does.
- Add three recorded golden cases. No old expected file changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/golden/loop/status/note-cr/expected.json`: the CR after `one more audit` keeps `audits: 1 of 3`. Before the fix, shell passed and the hand-off printed `1 of 4`. Both pass now. |
| D2, sessions | `tests/golden/loop/report/stamp-minus-one/expected.json`: the session that starts at `1969-12-31T23:59:59Z` is not shown. The report gives `1 session, wall time 5m00s`. Before the fix, shell passed and the hand-off gave two sessions and a `lead` row. Both pass now. |
| D2, transcripts | `tests/golden/loop/report/transcript-minus-one/expected.json`: both Claude and Codex have a good record before a record at epoch `-1`. The report shows `n/a` for all token counts and no stderr. Before the fix, shell passed and the hand-off printed token counts for both agents. Both pass now. |
| D3 | `gh workflow run ci --ref b129-ci` started run `48560922586`: https://github.com/EntropyLogix/Billet/actions/runs/48560922586. `gh run view` matched the pushed commit `654c49106be193aea1ea270e9a48e2f7417b6e6c`. Tree `9dea47be1b0fba79d1ff846efe48ee5e98460c47` was made from all worktree changes in a separate index. The issue branch and its index did not move. The run was queued; the lead checks its result, including the round 09 Windows path fix. |

## Contract notes

- Q3: no stage 3 work, contract change, issue branch commit or push,
  or install. Only the CI copy was pushed, as allowed in round 10 D3.
- Done when 2: three new cases recorded from `git archive v1.5.0 loop`.
  No new written case. The four earlier written cases are unchanged:
  `status/unix-cwd-line-break` (B147 / E4, the shell can lose the last
  LF and read the other registry), `fingerprint/unix-top-path-line-break`
  (E4, the shell refuses), `flow/no-readme` (E2, built-in text), and
  `usage/built-in-version` (E6, built-in version).
- Done when 3: round 10 `status` goldens still pass. `session start`
  and navigator work wait for later stages.
- Done when 4 and 10: the local gates pass. Native CI results, install,
  packaging, and final command coverage are not verified here.

## Checks run

- `BLT_LOOP_GOLDEN=record cargo test --quiet --locked --test loop_golden
  loop_goldens -- --exact`: passed. The 35 old expected files kept the
  same bytes.
- Before the Rust changes, `cargo test --quiet --locked --test
  loop_golden loop_goldens -- --exact` failed only for the three new
  cases in hand-off mode.
- `cargo fmt --all -- --check`, `cargo clippy --quiet --locked
  --all-targets -- -D warnings`, and `git diff --check`: passed.
- `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked`:
  each passed 13 library, 13 binary, 430 CLI, and 17 golden harness tests.
- `cargo clippy --quiet --locked --target x86_64-pc-windows-msvc --bin
  blt-loop --test loop_golden -- -D warnings`: passed. Not a native run.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD eede75e65b64dbcabde1b82334be1052400b1da8 diff 23ab876d5c79 untracked 99dbb88b63df
