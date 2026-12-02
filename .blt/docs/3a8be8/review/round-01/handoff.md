# Handoff: B49, round 01

## Summary

The lead now uses finished reports without asking when no report is "in progress", asks once by report number otherwise, and asks again only for a new report. The role header says `(no other auditor reports)`. The fact that crew cannot see auditors that have not started moved from the prompt to `crew/README.md`. Work is in the linked worktree `../Billet-b49` on branch `b49` (AGENTS.md: every issue in its own worktree), not committed.

## Changes

- `crew/roles/lead.md` step 2: new text from contract point 1, in short Basic English. Removed "crew cannot see auditors who have not started".
- `crew/roles/lead.md` steps 3 and 4: shorter wording with the same rules, to stay under the 250-word test limit (contract point 3): "one short list of every contract or scope point", "Record the answers", "each change with its ID, place, exact change and completion evidence", "add: the next round starts with". Removed "for the developer" after `{{DECISION}}`; the decision template and the dev role already say who reads it.
- `crew/bin/crew:1015`: `(no auditor reports yet)` became `(no other auditor reports)`.
- `crew/README.md` ("Role details", paragraph on the lead and extra auditors): added "Crew sees an auditor only after it starts, so `status` and the lead cannot show auditors that have not started." Before this change the fact was only in `lead.md`, not in the README.
- `tests/cli.rs`: updated the lead-text assertions and added new ones (below).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Step 2 text: no report "in progress" → use finished ones, do not ask; else ask once by number; ask again only for a new report | `tests/cli.rs:8080` (`crew_review_loop`), assertion on `lead_prose` with the full three sentences; passes |
| 1. Tell the person which reports you used | `tests/cli.rs:8089`; passes |
| 1. "crew cannot see auditors" removed from the prompt | `tests/cli.rs:8092` asserts the lead output does not contain it; `grep -rn "cannot see auditors" crew` → no match |
| 1. Fact kept in `crew/README.md` for people | `tests/cli.rs:7403` asserts the README contains "`status` and the lead cannot show auditors that have not started"; passes |
| 2. Header prints `(no other auditor reports)` | `tests/cli.rs:8533` asserts `\n       (no other auditor reports)\nWrite: ` in the lead output for an issue with no other reports; passes |
| 3. Tests updated | old asserts "Use finished reports" and "ask the person once whether to wait" replaced (`tests/cli.rs:8080-8092`); "Give every point a verdict" now checked on `lead_prose` (`tests/cli.rs:8093`) because the new line break splits it |
| 3. `lead.md` under the word limit | `wc -w crew/roles/lead.md` → 249; limit test `tests/cli.rs:7410` (`< 250`) passes |

## Checks run

In `/config/workspace/Billet-b49`:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -q -- -D warnings` → exit 0, no output
- `cargo test -q` → exit 0; 11 + 158 tests passed, 0 failed

## Disputed

- The steps 3 and 4 wording changes are outside contract point 1, but contract point 3 needs `lead.md` under the word limit: the new step 2 alone gave 256 words. The rules in steps 3 and 4 are the same; only "for the developer" is dropped. The audit may check that no meaning was lost.
- The crew header named the main checkout as the worktree; AGENTS.md comes first and needs a linked worktree, so the code is in `../Billet-b49`, branch `b49`. The lines below name it.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b49
Branch: b49
Fingerprint: HEAD 2488fc68280a456ab026eea39723a1d57e406610 diff 3cf4edc22110 untracked e69de29bb2d1
Change: 76bbac54ed7b13deefe8e56f752d335f2dead9b7
