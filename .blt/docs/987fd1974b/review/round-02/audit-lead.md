# Audit: B148, round 02 (lead)

## Verdict

changes needed: one P3 finding (lead-1). D1 of round 01 is done; behavior, tests and gates are good.

## Code state

`Code:` from `blt-loop audit B148`: matches the handoff (HEAD 29e3199578639b7de65a04e92b2670480d718da4 diff 1d06b0a7585a untracked e69de29bb2d1). Read as `git diff` against base 29e3199 (the merge base with `main`) in `/config/workspace/Billet-b148`: `loop/README.md`, `loop/bin/loop`, `loop/roles/auditing.md`, `tests/cli.rs`. The contract has no `Contract notes:` IDs; the handoff says `none`.

Round 02 is not a first round (no `blt reopen` in the history), so this is a later-round audit.

## Findings

### lead-1 (P3) README quotes the first-round value shorter than the output

- Where: `loop/README.md:851`
- Problem: the README says the start output says `Round kind: first round`. The output is `Round kind: first round (the first since the issue began or was reopened)` (`loop/bin/loop:297`; the test pins it at `tests/cli.rs:19779`). The quoted text in code style is not the real line.
- Reproduce: `grep -n 'Round kind' loop/README.md` gives line 851 with `` `Round kind: first round` ``; `grep -n "ROUND_KIND='first" loop/bin/loop` gives the longer value.
- Expected: the README and the output give the same value for the first round: the README quotes the full line, or the output value is `first round`. `later round` is already the same in both.

## Verified claims

- D1 done: `awk 'length>80' loop/roles/auditing.md` prints nothing (ran it). Read the diff: the item is wrapped over three lines (`auditing.md:24-26`) and the words are the same as in round 01; the pin in `loop_review_loop` joins whitespace and passes.
- Round kinds (round 01, first round after reopen, later rounds): `cargo test -q loop_audit_names_the_first_round_of_each_run`: 1 passed. Read the test: rounds 01, 04, 06 assert the first-round line after `Round: NN` for the lead and an `--extra` auditor; rounds 02, 03, 05 assert the later line.
- Lead and auditor only: read the diff: `round_kind` is called only in `role_audit` and `role_lead`; `header` prints `Round kind:` only when `ROUND_KIND` is set.
- Role text counts no rounds: read `auditing.md:24` and `:39`: "First round (`Round kind:` in the header)" and "First round:".
- Basic English: the new text in `auditing.md` and `README.md` is short and has one meaning (read).
- Gates (ran in the worktree): `cargo fmt --check` exit 0; `cargo clippy -q --all-targets -- -D warnings` exit 0; `cargo test -q`: 13 and 402 passed, 0 failed.
- Mutants: none this round. The behavior code in `loop/bin/loop` and the test did not change since round 01, where M1-M5 were all caught (round-01 audit). Round 02 changes only text (D1), which needs no mutant.

## Not verified

- An issue archived and then reopened (carried from round 01): a probe that archives an issue, reopens it and starts `blt-loop audit` would confirm the first-round line.
