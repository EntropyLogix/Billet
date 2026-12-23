# Handoff: B283, round 01

## Summary

Removed `supervisor.projects` and added support for an optional project-local loop file (`.blt/loop.json`, or `loop.json` in `BLT_DIR`) holding only `supervisor` (`default`, `profiles`, `agents`, each optional). Profiles, named agents, and defaults now resolve from the local file first and then the person's loop file across `config`, `work`, `session one`, `navigate cruise`, and `receive`.

## Changes

- `src/loop/config.rs`:
  - Removed `"projects"` from allowed `supervisor` keys, removed `supervisor.projects` validation and `(default for this project, from project entry)` output, and renamed/replaced the unit test with `unknown_projects_key_is_refused`.
  - Added `local_loop_file_path`, `local_loop_problems`, `read_local_loop_file`, `read_loop_files`, and `LoopFiles` helpers (`find_profile`, `merged_agents`, `merged_profiles_with_source`, `resolve_default`, `problems_refusal`, `no_default_message`, `no_supervisor_for_profile`, `missing_profile_refusal`, `no_agents_message`).
  - Generalized `check_supervisor` so the person's file stays validated on its own (`default` and `profiles` required inside `supervisor`), while the local file allows only top-level `supervisor` with optional `default`, `profiles`, and `agents`, validated against combined profiles/agents when the person's file is readable.
  - Updated `settings_block`, `profile_rows`, `default_mark_for_profile`, `named_agents_block`, and `config::run` to display `Local loop file:` when present, mark local profiles, agents, and defaults with `(local)`, keep output unchanged when no local file exists, and pass `LOCAL_LOOP_FILE` into `loop/roles/config.md`.
- `src/loop/session.rs`:
  - Removed `project_profile` and `project entry` logic from `default_in_supervisor`.
  - Replaced `named_agents`/`profile_parts` with `profile_parts_in`, updated `resolve_role_options` to accept a `no_agents_message`, and updated `choose_roles`, `new_run`, and `session::one` to use `LoopFiles`, track `profile_local` on `Roles`/state, and keep `invoke` only in the person's file.
