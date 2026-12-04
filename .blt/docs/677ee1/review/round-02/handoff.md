# Handoff: B86, round 02

## Summary

Fixed D1 and D2 in `loop/roles/designer.md`. The designer asks about goals
only when they are not clear, and a question gives the options with a
recommendation.

## Changes

- D1: `loop/roles/designer.md:11-12` now says "Ask about goals only if the
  issue and its documents leave them unclear. Do not guess." It replaces
  "Ask about goals before deciding."
- D2: `loop/roles/designer.md:15-17` now says "Ask only if ... or if the
  choice is hard to undo; then give the options and your recommendation."
  "Record decisions, not the talk." joins the same paragraph.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `grep -n "Ask about goals" loop/roles/designer.md` gives line 11 with "only if the issue and its documents leave"; `grep -c "before deciding"` gives 0. "Do not guess." stays at line 12 (`sed -n 7,17p`). |
| D2 | `grep -n "recommendation" loop/roles/designer.md` gives line 17, in step 2, after "Ask only if". |
| Contract 1 (decide clear choices, `## Decisions`, ask only on goal, scope, voice, hard to undo) | `sed -n 13,17p loop/roles/designer.md`: unchanged from round 01, apart from D2. |
| Contract 2 (quality criteria) | `loop/roles/designer.md:19-22`: all six criteria, unchanged from round 01. |
| Contract 3 (no persona or praise) | Read the whole file: no persona, praise or line about it. |
| Contract 4 (short Basic English) | `wc -w loop/roles/designer.md`: 347 words (332 in round 01; D1 and D2 add 15). |

## Contract notes

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0, no output.
- `cargo test -q`: exit 0; 11 unit and 210 CLI tests passed, 0 failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b86
Branch: b86-let-the-designer-decide-clear-choices-and-give-it-quality-criteria
Fingerprint: HEAD 2ef088d531740822d997899127ce93a817bfcfb2 diff 4bc4609cccae untracked e69de29bb2d1
Change: e9ebc6baf01566ee73bbd0bb0bb3eac9ad3cd87b
