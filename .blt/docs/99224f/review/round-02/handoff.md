# Handoff: B74, round 02

## Summary

Fixes for D1, D2 and D3 of round 01. The rule "add no sections" and the full keep list are back, in `loop/SKILL.md` **Language**. "Read only" in `auditing.md` has one meaning. `review.md` gives the final texts and the contract change.

## Changes

- `loop/SKILL.md` **Language** (lines 43-48): "Write loop documents in the language of the issue description, and add no sections to them. In every language, keep code, commands, names, paths, IDs, report numbers, keys, values, verdicts, quoted output and template headings as printed."
- `loop/roles/auditing.md:5-9`: the exception names only the files under `Write:`. The registry rule stays in `common.md` (**Billet**).
- `tests/cli.rs` (`loop_shows_people_only_the_usage_forms`, the "SKILL.md gives the language rule for every role" assertion): checks the new text, with "add no sections" and the keep list up to "keys,".
- `.blt/docs/99224f/review.md`: C1 gives the final text; R1 and R7 say what was kept and that nothing was dropped; "Help and messages" names the contract sentence; sizes of `SKILL.md` (3207) and `auditing.md` (2500) and the total (36463) updated.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 "no sections" in one place | `git grep -n "no sections" -- loop` prints one line: `loop/SKILL.md:45`. `SKILL.md` is read by every role (round 01 decision, `loop/bin/loop:3497-3498`). |
| D1 keep list has names and report numbers | `sed -n 43,48p loop/SKILL.md`: "code, commands, names, paths, IDs, report numbers, keys, values, verdicts, quoted output and template headings". |
| D1 test | `tests/cli.rs`, assertion "SKILL.md gives the language rule for every role". Mutant: removed ", and add no sections to them" from `loop/SKILL.md`; `cargo test --locked -q --test cli loop_shows_people_only_the_usage_forms` exit 101; file restored. |
| D1 `review.md` R1, R7 | R1 and R7 rows read: they list the kept items and say "nothing dropped". |
| D2 one meaning | `sed -n 5,9p loop/roles/auditing.md`: "except the files under `Write:`", no registry exception. `review.md` C1 gives this final text. |
| D3 contract sentence | `review.md` "Help and messages" quotes the contract sentence from "Change"; this point is done, not "not verified". |
| Sizes | `wc -c loop/SKILL.md loop/roles/auditing.md`: 3207, 2500. `cat loop/SKILL.md loop/roles/*.md \| wc -c`: 36463. |
| Gates | See "Checks run". |

## Contract notes

## Checks run

In `/config/workspace/Billet-b74`, after the last change to code and tests:
- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: exit 0; 197 + 11 passed, 0 failed.

## Disputed

None.

## Unrelated problems recorded

None this round.

Worktree: /config/workspace/Billet-b74
Branch: b74-review-the-text-for-agents-before-the-release
Fingerprint: HEAD 2c0769c310c12f49976f52b47e1626c136b150f6 diff 4074651c0406 untracked e69de29bb2d1
Change: bf0ca88052c745932041f92b60fd8449982c69bd
