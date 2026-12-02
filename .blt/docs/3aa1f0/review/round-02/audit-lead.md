# Audit: B56, round 02 (lead)

## Verdict

accepted: D1 and D2 from round 01 are done, all gates pass. One small wrong line number in the handoff (lead-1, P3), no code change needed.

## Code state

`Code:` from blt-loop: matches the handoff (HEAD 28154dd9407a, diff e99c4ab2bfb3, untracked e69de29bb2d1). I read `git diff main` in /config/workspace/Billet-b56 (README.md, SPEC.md, src/commands.rs, tests/cli.rs). Product code is the same as in round 01 (`cmd_forget`, src/commands.rs:3067-3081).

## Findings

### lead-1 (P3) Handoff names the wrong assertion for the D1 mutant

- Where: .blt/docs/3aa1f0/review/round-02/handoff.md, D1 evidence row; tests/cli.rs:1664-1668.
- Problem: the handoff says the `swap_remove` mutant fails "at the `assert_eq!` on `recall` (tests/cli.rs:1664)". It fails at tests/cli.rs:1665, the exact memory.md text. `recall` without a topic sorts the names (src/commands.rs:3093-3094), so the `recall` assertion at 1664 cannot see a changed order.
- Reproduce: in a copy, change src/commands.rs:3077 to `mem.entries.swap_remove(index);`, run `cargo test --quiet --test cli forget_`: `panicked at tests/cli.rs:1665:5`, `2 passed; 1 failed`.
- Expected: the evidence names the line that catches the mutant. The test itself is correct: the file assertion catches the order change, as D1 asks. No change to code or tests.

## Verified claims

- Gates (run in /config/workspace/Billet-b56): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --quiet` exit 0 (11 + 162 tests pass).
- D1 (round 01): test `forget_keeps_the_order_of_the_topics_after_the_removed_one` (tests/cli.rs:1657) makes topics a, b, c, d, forgets `a`, checks `recall` and the exact file text. Mutant `swap_remove(index)` at src/commands.rs:3077 in a temp copy: caught (fails at tests/cli.rs:1665, see lead-1). With the real code the test passes (full suite above). Done-when of D1 is met.
- D2 (round 01): `awk 'NR>=74 && NR<=79 {print length}' README.md` prints 77 76 77 79 71 23; no value above 80. `git diff main -- README.md`: the paragraph has the same words as in round 01 plus the `blt forget TOPIC` text; the only other hunk adds `blt forget TOPIC` to the command list (README.md:338). `memory_documentation_describes_automatic_loading_and_size_warning` passes. Text point, no mutant.
- Points 1-3 of the contract: product code not changed since round 01 (same `cmd_forget`, `ARGS_FORGET`, `CommandSpec` in the diff), so the round 01 probes and mutants for the unknown-topic error and MCP parity still hold; their tests pass in the full suite above. No new mutants: no new product code.
- Rejected points of round 01 (workflow text, normal-form rewrite): still decided by the person; not checked again.

## Not verified

None.
