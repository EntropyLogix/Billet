# Handoff: B76, round 01

## Summary

New form `blt-loop config --show`: it prints the loop mode, the loop file,
`invoke`, the role rows of each profile and the problems, and exits 0. The
header of `blt-loop config` shows the same block in place of the old
`Loop file:` line. Other arguments are refused with
`usage: blt-loop config [--show]`, exit 2.

## Changes

- `loop/bin/loop`:
  - `mode_block` (1011): today's `Loop mode:` lines, taken out of `role_config`.
  - `settings_block` (1020): `Loop file:`, `Invoke:`, profile rows or a
    `Profile: none: ...` line, `Problems:`. Agent problems come from
    `agent_problems` (the function `work` uses), for every agent of every
    profile, only when the file has no problems.
  - `role_config` (1049): parses `[--show]`; `--show` prints `mode_block`
    and `settings_block` and returns 0; the header uses the same two.
  - `PROFILES_FILTER` (2836), `AGENTS_FILTER` (2848): jq filters for all
    profiles in file order, and for their agents.
  - `role_rows` (3757): the row format of `print_roles`, now shared;
    `print_roles` calls it.
  - usage (48): `config [--show]` with the design's text.
- `loop/SKILL.md`: `config [--show]` in `description` and `argument-hint`.
- `loop/README.md`: one paragraph on `config [--show]`.
- `loop/roles/config.md`, step 6: names the lines from `Loop file:` to
  `Problems:`, because the old `Loop file:` line no longer holds the
  problems.
- `tests/cli.rs`: new test `loop_config_show_prints_the_settings`
  (15298); old `config` header assertions changed to the new block in
  `loop_config_role`, `loop_file_with_invoke_and_without_supervisor`,
  `loop_config_shows_the_loop_file_and_probes_agents`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Exact output, no loop file | `tests/cli.rs:15376` (`assert_eq!` on stdout), case 1 |
| Exact output, one profile | `tests/cli.rs:15376`, case 2 (`Profile solo (default)` and 5 rows) |
| Exact output, two profiles and a default | `tests/cli.rs:15376`, case 3: file order `first`, `second (default)`; `audit-2    agy, gemini, default effort`; `Invoke: here` |
| Exact output, problem in the file | `tests/cli.rs:15376`, case 4: `Invoke: off (the loop file is not valid)`, refusal line, 3 problems with the texts of `LOOP_FILTER` |
| Exact output, valid file with agent problem | `tests/cli.rs:15376`, case 5: rows shown, `agent codex is not on PATH` and the missing skill line |
| Exact output, file without `"supervisor"` | `tests/cli.rs:15376`, case 6: `Invoke: session`, `Profile: none: work runs every role ...` |
| Exit 0 in all cases, stderr empty | `tests/cli.rs:15370` and the next assertion |
| `config --show` writes no file | `tests/cli.rs:15379`: `tree_bytes` of the whole test root equal before and after, each case |
| `config` header has the same block | `tests/cli.rs:15384`: header starts with `Role:`, `Root:`, the exact `--show` output, then `Read:` (each case) |
| `config X` refused with new usage | `tests/cli.rs:10574` (`config x`), `tests/cli.rs:15391` (`config --show x`, `config --shows`), exit 2 checked by `loop_checked_refused` |
| `loop_shows_people_only_the_usage_forms` passes | `cargo test`: passed; it compares the usage forms with `argument-hint` |
| `Loop mode:` as now, with its problems | not changed: same code moved to `mode_block`; `loop_config_role` checks the unset and `worktree` lines; the invalid-section form not tested in `--show` |
| Gates | see Checks run |

## Contract notes

No `Contract notes:` in the header.

## Checks run

- `cargo fmt`: done (it reformatted `tests/cli.rs`).
- `cargo clippy --quiet --all-targets -- -D warnings`: exit 0, no output.
- `cargo test --quiet`: all pass (11, 198 and 0-test suites; 0 failed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b76
Branch: b76-let-blt-loop-config-show-the-current-settings
Fingerprint: HEAD e48756ffa858345bd7d1019de4c7344081dbf43f diff 7531fd49a743 untracked e69de29bb2d1
