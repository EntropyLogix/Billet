# Handoff: B195, round 02

## Summary

D1: role texts and README now use "case group" for cases with the same
cause on one path; `Kind:` stays only for `normal use`, `forced failure`
and `rare system`. The auditing rule moved out of the list after `Kind:`,
with the new two-sentence rule. Text checks, word limits and prompt
snapshots are updated.

D2: `loop_audit_names_the_round_kind` now covers a round after a P1/P2
decision followed by a P3-only decision and expects `Round kind: later
round` for the lead and the extra auditor. Product code is unchanged.

## Changes

- `loop/roles/auditing.md`: later rounds check all cases of the same case
  group on that path; findings define a case group, write one finding for
  one case group, and name its cases; `Kind:` keeps the three values.
- `loop/roles/lead.md`: join findings of one case group (same cause, same
  path) into one decision item.
- `loop/roles/dev.md`: fix the cause and all cases of the finding's case
  group; for each fixed finding, name the case group and the tests that
  cover each case.
- `loop/README.md`: the same rules and term; a separate paragraph says
  `Kind:` has the three values and is information only.
- `tests/cli.rs`: role text checks use the new sentences; word limits are
  dev 480 and lead 400; `loop_audit_names_the_round_kind` adds round 07
  after round 05 P2 and round 06 P3 and renumbers the reopen checks to
  rounds 08 and 09.
- `tests/snapshots/loop/{audit,dev}/*/expected.json`: prompt snapshots
  updated for the role text changes.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1, case group terminology and `Kind:` separation | Case group: a group of cases with the same cause on one path in `auditing.md`, `lead.md`, `dev.md`, `loop/README.md`, checks and snapshots. `loop/roles/auditing.md:35-37,52-58`; `loop/roles/lead.md:8-9`; `loop/roles/dev.md:8-9,34-37`; `loop/README.md:1119-1139`. `grep -ni "kind" loop/roles/auditing.md loop/roles/lead.md loop/roles/dev.md` shows only `Round kind:` at `auditing.md:24` and `Kind:` at `auditing.md:53,57`; lead and dev role files have no matches. |
| D1, auditing rule placement and new sentences | Case group: finding text for same-cause cases on one path. `loop/roles/auditing.md:52-58` defines a case group and the one-finding rule outside the list after `Kind:`; `:35-37` uses the same term for later rounds. Prompt checks `tests/cli.rs:9596-9601` and `tests/cli.rs:9799-9804` assert the new sentences; `loop_review_loop` passed in `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`. |
| D1, lead and dev rules | Case group: findings joined by the lead and fixed cases by the dev, same cause and path. `loop/roles/lead.md:8-9`; `loop/roles/dev.md:8-9,34-37`. Prompt checks `tests/cli.rs:9490-9491,9804` assert the new sentences; passed in `loop_review_loop` under both test commands. |
| D1, README rules and separate `Kind:` statement | Case group: same terminology and rules in `loop/README.md:1119-1139`; separate paragraph at `:1138-1139` states the three `Kind:` values and that they are information only. |
| D1, word limits | `tests/cli.rs:9024` gives dev limit 480 and lead limit 400; `wc -w` gives dev.md 473 and lead.md 393. |
| D1, prompt snapshots | Four `expected.json` files updated for the new rendered role texts; `cargo test --locked --quiet --test loop_prompts loop_prompts` passed (1 test), full `loop_prompts` passed (23 tests). |
| D2, round after P1/P2 then P3-only decision | Case group: round-kind boundary where only the last decision is P3. `tests/cli.rs:25326-25333`: round 05 decision P2, round 06 decision P3, round 07 asserts `Round kind: later round` for lead and extra auditor. `cargo test --locked --quiet --test cli loop_audit_names_the_round_kind` passed. In a temporary copy with `&& decision_has_blocking_item(issue, issue.rounds - 1)` removed from `src/loop/review_role.rs`, the same test failed with exit 101 at `tests/cli.rs:25281`: round 07 lead had `Round kind: full round (the two last decisions both have a P1 or P2 item)`; the copy is removed. |
| Contract: round kinds, fuse, reopened issue first round | `src/loop/review_role.rs:591-608`; `loop_audit_names_the_round_kind` rounds 01 to 09 cover first, later, full, D2 later after P1/P2 then P3, and first after each reopen; passed. |
| Contract: README names full round and when it comes | `loop/README.md:1106-1139` lists the three round kinds, the full-round rule and fuse, role rules and `Kind:`. |
| Contract: gates | `cargo fmt --all -- --check`, clippy, stable tests and 1.89 tests pass; see Checks run. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` — exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` — exit 0.
- `cargo test --locked --quiet` — exit 0: 14, 63, 738 (1 ignored), 23
  passed; 0 failed.
- `cargo +1.89 test --locked --quiet` — exit 0: 14, 63, 738 (1 ignored),
  23 passed; 0 failed.
- Mutation check in temporary copy — `loop_audit_names_the_round_kind`
  failed at round 07 lead as required (exit 101); copy removed.
- `blt-loop fingerprint` in the worktree — exit 0, no untracked warning.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b195
Branch: b195-audit-later-rounds-by-kind-with-a-full-round-after-a-tail
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 520299b6e4f9 untracked e69de29bb2d1
Change: 010ebea3cce8de9c7703bf3834ccc45705f812bc
Change base: 59357a9e4261248d96deb0eb3673b006910871fa
Change tree: e0f8daff3093c3ed24816628761dc5a83f5de275
