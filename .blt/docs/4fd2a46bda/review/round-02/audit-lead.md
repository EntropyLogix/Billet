# Audit: B195, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 520299b6e4f9 untracked e69de29bb2d1). Read as a diff against `main` 59357a9 in `/config/workspace/Billet-b195`. `blt-loop fingerprint` after the checks gives the same line.

## Findings

None.

## Verified claims

- Round 01 D1, read in the diff: `auditing.md:35-37,52-58`, `lead.md:8-9`, `dev.md:8-9,34-37` and `loop/README.md:1119-1139` use "case group" and say what it means (same cause, same path). The rule is before the list with `Kind:`, not after the `Kind:` line. The README says in its own paragraph that `Kind:` has three values and is information only.
- Round 01 D1, all cases: `grep -n -i "kind"` on the three role files shows only `Round kind:` (`auditing.md:24`) and the `Kind:` field (`auditing.md:53,57`). In `loop/templates`, `loop/SKILL.md` and the other role files, the only match is the `Kind:` field of `templates/audit.md:11`. "Six problem kinds" in the README is older text for the case list, not for a case group.
- Round 01 D1, checks: `loop_review_loop` has the new sentences (`tests/cli.rs:9490-9491,9596-9601,9799-9804`). `wc -w` gives 473 for `dev.md` (limit 480) and 393 for `lead.md` (limit 400). A word diff of the four snapshots shows only the new role texts.
- Round 01 D2: in `loop_audit_names_the_round_kind`, round 05 has P2, round 06 has P3, and round 07 expects `later round` for the lead and the extra auditor.
- Round kind code, `src/loop/review_role.rs:587-609`: reads the two previous `decision.md` files; no agent counts.
- Mutants in a copy, only `loop_audit_names_the_round_kind` run; it passes there without a mutant (exit 0). All six are caught (exit 101):
  - last decision not read: round 07 (the mutant D2 names);
  - decision before the last not read: round 04;
  - P1 not counted: round 05;
  - P2 not counted: round 05;
  - P3 counted: round 03;
  - reopen ignored for the first round: round 08.
- Points without mutants: the role texts and the README (text).
- Gates in the worktree, default `TMPDIR`: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: exit 0. Both test runs: 14, 63, 738 (1 ignored), 23 passed; 0 failed.

## Not verified

- Report 2 says that `loop_engine_answer_reads_issue_again_under_lock` and `loop_engine_session_stop_reads_issue_again_under_lock` failed in one full run. They passed in my two full runs. Repeated full runs on `main` would show if they fail at times without this change.
- Other operating systems.
