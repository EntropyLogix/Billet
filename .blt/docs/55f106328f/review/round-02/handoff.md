# Handoff: B298, round 02

## Summary

D1 as changed by the navigator note: `navigate` shows a warning line for a refused write entry and starts as normal; `navigate load` does not read write directories, so it never stops. D2: `config --show` prints the `Write dirs:` lines when the global file is invalid.

## Changes

- `src/loop/navigate.rs` (`print_start`): after the `Extra:` lines, one line `Warning: write directory refused, so dev and closer do not start: ENTRY: REASON` when an entry is refused. No refusal.
- `src/loop/config.rs` (`settings_block`): the invalid-file path prints the `Write dirs:` lines (before `Stats:`, as in the valid path), then the loop file problems.
- `tests/cli.rs`: two new tests; four exact texts of invalid-file output got the `Write dirs: none (not set)` line.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `loop_write_dirs_refused_entry_only_warns_the_navigator`: `navigate` exits 0, prints `Role:  navigator` and the warning with entry and reason; `navigate load --list` exits 0 with no refusal. Dev and closer still refuse: `loop_write_dirs_refuse_wide_and_hidden_paths` |
| D2 | `loop_write_dirs_show_in_config_with_an_invalid_global_file`: `{"write":[]}` prints `Write dirs: none (not set)` and `write: not a JSON object`. Valid and refused output unchanged (other write_dirs tests pass) |
| Fails without fix | With both edits removed: `cargo test --test cli loop_write_dirs_` fails exactly these two tests (assert at the warning line and at `Write dirs:`); with the edits all 11 pass |
| Gates | `cargo fmt --check` ok; `cargo clippy --all-targets -- -D warnings` ok; `cargo test` all pass (cli 1100, 1 ignored as before) |

## Contract notes

None.

## Checks run

`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

## Disputed

D1 is done as the navigator's note on B298 says (not as the decision text). The contract text (point 3, "stops every command that starts or prints a role") was not changed; the navigator note records the exception for `navigate` and `navigate load`.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b298
Branch: b298-let-a-project-give-its-roles-more-directories-to-write-to
Fingerprint: HEAD fa38d30e8fbeeacb4229839f18f33db5f24c458b diff 8b380c5ea3f6 untracked bfadb158f1d9
