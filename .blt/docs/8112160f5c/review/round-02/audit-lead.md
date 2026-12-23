# Audit: B283, round 02 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B283` printed `Code: matches the handoff (HEAD b4d86d1011f7689dbaffbcf329808337028356e6 diff a362e87ebd83 untracked e69de29bb2d1)`. I read the code in `/config/workspace/Billet-b283` as a diff against `main` (changes not committed).

## Findings

### lead-1 (P3) Two `.blt/loop.json` branches in the `receive` main check have no test

- Kind: rare system
- Where: `src/loop/receive/preflight.rs:760-765` (overlap check) and `src/loop/receive/preflight.rs:810` (skip in the staged check loop)
- Problem: Case group: the new `.blt/loop.json` branches in `check_main_changes_with`.
  1. Mutant `M-D1` (`if all_paths.iter().any(...)` changed to `if false`, so a `.blt/loop.json` in main that the pull request also changes is let through) survived `cargo test --locked --test cli -- loop_local_file_in_receive receive` (82 passed). In normal use this branch is not reached: a pull request that changes `.blt/loop.json` is refused before it by the contract check (`files outside the issue file and its document tree`, `tests/cli.rs` `o_pr_local`, which still passes under the mutant). So the branch is a guard only.
  2. Mutant `M-D1b` (drop `path == b".blt/loop.json" ||` at line 810) survived the same tests. With the mutant, a staged (`A `) `.blt/loop.json` in main goes to `check_staged_issue` and `receive` stops with `main has changes that are not committed.`. No test stages the file; this needs a person to `git add` a file that this repository ignores.
- Reproduce: In a copy of the worktree in a temporary directory, apply each mutant and run `cargo test --locked -q --test cli -- loop_local_file_in_receive receive`; exit 0 both times.
- Expected: A test with a staged `.blt/loop.json` in main where `receive` goes on. The overlap branch can stay a guard without a test.

## Verified claims

- README gates in `/config/workspace/Billet-b283`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (14, 0, 118, 1018 passed + 1 ignored, 23, 0, 0).
- `grep -rn "supervisor.projects" . --exclude-dir=.blt --exclude-dir=target --exclude-dir=tmp --exclude-dir=.git` in the worktree: only `./packaging/notes/v1.5.5.md:14`.
- `git diff main -- src/ | grep -E '^\+.*(//|/\*)'`: no lines.
- Previous decision, item by item:
  - D1: read `src/loop/receive/preflight.rs:760-765, 810`; `loop_local_file_in_receive` (`tests/cli.rs:79891`) has no `info/exclude` (grep count 0) and passes. The other `git status` calls in `receive` (`src/loop/receive/audit.rs:1595, 1849`) run in worktrees, not in main, so they do not see the file. The commit in `src/loop/receive/candidate.rs:1095` uses `--only -- ISSUE_PATH` in a worktree, so no command puts the file in a commit (point 9). Done; untested branches in `lead-1`.
  - D2: read `global_missing_skips` (`src/loop/config.rs:808-824`) and the `missing` closure in `check_supervisor` (local branch skips when local `profiles` is not an object). Test `loop_local_file_malformed_global_keeps_local_clean` covers the four global cases and the local `profiles: []` case. Mutant `M-D2` killed. Done.
  - D3: read `RoleSources`, `role_item` (agent source from the named entry, not the profile), `agent_problems_refusal`, `resolve_role_options` (drops sources of replaced roles), and the `files == None` path in `running_run` (`src/loop/cruise.rs:1517-1532`, uses the saved default file, not a deleted `.blt/loop.json`). Test `loop_local_file_agent_problem_names_defining_file`. Mutant `M-D3` killed. Done.
  - D4: read `run_defaults` (`default_file` with fallback to `file` for old runs), `attempt` (saves `default_file`, `default_sources`, `default_profile_local`), `Classified::Add` and `Classified::Change` (`file` and `profile_local` updated; `# choice profile` when `profile_local` differs). Test `loop_local_file_cruise_file_and_choice_across_changes`. Mutants `M-D4a`, `M-D4b`, `M-D4c` killed. Done.
  - D5: read `loop_local_file_profiles_defaults_agents_and_roles` cases named in the handoff (`c_shared`, `c_role_local`, `c_no_local`, `c_def_global_local_present`, `c_bad_global`, `o_only_local`, `o_no_local`, `o_def_global_local_present`, `o_bad_global`, no-mixing and global-independence parts); all pass. Done.
  - D6: `loop/roles/navigator.md:197` has `` `.blt/loop.json` ``; `tests/loop_prompts.rs` 23 passed. Done.
  - D7: `src/loop/receive/audit.rs` no longer reads the loop file again; `audit_profile` takes the `LoopFiles` checked in `src/loop/receive.rs:472`; `read_json_loop_file`, `format_invalid_files` and `invalid_settings_tail` are shared. Done.
- Navigator note points: (1) a running cruise after the local file is made, changed or deleted: covered by D3 and D4 tests above; (2) `receive` and `BLT_DIR`: `receive` reads `self.main/.blt/loop.json` and strips `BLT_DIR`, as before B283 (gate round 01, confirmed by reading `src/loop/receive.rs:472`); (3) a bad global file with a good local one: `loop_local_file_malformed_global_keeps_local_clean`, `c_bad_global`, `o_bad_global`; (4) size: not judged again; the navigator asked for small code in round 02 and the shared helpers of D7 are in place.
- Point 10 text: `loop/README.md` has the search order once; `loop/roles/config.md:12-17, 162-163` says what the local file is and asks in which file a new profile goes; `loop/roles/navigator.md:196-197` has the one sentence. Basic English: yes.
- Mutants (later round; points with new tests and high cost), in a copy in `/tmp/tmp.Z0C1q37C1P/b283-mut`, run with `cargo test --locked -q --test cli -- loop_local_file` (D1 also `receive`):
  - `M-D1` overlap check off: survived (`lead-1`).
  - `M-D1b` staged skip off: survived (`lead-1`).
  - `M-D2` non-object `supervisor` in the global file not skipped: killed.
  - `M-D3` named agent takes the profile's file: killed.
  - `M-D4a` `# choice profile` ignores `profile_local` on add: killed.
  - `M-D4b` `Change` does not update `file`: killed.
  - `M-D4c` saved `default_file` always the global file: killed.
  - D5, D6, D7: no mutant (tests only, text, and refactor with no new behavior).

## Not verified

- Native Windows run (Linux only; confirm with `cargo test --locked` on Windows CI).
