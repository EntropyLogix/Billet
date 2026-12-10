# Handoff: B129, round 12

## Summary

Fix D1-D3 of round 11 in stage 2 (`status` and `report`). Local checks
pass. CI started on `b129-ci`; the lead checks its result.

## Changes

- Fix the Windows test: replace the case root, not the path separators
  after it.
- Reject epoch `-2` as well as `-1` in reports, as jq 1.7 does.
- Add five cases recorded from 1.5.0. No old expected file changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/loop_golden.rs:1397` expects `<case>\work\h` for the last word. The Windows Clippy check passes. CI run [48569232032](https://github.com/EntropyLogix/Billet/actions/runs/48569232032) uses commit `ae20c67f53c1adf4f9a3f008bc37e128f143cb5e` (`gh run view` matched its SHA). Tree `459198546bb3afe8346350905e0caa4b31f7fc4f` came from the worktree in a separate index. The CI branch moved by fast-forward; the issue branch and its index stayed the same. CI results are not verified here. |
| D2, sessions | `tests/golden/loop/report/stamp-minus-two/expected.json:6`: `1 session, wall time 5m00s`, with no `lead` row. With a filter that rejects only `-1`, the hand-off adds a second session and a `lead` row. |
| D2, transcripts | `tests/golden/loop/report/transcript-minus-two/expected.json:6`: `n/a` token counts for Claude and Codex. With a filter that rejects only `-1`, the hand-off gives token counts for both. |
| D3, preparation | `tests/golden/loop/status/preparation-note-cr/expected.json:6`: the printed `Preparation:` line keeps CR before LF. With `.lines()` in `preparation_note`, the hand-off loses CR. |
| D3, archive | `tests/golden/loop/status/archive-note-cr/expected.json:6`: CR in the note gives `Next: blt-loop close B4, optionally after blt-loop audit B4`. With `.lines()` in `archive_last_note`, the hand-off tells the person to archive before close. |
| D3, contract audit | `tests/golden/loop/report/contract-audit-note-cr/expected.json:6`: `contract audit 1: accepted with notes` ends in CR then LF, with no finding count. With `.lines()` in `report_verdicts`, the hand-off adds `, P3 1`. |

## Contract notes

- Q3: no stage 3 work, contract change, issue branch commit or push,
  or install.
- Done when 2: all five new cases are recorded from `git archive v1.5.0 loop`.
  No new written case. The four earlier written cases are unchanged:
  `status/unix-cwd-line-break` (B147 / E4, the shell can lose the last
  LF and read the other registry), `fingerprint/unix-top-path-line-break`
  (E4, the shell refuses), `flow/no-readme` (E2, built-in text), and
  `usage/built-in-version` (E6, built-in version).
- Done when 3: the `status` goldens pass. The shared check with
  `session start` and navigator work wait for later stages.
- Done when 4 and 10: local gates pass. Native CI is not verified.
- Done when 1 and 5-9: install, packaging and final command coverage
  are not verified in this round.

## Checks run

- `BLT_LOOP_GOLDEN=record cargo test --quiet --locked --test loop_golden
  loop_goldens -- --exact`: passed in a scratch copy on Linux with
  jq 1.7. All 38 old expected files kept the same bytes.
- `cargo test --quiet --locked --test loop_golden loop_goldens -- --exact`:
  the shell and hand-off pass. Each of the four single mutants fails
  the hand-off in the cases named under Evidence.
- `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets
  -- -D warnings`, and `git diff --check`: passed.
- `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked`:
  each passed 13 library, 13 binary, 430 CLI, and 17 golden harness tests.
- `cargo clippy --quiet --locked --target x86_64-pc-windows-msvc --bin
  blt-loop --test loop_golden -- -D warnings`: passed. This is not a
  native Windows run.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD eede75e65b64dbcabde1b82334be1052400b1da8 diff e60f52ff2ab2 untracked d104fa0ada98
