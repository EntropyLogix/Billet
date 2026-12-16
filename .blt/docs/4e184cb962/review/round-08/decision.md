# Decision: B158, round 08

## Verdict

changes needed

## Changes

### D1 (P1) Refuse only real Git operations

- Change: Take `lead-1`. Detect a real merge, rebase or cherry-pick without treating a branch or tag with the same name as an operation. Use Git commands only. Keep the refusal, `Next:` and no file change for real operations.
- Where: `src/loop/accept.rs:224-274`; Git operation tests in `tests/cli.rs`.
- Done when: In an accepted round with a tracked edit and no operation running, `accept --no-audit` succeeds and writes round 02 in each case: a tag named `MERGE_HEAD`, `REBASE_HEAD` or `CHERRY_PICK_HEAD`, and a branch named `MERGE_HEAD`. Real merge, rebase and cherry-pick tests still check exit 2, `Next:` and no file change. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 06 D1: untracked nested repository | The person moved it to B121. No change for it in B158. |
| Round 03 lead-1: untracked symlink target | It stays in B169 as the person decided. |

## Decided by the person

No new choice or contract text change. D1 is within A. Keep B, the prior `lead-8` choice and both prior scope decisions.

Added later by the person (navigator, night mode, 2026-12-16): D1 is
rejected. A branch or tag named `MERGE_HEAD`, `REBASE_HEAD` or
`CHERRY_PICK_HEAD` only makes `accept` refuse, which is safe; Git itself
warns that such names are ambiguous. A fix would push the check toward
reading Git files. The developer makes no code change for D1 and says so
in the next handoff. The lead of the next round decides the verdict.

## Sources

- `blt show B158`, hash `d033eabda96451b2`; `blt show B121` and `blt show B169`.
- Round 08 `handoff.md` and `audit-lead.md`; round 06 `handoff.md` and `decision.md`.
- `blt-loop status B158` showed only the lead report in round 08. No other reports were used.
- The Git probe and all README gate results are in `audit-lead.md`.
