# Audit: B38, round 06 (lead)

## Verdict

changes needed: three mutants survive (lead-1 to lead-3). All gates pass and all round-05 decision items (D1 to D5) are done.

## Code state

`Code:` line from crew: matches the handoff (HEAD 3e0a77f, diff 860a62c9e93c, untracked e69de29bb2d1). Audited in `/config/workspace/Billet-b38`, branch `b38-let-crew-roles-act-on-contract-decisions`.

## Findings

### lead-1 (P2) The test for a revise reason that only contains "architect first:" passes by chance

- Where: `crew/bin/crew:253-256` (`case ${revised#* UTC revised: }`), test `tests/cli.rs:8227-8231` (`crew_roles_act_on_the_person_s_contract_decisions`, revise "the architect first: wrong form").
- Problem: Mutant M22 changes `'architect first:'*)` to `*'architect first:'*)` (the prefix check is lost). `cargo test --test cli crew` still passes. The test step after "the architect first: wrong form" expects the approve line, but the issue already has an architect note "contract ready: again" from the same second. With the mutant, that note counts as "at or after" the revise, so the result is the approve line anyway. The step does not test the prefix rule.
- Reproduce: probe run by the lead with the real `blt` build: new issue, `blt approve`, `blt revise ID --reason "the architect first: wrong form"`, no architect note. The real crew gives `Next: a person approves it (blt approve B1), ...`; the M22 crew gives `Next: blt-crew architect B1 (the last blt revise sends it to the architect first)`. The test suite does not see this difference.
- Expected: a test where a revise reason that does not start with `architect first:` or `designer first:` comes with no earlier ready note of that role, so M22 fails `cargo test --test cli crew`.

### lead-2 (P3) A "contract ready:" note by another role is not tested

- Where: `crew/bin/crew:258` (`grep "^- [^ ]* [^ ]* UTC $role: $ready"`), test `crew_roles_act_on_the_person_s_contract_decisions`.
- Problem: Mutant M23 changes the grep to `grep "UTC [a-z]*: $ready"` (a ready note of any role counts). `cargo test --test cli crew` still passes.
- Reproduce: lead probe: `blt revise ID --reason "architect first: big"`, then `blt note ID --by dev "contract ready: not the architect"`. Real crew: `Next: blt-crew architect B2 (...)`. M23 crew: `Next: a person approves it (blt approve B2), ...`.
- Expected: a test where another role leaves `contract ready:` (or `design ready:`) after an architect-first (or designer-first) revise and the `Next:` line still names the chosen role, so M23 fails.

### lead-3 (P3) The README "without that yes" sentence is not tested

- Where: `crew/README.md:304-305`, README checks `tests/cli.rs:7342-7356`.
- Problem: Mutant M32 deletes "Without that yes, the description stays as it is and the decision goes into the handoff or `decision.md`." `cargo test --test cli crew` still passes. This is contract point 2, second sentence, in the README (contract point 7).
- Reproduce: delete that sentence in a copy and run `cargo test --test cli crew`: 54 passed.
- Expected: a README check for this sentence, so M32 fails.

## Verified claims

Gates, run by the lead in `/config/workspace/Billet-b38`: `cargo fmt --check` exit 0; `cargo clippy --all-targets --all-features -- -D warnings` exit 0; `cargo test --all-targets --all-features` exit 0 (123 + 11 passed); `git diff --check main` exit 0.

Round-05 decision:

- D1: `git worktree list` shows `/config/workspace/Billet-b38 3e0a77f [b38-let-crew-roles-act-on-contract-decisions]`; `git diff main --stat` there lists only `crew/README.md`, `crew/bin/crew`, `crew/roles/common.md`, `crew/roles/dev.md`, `tests/cli.rs`; `git -C /config/workspace/Billet diff HEAD --stat -- crew tests` is empty; the handoff has the worktree, branch and a matching fingerprint. Done.
- D2: `tests/cli.rs:7614` (dev) and `:7868` (lead) have the lines; mutants M5 and M6 killed. Done.
- D3: `tests/cli.rs:7635`; mutant M17 killed. Done.
- D4: `tests/cli.rs:7351-7352`; mutants M27 and M28 killed. Done.
- D5: `tests/cli.rs:7615`; mutant M26 killed. Done.

Mutants, each in a copy of the worktree in a temporary directory (deleted), run with `cargo test --test cli crew`:

| Point | Mutant | Result |
| --- | --- | --- |
| 1 | M1 dev: drop "only after the person says yes" | killed |
| 1 | M2 lead: drop "only after the person says yes" | killed |
| 2 | M3 dev: drop "show the exact replacement text" | killed |
| 2 | M4 lead: same | killed |
| 2 | M5 dev: drop "Without yes, do not update ..." | killed |
| 2 | M6 lead: drop "Without yes, do not update ..." | killed |
| 3 | M7 dev: note text "contract changed: ..." | killed |
| 3 | M8 lead: same | killed |
| 3 | M9 lead: note `--by dev` | killed |
| 4 | M10 dev: drop "Change only those points; keep ..." | killed |
| 4 | M11 lead: drop "Change only those points" | killed |
| 5 | M12 lead: drop "Name every contract point changed ..." | killed |
| 6 | M13 dev: drop `unclaim` step | killed |
| 6 | M14 dev: drop `revise` step | killed |
| 6 | M15 dev: drop dev note step | killed |
| 6 | M16 dev: drop `status` step | killed |
| 6 | M17 dev: drop "then stop" | killed |
| 6 | M18 crew: `first_role` returns nothing | killed |
| 6 | M19 crew: ready note never counts | killed |
| 6 | M20 crew: ready note before the revise counts | killed |
| 6 | M21 crew: first revise instead of last | killed |
| 6 | M22 crew: reason matched anywhere | survived (lead-1) |
| 6 | M23 crew: ready note of any role counts | survived (lead-2) |
| 6 | M24 crew: ready note in the same second does not count | killed |
| 6 | M25 crew: designer first maps to architect | killed |
| 6 | M33 crew: designer waits for "contract ready:" | killed |
| 6 | M26 common: drop "your role names the only exceptions" | killed |
| 7 | M27 README: drop point-5 auditors sentence | killed |
| 7 | M28 README: drop `blt unclaim ID` | killed |
| 7 | M29 README: drop "A lead's decision names every changed contract point" | killed |
| 7 | M30 README: drop the note sentence | killed |
| 7 | M31 README: drop "changes only those points" | killed |
| 7 | M32 README: drop the "without that yes" sentence | survived (lead-3) |

Contract point 5, second sentence: `crew/roles/auditing.md:14` tells auditors to audit against the issue description, which they read with `blt show` when they start. No change was needed there.

## Not verified

- Timestamps have one-second steps: an architect or designer ready note written in the same second as the later revise counts as done. Not reachable in normal use (a person runs the revise after the role's session ends); a test with a fixed old timestamp would confirm or rule it out.
