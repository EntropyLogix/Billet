# Handoff: B283, round 02

## Summary

Fixed round-01 decision items D1 through D7 in `/config/workspace/Billet-b283`: deduplicated loop-file reading, invalid-file rendering, and `receive` audit profile checks; allowed unconflicting local `.blt/loop.json` in `receive` preflight; skipped cross-file missing checks for malformed global structures and non-object local `supervisor.profiles`; tracked per-role source files once via `RoleSources` for `agent_problems_refusal` and cruise `default_file`/`default_sources`/`file`/`# choice profile`; wrapped `.blt/loop.json` in backticks in `loop/roles/navigator.md` and its snapshots; and completed the `Done when`, no-mixing, and global-independence tests.

## Changes

- **D7 (deduplication, done first)**:
  - `src/loop/receive.rs` and `src/loop/receive/audit.rs`: passed the validated `LoopFiles` from `execute` into `run_audits(&files)` and `audit_profile(files)`, removed the duplicate `read_loop_files` and header-only invalid check in `audit_profile`, and removed unused `use crate::config;` and `LoopFiles::has_problems`.
  - `src/loop/config.rs`: added shared `read_json_loop_file` (line 770) for `read_loop_file` and `read_local_loop_file`, shared `format_invalid_files` (line 1327) for `problems_refusal` and `agent_problems_refusal`, and shared `invalid_settings_tail` (line 2167) for both invalid-file branches in `settings_block`.
- **D1 (`receive` preflight)**:
  - `src/loop/receive/preflight.rs`: in `check_main_changes_with`, allowed `.blt/loop.json` after the conflict check when it does not overlap `all_paths`, and skipped `.blt/loop.json` in the staged/untracked issue check loop.
  - `tests/cli.rs`: removed the `.git/info/exclude` workaround from `loop_local_file_in_receive` (line 79891).
- **D2 (malformed JSON structures)**:
  - `src/loop/config.rs`: added `global_missing_skips` (line 808) returning separate `(skip_missing_profiles, skip_missing_agents)` flags when the global file exists and has invalid JSON, a non-object root, a non-object `supervisor`, or a non-object `supervisor.profiles` / `supervisor.agents`. Updated `local_loop_problems` and `check_supervisor` to use both flags and to skip `supervisor.default` missing checks when local `supervisor.profiles` is not a JSON object.
- **D3 & D4 (source tracking and cruise profile state)**:
  - `src/loop/config.rs`: added `RoleSources` (line 1235) storing `(role, agent, is_local)` entries with compact `encode(default_local)` (omitted when all rows match `default_local`, so global-only output stays unchanged) and `decode`. Updated `role_row`, `role_item`, `role_entries`, `entry_rows`, and `profile_table_with` to carry `is_local` from `merged_agents_with_source` and `find_profile`. Added `agent_problems_refusal` (line 1740) to name the file(s) defining failing agents.
  - `src/loop/session.rs`: added `sources` to `Roles` and `ProfileParts`, removed `loop_file_refusal_path`, updated `named_entry` and `resolve_role_options` to maintain `RoleSources`, used `agent_problems_refusal` in `choose_roles`, checked `(name, is_local)` for `# choice profile`, and wrote `sources` in `new_run` only when needed.
  - `src/loop/engine.rs`: wrote `sources` in `issue_state_bytes` only when needed (line 2124).
  - `src/loop/cruise.rs`: removed `agent_denial`, saved `default_file` and `default_sources` in run settings, read them in `run_defaults` (falling back to `file` for old runs), updated `file` and `sources` on `Classified::Change`, updated `sources` on `Classified::Add`, used `agent_problems_refusal` across add/change (resolving local and global paths even when `.blt/loop.json` was deleted), and checked `defaults.profile_local != is_local` for `# choice profile NAME` in both `Classified::Add` and `Classified::Change`.
- **D5 (tests)**:
  - `src/loop/config.rs`: updated `local_loop_file_accepts_only_supervisor_and_optional_keys` (line 2599) to test separate profile/agent skip flags and non-object local `supervisor.profiles`.
  - `tests/cli.rs`: expanded `loop_local_file_profiles_defaults_agents_and_roles` (line 79221) with: `navigate cruise` local agent replacing global (`c_shared`), `--role` over local (`c_role_local`), default only global with no local file (`c_no_local`) and with local file omitting `default` (`c_def_global_local_present`), and bad global file (`c_bad_global`); `session one` default only local (`o_only_local`, with global `invoke: here` and global `default` only for `codex`), default only global with no local file (`o_no_local`) and with local file omitting `default` (`o_def_global_local_present`), and bad global file (`o_bad_global`); no mixing (global `same` with `gate` and `rounds: 7`, global `shared` with `peak_hours`, replaced by local entries without those keys); and global independence (global referencing local-only `only_l` and `la_only` refused on the global file).
- **D6 (docs and snapshots)**:
  - `loop/roles/navigator.md` (line 197): changed `.blt/loop.json` to `` `.blt/loop.json` ``.
  - `tests/snapshots/loop/navigate/place/expected.json` and `tests/snapshots/loop/navigate/start/expected.json`: updated to match.

## Evidence

Pre-fix failure proof for fault fixes D1–D4 (run before production edits):

Command: `cargo test --locked --test cli -- loop_local_file_in_receive loop_local_file_malformed_global_keeps_local_clean loop_local_file_agent_problem_names_defining_file loop_local_file_cruise_file_and_choice_across_changes --test-threads=1`

