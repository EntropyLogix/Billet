# Audit: B129, round 34 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 9a450cc99b4f, diff 93ba82126216,
untracked 4e288f70c16a). Stage 9 (sync), fix round for D1-D5 of round 33.
Base: the stage 8 commit `9a450cc` (QB). The `tests/golden/loop/sync/**`
files have times before the round 33 handoff; the round 33 lead
re-recorded them from `v1.5.0` with the same result, so no golden changed
in this round (as the handoff says).

## Findings

None.

## Verified claims

- Gates (run by the lead): `cargo fmt --check`, `cargo clippy --locked -q
  --all-targets -- -D warnings`, the same for `x86_64-pc-windows-msvc`,
  `cargo test --locked -q` and `cargo +1.89 test --locked -q`: all exit 0
  (blt-loop 13, library 23, cli 475, loop_golden 26 in each run).
- D1 (verbatim paths and 8.3 names), by reading the code:
  - `src/loop/paths.rs:6-20`: `canonical` runs `fs::canonicalize`, then on
    Windows `GetLongPathNameW`, then drops the `\\?\` and `\\?\UNC\`
    prefixes; `plain` drops the prefixes only. `grep` of `src/loop`: no
    `fs::canonicalize` is left outside `paths.rs`, except the test at
    `src/loop/issue.rs:774-777`. So no canonical path has the verbatim
    prefix.
  - Paths given to Git: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` in
    `archive.rs:1241-1248,1277-1284,1477-1479`, `close.rs:1066-1068`,
    `close/git.rs:143`, `sync.rs:1049,1075,1086`; `-C` in
    `sync.rs:268,404,418,1113`; the file of `hash-object` in
    `status.rs:383`; the working folder of every tool in `issue.rs:71`.
    All go through `plain` or `canonical`.
  - Main checkout and registry checks: `close.rs:508-520` (Windows: the
    main checkout is `canonical` of the handoff path, so `RUNNER~1` and the
    long name give one path), compared at `close.rs:280` with the
    `canonical` top (`close/git.rs:48`); `issue.rs:235-241` makes the
    `BLT_DIR` root `canonical` on Windows; `status.rs:215,612` use
    `canonical` for the top.
  - The `#[cfg(windows)]` tests at `src/loop/paths.rs:104-138` check both
    prefixes and that the short and long names give one `canonical` path.
    On GitHub's Windows runner `TEMP` has the 8.3 name `RUNNER~1`, so the
    alias part runs there. Windows Clippy (all targets) compiles them.
  - Not run on Windows here; the proof is the navigator's CI run after the
    stage 9 commit, as the round 33 decision says.
- D2: `src/loop/sync.rs:971-999` runs the commit only when `git add`
  passed (`added && { ... }`), as `v1.5.0` line 9620-9622 (`add && commit
  || fork_stop`). Test `loop_sync_refuses_the_failed_step_and_cleans_up`,
  tag `renumber-add` (`tests/cli.rs:30981-30985,31068-31146`), both modes:
  stdout, exit 2, refusal and `Next:`, `git status` ` M
  .blt/closed/KEY.md`, HEAD subject `Close B2` and HEAD = last map line.
- D3: `number_of` keeps the digits as text (`sync.rs:137-148`); the
  compare with the target is a byte compare (`sync.rs:871`), the `used`
  list is text, sort is by value then line (`sync.rs:801-822`), the
  upstream maximum is numeric (`sync.rs:759-773`). This matches
  `fork_number_of`, `fork_local_issues` (`sort -n`) and `fork_renumber` of
  `v1.5.0` (lines 9319-9321, 9551-9625), read in this audit. Test
  `loop_sync_keeps_number_text` (`tests/cli.rs:31427-31471`), both modes.
- D4: `loop_sync_keeps_both_replay_steps_for_shell_contribute`
  (`tests/cli.rs:31247-31353`) checks the whole map after two syncs, then
  shell `contribute` finds the pick through both lines (tree of the pick =
  tree of the second replay).
- D5: `loop_sync_refuses_conflict_on_issue_not_open_upstream`
  (`tests/cli.rs:31475-31528`), both modes: stdout, stderr byte for byte,
  exit 2, HEAD and file unchanged, no lock left.
- Mutants (scratch copy, removed after; only the named test run each
  time; baseline `loop_sync_`: 23 passed):

  | Point | Mutant | Test | Result |
  | --- | --- | --- | --- |
  | D2 | commit also after a failed `add` | `loop_sync_refuses_the_failed_step_and_cleans_up` | caught (`tests/cli.rs:31075`) |
  | D3 | compare the number with the target as a number | `loop_sync_keeps_number_text` | caught (`tests/cli.rs:31447`) |
  | D4 | M7: `save_map` drops the earlier lines | `loop_sync_keeps_both_replay_steps_for_shell_contribute` | caught (`tests/cli.rs:31310`) |
  | D5 | M5: every issue key goes to `merge_issue` | `loop_sync_refuses_conflict_on_issue_not_open_upstream` | caught (`tests/cli.rs:31512`) |

  D1 has no mutant: the code is Windows only, and no Windows runner is
  here; its proof is the CI run.
- Contract notes: none in the role header; the handoff says the same.
- After the audit, the scratch files were removed and `blt-loop status`
  still shows `Code: matches the handoff`.

## Not verified

- D1 on Windows (goldens `archive/*`, `close/*`, `sync/*` and the
  `paths.rs` tests). Confirmed by: the navigator's CI run on the stage 9
  commit; a red OS there is a change of the next lead decision.
- macOS runs of the stage 9 goldens and CLI tests: the same CI run.
