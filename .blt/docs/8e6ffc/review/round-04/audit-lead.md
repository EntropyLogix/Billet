# Audit: B52, round 04 (lead)

## Verdict

accepted (no findings; round-03 D1 is done)

## Code state

`Code:` matches the handoff (HEAD 83699957c133fa3239afbcf8cec260e6ed0476ff diff 8010463e5b3c untracked e69de29bb2d1). `git status --short` in the worktree shows only the five changed files of the diff, before and after the audit. The product code in `src/instructions.rs` (read in `git diff HEAD`) is the same as in round 03.

## Findings

None.

## Verified claims

- Gates (commands run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (11 + 159 passed, 0 failed).
- Round-03 D1 (read `tests/cli.rs:2533-2660`), all inside `for nl in ["\n", "\r\n"]`:
  - `{pre}{old} extra{post}` and `{line} extra{nl}` are in `missing` (`:2574-2575`): `check` exit 1 with "Billet instructions are missing", `init` appends the current line and keeps the rest, exact bytes.
  - `{pre}{line}{nl}{old} extra{post}` is in the current-line cases (`:2595`): `check` clean, `init` writes the same bytes.
  - Replacement case `:2613-2616` and removal case `:2645-2648`: only the exact old line is replaced or removed; `OLD extra` stays.
- Mutants (copy of the worktree in a temporary directory, deleted after; `cargo test --locked -q --test cli agent_instruction_line_states`; each compiled and failed by an assertion):
  - M7 removal filter `!line.starts_with(OLD_LINE)`: caught (`tests/cli.rs:2564`).
  - M10 `has` uses `line.starts_with(wanted)`: caught (`:2554`).
  - M11 replacement uses `line.starts_with(OLD_LINE)`: caught (`:2564`).
  - Earlier rounds, run again: M1 new + old line returns `None`; M2 removal keeps the line ending; M3 `check` rejects the old line; M5 only the first old line removed; M6 replacement drops the `\r` characters; M8 `has` strips only one `\r`. All caught.
- Contract "Done when" (all rounds): new line in a new project (`tests/cli.rs:2526-2531`, `agfresh`), old line replaced (`ag-old*`), old line removed when the new line is present (`ag-both*`, `ag-cr*`), `check` clean for old and new line (`ag-cur*`, `ag-old*`), README and SPEC state the hook output with memory (`docs_state_agents_line_and_hook_memory`, and `src/commands.rs:1744-1762` read in round 02), gates pass (above).
- Points without mutants: README, SPEC and `AGENTS.md` text (text; no change this round).

## Not verified

- None.
