# Handoff: B37, round 01

## Summary

Rewrote crew/SKILL.md and the role texts common, dev, auditing, audit, lead, architect and designer in short, plain English. Added the mutant rule (item 3) and the tool output rule (item 4), and one paragraph in crew/README.md. The closer texts stay as they are (contract item 1). No Rust code changed.

## Changes

- crew/SKILL.md: shorter description that still ends with `Syntax:` and the `argument-hint` forms; agent paths as a list; the `$ARGUMENTS` line stands alone, so the condition sentence has no placeholder in it.
- crew/roles/common.md: shorter rules; new **Tool output** rule (item 4).
- crew/roles/auditing.md: shorter rules; **Mutants** rewritten to item 3 (the auditor chooses points, the mutant runs only the tests for its point, "Verified claims" lists points with and without mutants and why).
- crew/roles/dev.md, audit.md, lead.md, architect.md, designer.md: shorter, same rules.
- crew/README.md: one paragraph after the round paragraph on mutants and quiet output.
- Words per role session (common + role texts): dev 896 -> 809, auditor 976 -> 900, lead 1297 -> 1196, architect 790 -> 762, designer 753 -> 711; SKILL.md 339 -> 333.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 | Word counts above: `wc -w` on HEAD and the worktree. Description syntax: crew_shows_people_only_the_usage_forms (tests/cli.rs:9680) passes. Closer texts: `git diff main -- crew/roles/closer*.md` is empty. |
| 2 | crew_review_loop (tests/cli.rs:7111) and crew_closer (tests/cli.rs:8776) pass; they compare the headings, the permission sentence, the architect's Large work item, the lead's status step and the next-step line word for word. A script comparing every test string fragment with the old and new texts found none lost. |
| 3 | crew/roles/auditing.md, **Mutants** item. Text rule, no test (contract item 5 asks for none). |
| 4 | crew/roles/common.md, **Tool output** item. Text rule, no test. |
| 5 | crew/README.md paragraph after "matches it."; gates below. |

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: exit 0, all test results ok

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b37
Branch: b37-crew-basic-english
Fingerprint: HEAD 9ac7d2efce547ed5e372ecb53866711ed2b530d0 diff deba7bb90ae4 untracked e69de29bb2d1