- `src/loop/engine.rs`: saved `profile_local=1` when `roles.profile_local` is true.
- `src/loop/work.rs`: loaded `LoopFiles` with `run.issue.blt_dir`, removed `empty_project_profile`, and printed `Profile: <name> (local) (<why>)` when `profile_local=1`.
- `src/loop/cruise.rs`: loaded `LoopFiles` with `blt_dir` in early validation, run start, and `running_run` (`Classified::Add` and `Classified::Change`); saved `default_profile_local` and `profile_local`; printed `(local)` on local default profiles in the cruise header; used `files.profile_file_path` for diagnostics.
- `src/loop/receive.rs`: validated both `self.main/.blt/loop.json` and the person's file via `read_loop_files(&self.main, None, "")` before reading `ci_wait_seconds` from the person's file.
- `src/loop/receive/audit.rs`: removed `empty_project_profile` and resolved the default audit profile and named agents through `read_loop_files(&self.main, None, "")`.
- `.gitignore`: added `/.blt/loop.json`.
- `loop/README.md`: replaced `supervisor.projects` documentation with the `.blt/loop.json` search order in one place and linked to it from the `navigate cruise` section.
- `loop/roles/config.md`: removed `supervisor.projects`, described `{{LOCAL_LOOP_FILE}}`, replaced the repeated rule with a reference to the search order, asked which file a new profile goes in, and added `{{LOCAL_LOOP_FILE}}` to `Limits`.
- `loop/roles/navigator.md`: added the required sentence to the `cruise` point.
- `tests/cli.rs`: replaced `supervisor.projects` tests (`loop_supervisor_projects_*`, `loop_receive_uses_project_entry_profile_and_default_for_other_project`) and `why=project entry` in `engine_state_write_race` with `loop_local_file_profiles_defaults_agents_and_roles`, `loop_local_file_in_receive`, and `loop_local_file_blt_check_and_git_rules`.
- `tests/loop_prompts/prompts.rs`, `tests/snapshots/loop/config/forms/expected.json`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`: added `LOCAL_LOOP_FILE` binding and updated snapshots for `config.md` and `navigator.md`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Remove `supervisor.projects` | `src/loop/config.rs:2383` (`unknown_projects_key_is_refused`), `tests/cli.rs:79221` (local and global `"projects"` rejected with `supervisor: unknown key "projects"`). `grep -rn "supervisor.projects" . --exclude-dir=.blt --exclude-dir=target --exclude-dir=tmp --exclude-dir=.git` matched only `./packaging/notes/v1.5.5.md:14`. |
| 2. Optional local `.blt/loop.json` schema (only `supervisor`, optional `default`/`profiles`/`agents`) | `src/loop/config.rs:2396` (`local_loop_file_accepts_only_supervisor_and_optional_keys`); `tests/cli.rs:79221` (rejects `invoke`, `supervisor.projects`, invalid JSON in `.blt/loop.json`). |
| 3. Search order (local first, full entry replacement) | `tests/cli.rs:79221` (`same` replaces whole profile; `shared` replaces whole named agent in local and global profiles) and `tests/cli.rs:79719` (`receive` uses local `same` and local `shared`). |
| 4. Profile selection (`--profile`, default fallback, `--role`) in `work`, cruise, `session one`, `receive` | `tests/cli.rs:79221` (`work`, `session one`, `navigate cruise`: local only, global only, same name, local default, global default, both, local default with no entry for `codex` falling back to global default, `--role` over local and global profiles) and `tests/cli.rs:79719` (`receive`: local only, global only, same name, local default, fallback for `codex`, local agent replacement). |
| 5. Cross-file refs, valid global alone, one file alone | `src/loop/config.rs:2396` (local default -> global profile, local profile -> global agent; `local_loop_file_accepts_only_supervisor_and_optional_keys`), `tests/cli.rs:79221` (local default naming `global_only`; local-only without global file for `config --show`, `work`, `cruise`), `tests/cli.rs:79719` (`receive` with only local file and with only global file). |
| 6. Read only from main checkout `.blt/` or `BLT_DIR`; never worktree or PR contribution | `tests/cli.rs:79221` (linked worktree with invalid `.blt/loop.json` ignored by `config --show`, `work`, `session one`, `cruise`; `BLT_DIR` pointing at `ext/.blt` reads `ext/.blt/loop.json`) and `tests/cli.rs:79719` (PR adding broken `.blt/loop.json` rejected by contract check without reading it as a loop file). |
| 7. Problem in either file refuses and names that file | `tests/cli.rs:79221` (bad local in `config --show`, `work`, `cruise`, `session one`; bad global in `work`; both bad in `work`) and `tests/cli.rs:79719` (bad local and bad global in `receive`). |
| 8. `(local)` markers in `config --show`, `work`, cruise; unchanged with no local file | `tests/cli.rs:79221` (checks `no_local` has no `Local loop file:` or `(local)`; checks `Local loop file: .blt/loop.json`, `Profile local_only (local) (default (local) for claude)`, `Profile same (local)`, `shared ... (local)`, `work` and `cruise` headers, and attached `work` output). |
| 9. No Git rule in Billet, `blt check` clean, `/.blt/loop.json` in repo `.gitignore` | `tests/cli.rs:79900` (`loop_local_file_blt_check_and_git_rules`: `.blt/.gitignore` lacks `loop.json`, `blt check` passes cleanly with `.blt/loop.json`, `git ls-files .blt/loop.json` empty, root `.gitignore` has `/.blt/loop.json`); `git check-ignore -v .blt/loop.json` returned `.gitignore:3:/.blt/loop.json`. |
| 10. Short docs in `loop/README.md`, `loop/roles/config.md`, `loop/roles/navigator.md` | Updated all three files in Basic English; `tests/loop_prompts.rs` (`23 passed`) verified `config/forms`, `navigate/start`, `navigate/place`, and `prompts::all_prompt_sources_have_snapshot_output`. |
| No comments added in `src/loop/` | `git diff src/loop/ \| grep -E '^\+.*(//\|/\*)'` returned no matches. |

## Contract notes

Not in header.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked -- --quiet`: exit 0 (`src/lib.rs`: 14 passed; `src/loop/main.rs`: 118 passed; `tests/cli.rs`: 1015 passed, 1 ignored; `tests/loop_prompts.rs`: 23 passed; `tests/test_paths.rs`: 0 tests; doc-tests: 0 tests).
- `grep -rn "supervisor.projects" . --exclude-dir=.blt --exclude-dir=target --exclude-dir=tmp --exclude-dir=.git`: only `./packaging/notes/v1.5.5.md:14`.
- `git check-ignore -v .blt/loop.json`: `.gitignore:3:/.blt/loop.json`.

Note: `receive` itself reads `self.main/.blt` directly and does not call `issue::locate`, so `BLT_DIR` was verified for `config --show` (via `issue::locate`), not for `receive`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b283
Branch: b283-read-profiles-and-agents-first-from-a-local-loop-file-of-the-project
Fingerprint: HEAD b4d86d1011f7689dbaffbcf329808337028356e6 diff 64722f7fe525 untracked e69de29bb2d1
