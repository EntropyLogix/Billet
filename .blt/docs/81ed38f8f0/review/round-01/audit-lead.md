# Audit: B215, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff (HEAD 27d3c26, diff 2d60da59febe, untracked 5ffa49e42e24).

## Findings

None.

## Verified claims

- Own usage for `--help` and `-h`, exit 0, nothing written: checked by a probe on the built binary. Cases: `navigate save --help`, `navigate load -h`, `navigate decide --help`, `navigate cruise stop -h`, `navigate show chapter X -h`, `navigate close thread -h`, `navigate move decision -h`, `navigate rename chapter -h`, `session start -h`, `session -h`, `work --help`, `work -h x`, `audit B1 --extra -h`, `_engine --help`. Each printed only its own usage, code 0. Git status of the worktree unchanged.
- `blt-loop --help` and `help` print the full usage: checked by a probe (`help`, `bogus --help`).
- `--` ends help scan (`navigate save -- --help` saves the text): checked by a probe. The probe wrote navigator state 3 in the state folder; I removed that file.
- Test fails when a command lacks its own usage: checked by mutant (below) and by reading `tests/cli.rs` (`loop_help_prints_only_each_command_usage_without_writing`).
- Gates: `cargo fmt --check` 0, `cargo clippy --locked --all-targets -D warnings` 0, `cargo test --locked --test cli loop_help` passed. I did not rerun the full suite; the handoff reports it passed.
- Mutants, in a copy under `tmp/`, run with the family test only:
  - `-h` dropped from `wants_help`: test fails (caught).
  - navigate depth always 1 (`Some(_) => 1`): test fails (caught).
  - `Dev` handler removed from the table: test fails (caught).
- Edge cases from the list: files missing/unreadable/empty, tool failing mid-change, parallel work, submodules, renames, other OS or case-insensitive file system, rerun/stop: not used here, because help only reads arguments and prints; no file, git or process work happens before the help check (`src/loop/main.rs:212`).
- Contract notes: handoff says `None`; the issue has no `Contract notes:` IDs.

## Not verified

- Full test suite in this session (161 s). Would confirm: `cargo test --locked`.
- Behavior of `navigate bogus --help`: prints the navigate usage, code 0. Outside the contract; judged fine.
