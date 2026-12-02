# Audit: B56, round 01 (lead)

## Verdict

changes needed: the behavior matches the contract, but the test for "order stays the same" does not catch a likely mistake (lead-1). One small text problem in README.md (lead-2).

## Code state

`Code:` from blt-loop: matches the handoff (HEAD 28154dd9407a, diff 1828a2cd66a5, untracked e69de29bb2d1). I read `git diff main` in /config/workspace/Billet-b56 (README.md, SPEC.md, src/commands.rs, tests/cli.rs).

## Findings

### lead-1 (P2) Test for topic order does not catch a changed order

- Where: tests/cli.rs:1633 `forget_removes_one_topic_and_keeps_the_rest`; product line src/commands.rs:3077 `mem.entries.remove(index)`.
- Problem: the test removes the middle of three topics (`beta` of `alpha, beta, gamma`), then removes from a list of two. In both cases `Vec::swap_remove` gives the same result as `remove`, so a change of order is not seen. Contract point 1 says the order of other topics stays the same.
- Reproduce: in a copy of the worktree, change src/commands.rs:3077 to `mem.entries.swap_remove(index);`, run `cargo test --quiet --test cli forget_`: `2 passed; 0 failed`.
- Expected: a test where at least two topics come after the removed one (for example remove the first of four topics), and it checks the exact `recall` list or file text; the `swap_remove` mutant then fails.

### lead-2 (P3) README.md paragraph line not wrapped

- Where: README.md:77.
- Problem: after the edit, the line `full memory after the workflow. If memory cannot be read, `start` keeps working and tells you to` is 96 characters; the other lines of the paragraph (README.md:74-78) are at most 78.
- Reproduce: `awk 'NR>=74 && NR<=78 {print length}' README.md` gives 77, 76, 77, 96, 78.
- Expected: the paragraph is wrapped like the rest of the file (lines up to about 78 characters), with the same words.

## Verified claims

- Gates (commands run in /config/workspace/Billet-b56): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --quiet` exit 0 (11 + 161 tests pass).
- Point 1, `forget` removes the topic, others and order stay: probe in a temp repo (`remember a`, `b` with two lines, `c`; `forget b`): file is `## a / > one`, `## c / > three`; output `forgot b`, exit 0. Test `forget_removes_one_topic_and_keeps_the_rest` asserts the exact file text (tests/cli.rs:1643-1646). Mutants: `truncate(index)` is caught (tests/cli.rs:1640); `swap_remove(index)` survives, see lead-1.
- Point 2, unknown topic fails and changes nothing: probe `blt forget nope` prints `blt: unknown topic nope`, exit 1; a second `forget b` after removing it gives `unknown topic b`. Test `forget_of_an_unknown_topic_fails_and_changes_nothing` compares memory.md bytes before and after (tests/cli.rs:1667). Mutant: unknown topic returns `Ok` without error is caught (tests/cli.rs:103 via `bad`). The message has the same form as `blt recall zz` (`blt: unknown topic zz`).
- Point 3, MCP tool same as CLI: probe over `blt mcp`: `tools/list` has `forget` with required `topic`; `tools/call forget {"topic":"zz"}` gives `isError: true`, `unknown topic zz`; `{"topic":"c"}` gives `forgot c\n` and removes the topic from the file. Parity case at tests/cli.rs:3590. Mutant: `mcp: false` on the `forget` CommandSpec is caught (`mcp_cli_parity_all_tools`, tests/cli.rs:3649).
- Help: `blt --help` lists `forget TOPIC  remove a project fact` in the memory group between `remember` and `recall`; `blt forget --help` shows usage and two examples. Text point, no mutant.
- Completion: `blt __complete 0 fo` prints `forget`. Completion is built from `COMMANDS`; `recall` and `remember` also have no topic completion (`blt __complete 1 recall ''` prints nothing), so `forget` is the same. Text point, no mutant.
- Argument errors: `blt forget` and `blt forget --json b` exit 2 with usage; `forget "bad topic!"` is refused (test tests/cli.rs:1665). `every_text_argument_by_kind` declares `("forget","topic",Topic)` (tests/cli.rs:4104) and passes.
- SPEC.md:335-337 and README.md:74-76, 337 name `forget TOPIC` and its error. Document point, no mutant.

## Not verified

- Hand-edited memory.md: probe with extra blank lines and `>one` without a space: after `forget b` the other topics keep content and order, but the file is written again in the normal form (blank lines and `> ` changed). `remember` does the same (src/commands.rs:3062-3063), so I do not count it as a break of point 1. A person decides if "stay the same" means bytes; a test with a hand-edited file would show it.
- Scope: the agent workflow text (SPEC.md:412-414, `blt start` output) names `remember` and `recall` but not `forget`. The contract does not list it. Question for the person, see decision.md.
