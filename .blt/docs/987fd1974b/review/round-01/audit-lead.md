# Audit: B148, round 01 (lead)

## Verdict

changes needed: one P3 finding (lead-1). The behavior, the tests and the gates are good.

## Code state

`Code:` from `blt-loop audit B148`: matches the handoff (HEAD 7eafcc14c668667db552becaac0533f6d9c4fea1 diff f0da23dba4f8 untracked e69de29bb2d1). Read as `git diff` against base 7eafcc1 (the merge base with `main`) in `/config/workspace/Billet-b148`. The contract has no `Contract notes:` IDs, and the handoff lists none.

This is round 01, so this audit is a first-round audit (B146): six kinds and a mutant for every behavior point.

## Findings

### lead-1 (P3) The new rule line in auditing.md is not wrapped like the rest of the file

- Where: `loop/roles/auditing.md:24`
- Problem: the line `- First round (`Round kind:` in the header): check each kind below. Under "Verified claims", write for` is 104 characters. Every other line of the file is wrapped under 80 characters.
- Reproduce: `awk 'length>80{print FNR": "length}' loop/roles/auditing.md` prints only `24: 104`.
- Expected: the item is wrapped like the lines around it; the text stays the same, so the pins in `loop_review_loop` (they join whitespace) still pass.

## Verified claims

- Round 01 is a first round; the first round after `blt reopen` is a first round; a later round of the same run is not: read `loop_audit_names_the_first_round_of_each_run` (tests/cli.rs, new test): rounds 01, 04 (after first reopen) and 06 (after second reopen) assert the first-round line after `Round: NN` for lead and `--extra` auditor, and not the later line; rounds 02, 03, 05 the reverse. Ran it: passes.
- blt-loop tells the auditor and the lead: `round_kind` is called in `role_audit` (extra auditors) and `role_lead`, and `header` prints `Round kind:` only when set, so other roles do not print it. Probe: `blt-loop dev` on a probe issue prints no `Round kind:` line.
- Role text counts no rounds: `grep -rn -i 'round 01' loop/roles loop/SKILL.md loop/templates` finds nothing; `auditing.md` says "First round (`Round kind:` in the header)" and "First round:". Text point; no mutant.
- README says "the first round" and defines it (`loop/README.md:848-851`). `loop/README.md:304` keeps `round 01` in an example of status output, which is right. Text point; no mutant.
- Basic English: the new text in `auditing.md`, `README.md` and the `Round kind:` value is short and has one meaning.
- Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo test`: 402 + 13 passed, 0 failed.
- Mutants (in a copy in a temporary directory, only `loop_audit_names_the_first_round_of_each_run` run):
  - M1 kind uses only `ROUNDS -eq 1` (reopen ignored): caught (FAILED).
  - M2 `round_kind` not called in `role_audit`: caught.
  - M3 `round_kind` not called in `role_lead`: caught.
  - M4 `-ge 1` (every round is first): caught.
  - M5 only the first reopen counts (`REOPEN_ROUNDS` keeps the first value): caught.
- Edge case (probe): issue closed with no review, then reopened and submitted: round 01 prints the first-round line (ROUNDS 1, REOPEN_ROUNDS 0). `blt reopen` on an open issue is refused (`blt: issue B1 is already open`), so no reopen can come inside a run.
- The six kinds:
  - files: checked by a probe: with the round-01 handoff missing, the lead start prints the `Code:` warning and still the right `Round kind:` line; the kind comes from the issue history in `blt show`, not from files.
  - a tool that fails in the middle of a change: not used here, because `round_kind` changes nothing; it only reads the history.
  - work at the same time: not used here, because the kind is computed from one read of the issue history at each start.
  - the repository: not used here, because the history is in the registry, not in git history, submodules or paths.
  - the system: not used here, because the code is POSIX `sh` arithmetic (`#!/bin/sh`, `$(( ))`, `[ -eq ]`) with no new tool.
  - a run started again, a run stopped: checked by the test: in each round it starts the lead and then an extra auditor on the same round, and both print the same kind; the kind is computed again at each start, so a stopped run leaves no state.

## Not verified

- An issue archived and then reopened: the kind uses the same `ROUNDS` and `REOPEN_ROUNDS` as the round number, so it is right when the round number is right; not probed here.