Result: exit 101, 0 passed, 4 failed:
- `loop_local_file_in_receive` (D1): `blt-loop: main has changes that are not committed.`
- `loop_local_file_malformed_global_keeps_local_clean` (D2): `global=[]` printed `.blt/loop.json:\n    - supervisor.default: no profile named "g"`
- `loop_local_file_agent_problem_names_defining_file` (D3): `blt-loop: the loop file .../config/blt/loop.json is not valid:\n- agent pi is not on PATH` for a global profile using a local `shared` override
- `loop_local_file_cruise_file_and_choice_across_changes` (D4): `B1`'s `roles` file still had `file=.../config/blt/loop.json` alongside `profile=local_p` and `profile_local=1`

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (`.blt/loop.json` in `receive` without `.gitignore`/exclude) | Case group: unconflicting `.blt/loop.json` not overlapping `all_paths` in `check_main_changes_with`. Test: `tests/cli.rs:79891` (`loop_local_file_in_receive`, no `.git/info/exclude`). Passed in `cargo test --locked -- --quiet`. |
| D2 (malformed global / non-object local `profiles`) | Case group: missing-profile and missing-agent checks across malformed JSON structures. Tests: `src/loop/config.rs:2599` (`local_loop_file_accepts_only_supervisor_and_optional_keys`) and `tests/cli.rs:80100` (`loop_local_file_malformed_global_keeps_local_clean`, covers `[]`, `{"supervisor": []}`, `{"supervisor": {"default": "g", "profiles": []}}`, `{"supervisor": {"default": "g", "agents": [], "profiles": {"g": ...}}}`, and local `{"supervisor": {"default": "missing", "profiles": []}}`). Passed. |
| D3 (`agent_problems` refusal names defining file) | Case group: missing-CLI/skill refusals across `work`, `session one`, `navigate cruise` (profile entries, local overrides, `--role`, deleted `.blt/loop.json`, saved cruise default). Test: `tests/cli.rs:80178` (`loop_local_file_agent_problem_names_defining_file`). Covers global profile with local override, global profile with `--role` local agent, local profile with bad global agent, both files failing, deleted `.blt/loop.json` with `--role` bad global agent, and cruise live add without `--profile` whose local default uses a bad global agent. Passed. |
| D4 (cruise `file=` and `# choice profile`) | Case group: saved `default_file`, `file=` update on `Classified::Change`, and `profile_local` comparison for `# choice profile`. Test: `tests/cli.rs:80387` (`loop_local_file_cruise_file_and_choice_across_changes`). Covers global-to-local and local-to-global `file=` updates, cruise start with `--profile g2` then add without `--profile` saving `file=.blt/loop.json`, and creating/deleting `.blt/loop.json` then adding `--profile same` recording `# choice profile same` and `; profile same`. Passed. |
| D5 (`Done when` matrix, no mixing, global independence) | Tests: `tests/cli.rs:79221` (`loop_local_file_profiles_defaults_agents_and_roles`) and `src/loop/config.rs:2599`. Covers missing `cruise` and `session one` cases, no mixing of `gate`/`rounds`/`peak_hours` from global `same`/`shared`, and refusal of global file referencing local-only `only_l` and `la_only` while `.blt/loop.json` defines them. Passed. |
| D6 (backticks in `navigator.md`) | `loop/roles/navigator.md:197`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`. `cargo test --locked -- --quiet` ran `tests/loop_prompts.rs`: 23 passed, 0 failed. |
| D7 (deduplication) | `src/loop/receive.rs:560`, `src/loop/receive/audit.rs:473,986`, `src/loop/config.rs:770,1327,2167`. `cargo clippy --locked --all-targets -- -D warnings` and full test suite passed. |
| No `supervisor.projects` outside `packaging/notes` and `.blt/` | `grep -rn "supervisor.projects" . --exclude-dir=.blt --exclude-dir=target --exclude-dir=tmp --exclude-dir=.git` matched only `./packaging/notes/v1.5.5.md:14`. |
| No code comments added | `git diff main -- src/ \| grep -E '^\+.*(//\|/\*)'` returned no matches. |
| Not verified | Native Windows run (worked and tested on Linux only). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked -- --quiet`: exit 0 (`src/lib.rs`: 14 passed; `src/main.rs`: 0; `src/loop/main.rs`: 118 passed; `tests/cli.rs`: 1018 passed, 1 ignored; `tests/loop_prompts.rs`: 23 passed; `tests/test_paths.rs`: 0; doc-tests: 0)
- `grep -rn "supervisor.projects" . --exclude-dir=.blt --exclude-dir=target --exclude-dir=tmp --exclude-dir=.git`: only `./packaging/notes/v1.5.5.md:14`
- `git diff main -- src/ | grep -E '^\+.*(//|/\*)'`: no matches

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b283
Branch: b283-read-profiles-and-agents-first-from-a-local-loop-file-of-the-project
Fingerprint: HEAD b4d86d1011f7689dbaffbcf329808337028356e6 diff a362e87ebd83 untracked e69de29bb2d1
Change: 774dc6e537e6beabbb7985ce26bc00e7541270d6
Change base: b4d86d1011f7689dbaffbcf329808337028356e6
Change tree: 29f703a5e59e6e70b31df5a9c501e7ceaccd2f28
