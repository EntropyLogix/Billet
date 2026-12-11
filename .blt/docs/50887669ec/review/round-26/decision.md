# Decision: B129, round 26

## Verdict

changes needed

## Changes

Stage 7 (close) stays in fix rounds (Q3). Do not start stage 8. D3 is the
fix of the red CI of the stage 6 commit, asked by the navigator note of
2026-12-11 14:07:57.

### D1 (P2) The main closer keeps the handoff's `Worktree:` path as 1.5.0 does (lead-1)

- Change: in main mode, use the `Worktree:` path as written in the
  handoff for the registry check and the `Main:` line, as 1.5.0 does
  (`MAIN=$WORKTREE`, line 3078), so a path with a last `/` or through a
  symlink gives the 1.5.0 refusal, exit 2 and no file change.
- Where: `src/loop/close.rs:513` and the uses of `ctx.main` that print or
  compare it; `tests/golden/loop/close/`.
- Done when: two recorded cases from `v1.5.0` (handoff
  `Worktree: ${CASE}/work/`; handoff `Worktree: ${CASE}/link` with a
  symlink `link` -> `work`, Unix only) pass against the shell and the
  hand-off.

### D2 (P2) Close goldens do not depend on Git's own files in `.git` (lead-2)

- Change: the close cases compare what blt-loop writes and what the case
  needs (refs and commits through named tokens, the `loop-close-*` state
  files), not Git's own state files (`logs/*`, `COMMIT_EDITMSG`,
  `packed-refs`, `ORIG_HEAD`, `AUTO_MERGE`, `MERGE_MSG`, `REBASE_HEAD`,
  `rebase-merge/*`, worktree admin files). The cases are recorded again
  from `v1.5.0`; no `expected` is edited by hand (G2).
- Where: `tests/loop_golden/sandbox.rs` (snapshot rule),
  `tests/golden/loop/close/*/`, the recipes if needed.
- Done when: no close `expected.json` has a path under `.git/` other than
  the `loop-close-*` files and the refs the case checks; all cases pass
  against the shell and the hand-off; a test shows that the snapshot rule
  still reports a change of a `loop-close-*` file.

### D3 (P1) Fix the red CI of the stage 6 commit (lead-3)

- Change: `dev/worktree` does not depend on Git folders inside `.git`
  (same rule as D2), and its symlink part (setup step 49, `work-b17` ->
  `gone-dir`) runs only on Unix: a separate `unix_only` case or another
  way that G5 allows. Record again from `v1.5.0`.
- Where: `tests/golden/loop/dev/worktree/`, a new `dev/unix-*` case if
  needed.
- Done when: `dev/worktree` has no `.git/worktrees/*` Git admin files in
  `expected.json`; the case has no symlink step unless it is `unix_only`;
  all goldens pass locally; the Windows Clippy command passes. CI is
  checked by the navigator after the stage commit (note of 05:08:03).

### D4 (P2) A test for `--finish` on an uncommitted archive (lead-4)

- Change: add a recorded case (or a CLI test that compares with the
  shell) where `close ID --finish` runs on a closed issue in the archive
  state `uncommitted` with a committed `summary.md`.
- Where: `tests/golden/loop/close/closed/` or a new close case.
- Done when: the case gives the 1.5.0 refusal
  `... is archived or being archived: close --finish does not change it.`,
  and the mutant `"committed" | "uncommitted"` -> `"committed"` at
  `src/loop/close.rs:1129` fails it.

All changes: the README gates, `cargo +1.89 test --locked` and
`cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
pass. No push, no CI run, no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| The dev removed old ignored files in `tmp/` | Not code of the stage; no tracked file changed. |
| macOS and Windows runs of the close goldens | No CI in a round (note of 05:08:03); D2 removes the known risk. |

## Decided by the person

No contract point changed. The person was not asked: all changes come
from the contract (no new behavior, G2, G5) and the navigator note of
2026-12-11 14:07:57.

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, notes of
  2026-12-11 05:08:03 and 14:07:57); `architecture.md` (G2-G5, E1-E6,
  stage 7).
- `review/round-25/decision.md`; `review/round-26/handoff.md`;
  `review/round-26/audit-lead.md`, the only report of this round.
