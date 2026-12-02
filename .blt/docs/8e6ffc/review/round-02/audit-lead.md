# Audit: B52, round 02 (lead)

## Verdict

changes needed (one P3 finding; D1 of round 01 is done)

## Code state

`Code:` matches the handoff (HEAD 83699957c133fa3239afbcf8cec260e6ed0476ff diff 1b55a834d271 untracked e69de29bb2d1). `git status --short` in the worktree shows only the five changed files of the diff.

## Findings

### lead-1 (P3) `check` and `init` disagree on an old line that ends with `\r\r\n`

- Where: `src/instructions.rs:30` (`bare`), `:35` (`has`), `:43` (`update`).
- Problem: `has` uses `str::lines()` (which removes `\r\n`) and then `bare` (which removes one more `\r`), so `OLD\r\r\n` counts as the old line. The removal and replacement paths use `split_inclusive('\n')` and `bare`, which removes only `\n` and one `\r`, so the same line is `OLD\r` and does not match. Result: `check` accepts the file, but `init` does not replace or remove the old line (it writes the same bytes back). SPEC:351 says "a trailing `\r` is ignored", and contract point 3 says `init` replaces the old line.
- Reproduce (probe with `target/debug/blt` in a temporary Git repository, after `blt init --no-hooks`):
  - AGENTS.md = `OLD\r\r\n`: `blt check` exit 0; `blt init --no-hooks` leaves `OLD\r\r\n` (no current line in the file).
  - AGENTS.md = `NEW\nOLD\r\r\n`: `blt check` exit 0; `blt init --no-hooks` leaves `NEW\nOLD\r\r\n` (old line not removed).
- Expected: one rule for "this line is the old line" in `check`, replacement and removal. Either `init` replaces/removes such a line (keeping the rest of its ending), or neither `check` nor `init` counts it as the old line.

## Verified claims

- Gates (commands run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (11 + 159 passed, 0 failed).
- Round 01 D1 (read `src/instructions.rs:44-53` and `tests/cli.rs:2620-2649`): with the new line present, `update` keeps every line whose `bare` text is not the old line, so each old line goes with its own ending. The five `ag-both*` cases run for `\n` and `\r\n` and assert exact bytes (`init_writes`, `tests/cli.rs:2560-2565`), `check` clean before and after (`check_unchanged`, which also asserts `AGENTS.md` and `.blt` bytes unchanged), and a second `init` with no change. Cases: old before, old after, old before and after, two old lines, old at end of file without newline. Matches the D1 "Done when".
- Only new line stays byte-for-byte: `ag-cur*` (`tests/cli.rs:2588-2598`).
- Only old lines replaced in place: `ag-old*` (`tests/cli.rs:2600-2619`).
- README:526-529 and SPEC:363-367 state the rule (read).
- Probes beyond the handoff (temporary repository, built binary): `OLD` with no newline gives `NEW`; `OLD\r` at end of file gives `NEW\r`; `NEW\nOLD\r` gives `NEW\n`; `OLD\r\nNEW\n` gives `NEW\n`; `OLD ` (trailing space) is not the old line and is kept, as SPEC "equals it exactly" says.
- Hook memory (contract point 4): `src/commands.rs:1744-1762` builds the hook payload from `start_memory` and `start_context`, so it includes memory; README:566-569 and SPEC:88-91 now say so; `docs_state_agents_line_and_hook_memory` (`tests/cli.rs:2652`) checks the text.
- Mutants (copy of the worktree in a temporary directory, `cargo test --locked -q --test cli agent_instruction_line_states`; each compiled and failed by an assertion):
  - M1: new + old line returns `None` (round 01 behavior): caught.
  - M2: removal keeps the old line's ending: caught.
  - M3: `check` does not accept the old line: caught.
  - M4: replacement always ends with `\n`: caught.
  - M5: only the first old line is removed: caught.
- Points without mutants: README/SPEC/AGENTS.md text (text, checked by reading and by `docs_state_agents_line_and_hook_memory`); lead-1 (found by probe).

## Not verified

- None.
