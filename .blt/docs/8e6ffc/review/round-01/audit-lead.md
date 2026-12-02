# Audit: B52, round 01 (lead)

## Verdict

changes needed

Code meets every contract point and the gates pass. One contract gap (lead-1): when the old and the new line are both in `AGENTS.md`, `init` keeps both forever, so an agent still reads "run `blt start` before you begin" and runs it a second time. The contract (point 3, "a file with the new line stays byte-for-byte") asks for this behavior, so a fix needs a contract change by the person.

## Code state

`Code:` line from `blt-loop audit B52`: matches the handoff (HEAD 83699957c133fa3239afbcf8cec260e6ed0476ff diff 337cfc4802ba untracked e69de29bb2d1). Read in `/config/workspace/Billet-b52`, branch `b52`, as `git diff` against `main` (merge base 83699957).

## Findings

### lead-1 (P2) Old and new line together stay forever

- Where: `src/instructions.rs:42` (`update` returns `None` when the new line is present); contract point 3; test `ag-both*` in `tests/cli.rs` (`agent_instruction_line_states_preserve_outside_bytes`).
- Problem: a file gets both lines when a person with an older `blt` (1.3.0) runs `blt init` in a project that has the new line: the old `blt` does not know the new line and appends the old one. After that, the new `init` changes nothing, and `check` reports "clean". The old line stays in the agent's context and tells it to run `blt start` before it begins, which is the double run that B52 removes.
- Reproduce (probe in a temporary directory, deleted): `blt 1.3.0` from PATH as OLD, `target/debug/blt` of the worktree as NEW. `git init; NEW init --no-hooks; OLD init --no-hooks` → `AGENTS.md` has 2 `tracks work with` lines. `NEW init --no-hooks` again → still 2 lines (new and old); `NEW check` → clean.
- Expected: by the current contract, this is the required behavior. If the person changes point 3: when the new line is present, `init` removes every old line with its line ending and changes no other bytes; a file with only the new line stays byte-for-byte.

## Verified claims

- Point 1, new fixed line, same with and without hooks: `src/instructions.rs:27` holds the exact contract text (compared by reading); `init` writes only `LINE` through `update`. Probe: new project, `init --no-hooks` twice → one new line.
- Point 2, `check` accepts both lines: `present` = `has(LINE) || has(OLD_LINE)` (`src/instructions.rs:39`). Tests `ag-cur*`, `ag-old*`, `ag-both*` assert exit 0 and "clean". Probe: old project upgraded → `check` "registry is clean".
- Point 3, `init` replaces the old line in place: test `ag-old*` asserts exact bytes for LF and CRLF, alone, between text, at end without newline, twice. Probe: project made by `blt 1.3.0`, then new `init` → one line, the new one.
- Point 4, hook output includes memory: `cmd_start` hook branch calls `start_memory` (`src/commands.rs:1749`); test `session_start_hook_payload_includes_memory_and_is_read_only` (`tests/cli.rs:2011-2024`) asserts the remembered fact is in the payload and equals `start --json`. README:565 and SPEC:88 now say "the workflow and the project memory"; `grep` finds no "memory contents" or "reads no memory" left in README, SPEC or `loop/`.
- Point 5, docs and tests updated: `AGENTS.md:23`, README:518, SPEC:347 have the new line; SPEC:359 quotes the old line; test `docs_state_agents_line_and_hook_memory` checks this.
- Gates in the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked -q` exit 0, 11 + 159 passed.
- Mutants (copy of the worktree in a temporary directory, deleted; only `agent_instruction_line_states_preserve_outside_bytes` run; each mutant compiled):
  - M1 `present` drops the old line → killed.
  - M2 `update` appends instead of replacing the old line → killed.
  - M3 replaced line always ends with `\n` → killed (CRLF case).
  - M4 only the first old line replaced → killed.
  - M5 no early return when the new line is present → killed (`ag-both*`).
  - M6 lines compared after `trim` → killed.
- Without mutants: point 4 and point 5 are documents and text, checked by reading and `grep`; the Basic English rule is text, read by hand: the new line is short and has one meaning.
- Handoff "Disputed": work in the linked worktree follows AGENTS.md; the line text was chosen by the person before the issue (contract quotes it). No finding.

## Not verified

- Behavior of real agent clients with the new line (whether they skip `blt start` when the hook text is in context). Would need a session test in each client. B53 (proposed) covers the related "Run `blt start`" sentence in the workflow text.
