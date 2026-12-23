# Audit: B283, round 01 (gate)

## Verdict

changes needed

## Code state

Code in `/config/workspace/Billet-b283` matches the handoff fingerprint (`HEAD b4d86d1011f7689dbaffbcf329808337028356e6 diff 64722f7fe525 untracked e69de29bb2d1`).

## Findings

### gate-1 (P1) `blt-loop receive` refuses a checkout with a local `.blt/loop.json` not ignored by Git

- Kind: normal use
- Where: `src/loop/receive/preflight.rs:741-784`, `tests/cli.rs:79725`
- Problem: Point 9 says Billet sets no Git rule for `.blt/loop.json`: no command adds it to a commit or to a `.gitignore`. Point 4 and `Done when` require `receive` to work with `.blt/loop.json`. In `check_main_changes_with`, `git status --porcelain=v1 -z --untracked-files=all` filters out only `.blt/.number-hold` and requires every other untracked or changed path in `self.main` to be a nested checkout root or an issue/document path (`path_issue_key`). `.blt/loop.json` has no issue key, so `receive` stops in preflight with `blt-loop: main has changes that are not committed.` before reading `.blt/loop.json`. `tests/cli.rs:79725` hid this by writing `/.blt/loop.json` to `.git/info/exclude`.
- Reproduce: In a repository initialized with `blt init --no-hooks` (committed on `main`, with `origin` set and no `/.blt/loop.json` in `.gitignore` or `.git/info/exclude`), write a valid `.blt/loop.json` and run `CLAUDECODE=1 blt-loop receive 8 --audit-only`. It exits 2 at `Step 1/2: prepare` with `blt-loop: main has changes that are not committed.`.
- Expected: `blt-loop receive` allows a local `.blt/loop.json` in `self.main` without `.gitignore` or `.git/info/exclude` whenever `.blt/loop.json` has no Git conflict and does not overlap `all_paths`. `loop_local_file_in_receive` passes without editing `.git/info/exclude`.

### gate-2 (P2) Malformed structure in the person's file falsely marks a valid `.blt/loop.json` as not valid

- Kind: forced failure
- Where: `src/loop/config.rs:548-563`, `src/loop/config.rs:831-839`
- Problem: Case group: missing-name checks on `.blt/loop.json` when `profiles` or `agents` is not a JSON object.
  1. `read_loop_files` sets `skip_missing = global.present && global.raw.is_none()`. When the person's file is valid JSON (`global.raw.is_some()`) but its top-level value (`[]`), `supervisor` (`{"supervisor": []}`), `supervisor.profiles` (`"profiles": []`), or `supervisor.agents` (`"agents": []`) is not a JSON object, `skip_missing` is `false`. A valid `.blt/loop.json` that names a profile or agent from the person's file then gets missing-profile or missing-agent errors, and the refusal blames both files instead of only the person's file (point 7).
  2. In `check_supervisor` (`src/loop/config.rs:556`), when `local` is `true` and local `supervisor.profiles` is not a JSON object, `missing` still adds `supervisor.default: no profile named ...`, unlike the global branch.
- Reproduce: Write `{"supervisor": {"default": "g", "profiles": []}}` (or `[]`, or `{"supervisor": []}`) to `~/.config/blt/loop.json` and `{"supervisor": {"default": "g"}}` to `.blt/loop.json`, then run `CLAUDECODE=1 blt-loop work B1`. It exits 2 with `blt-loop: the loop files .blt/loop.json and .../loop.json are not valid:` and lists `.blt/loop.json: - supervisor.default: no profile named "g"`.
- Expected: Cross-file profile checks on `.blt/loop.json` skip missing global profiles when the person's file exists and has no valid `supervisor.profiles` object; cross-file agent checks skip missing global agents when the person's file exists and has no valid `supervisor.agents` object; and `supervisor.default` does not check profile names against a local `supervisor.profiles` that is not a JSON object. Only the broken file is named.

### gate-3 (P2) Missing-agent CLI/skill refusals name the wrong loop file or a deleted `.blt/loop.json`

- Kind: normal use
- Where: `src/loop/session.rs:715`, `src/loop/session.rs:728-735`, `src/loop/cruise.rs:1658-1675`, `src/loop/cruise.rs:1793-1804`
- Problem: Case group: `agent_problems` refusal file path across `work`, `session one`, and `navigate cruise`.
  1. When a profile in the person's file uses a named agent overridden in `.blt/loop.json` (or `--role ROLE=LOCAL_AGENT`) whose CLI or skill is missing, `is_local` is `false`, so the refusal names the person's file instead of `.blt/loop.json`.
  2. When a profile in `.blt/loop.json` uses a named agent from the person's file (or `--role ROLE=GLOBAL_AGENT`) whose CLI or skill is missing, `is_local` is `true`, so the refusal names `.blt/loop.json` instead of the person's file.
  3. In a running `navigate cruise` run, if an issue had `profile_local=1` and `.blt/loop.json` was later deleted, `blt-loop navigate cruise ID --role dev=BAD_GLOBAL_AGENT` refuses with `the loop file .blt/loop.json is not valid:` naming a file that does not exist, for an agent from the person's file. Adding an issue without `--profile` when an agent in the saved default table is missing names `defaults.file_text` (the first issue's `--profile` file) instead of the default profile's file.
- Reproduce: Put a valid profile `g` using `"shared"` (`claude`, installed) in `~/.config/blt/loop.json` and `{"supervisor":{"agents":{"shared":{"agent":"pi","model":"mp","effort":"low"}}}}` (`pi` not on `PATH`) in `.blt/loop.json`, then run `CLAUDECODE=1 blt-loop work B1`. It prints `blt-loop: the loop file <global> is not valid: - agent pi is not on PATH`. Or start `navigate cruise B1` with a local profile, delete `.blt/loop.json`, and run `CLAUDECODE=1 blt-loop navigate cruise B1 --role dev=badg` (`badg` using `pi` in the person's file); it prints `blt-loop: the loop file .blt/loop.json is not valid: - agent pi is not on PATH`.
- Expected: `agent_problems` refusals name the file that defines the failing agent entry (or both files when failing agents come from both), never an untouched valid file or a deleted `.blt/loop.json` (point 7).

### gate-4 (P2) Running `navigate cruise` saves the wrong `file` path and drops `# choice profile` across local/global profile changes

- Kind: normal use
- Where: `src/loop/cruise.rs:1519-1521`, `src/loop/cruise.rs:1634-1636`, `src/loop/cruise.rs:1685-1689`, `src/loop/cruise.rs:1733-1737`, `src/loop/cruise.rs:1808-1823`, `src/loop/cruise.rs:2349-2386`
- Problem: Case group: saved `file` setting and `# choice profile` marker when adding or changing issues in a running `navigate cruise` run.
  1. `Classified::Change` (`cruise ID --profile NAME`) updates `profile` and `profile_local` in `settings` but does not update `file`, leaving the previous profile's file path in the issue's saved `roles` file.
  2. `attempt` saves `file` from `roles.file` (the first issue's `--profile`) and saves no `default_file`. When a later `cruise ID` without `--profile` adds an issue (`Classified::Add`), it pairs the saved default profile (`default_profile`, `default_profile_local`) with `defaults.file_text` from the first issue's `--profile`.
  3. `Classified::Add` and `Classified::Change` skip `choice.profile` (`# choice profile NAME`, shown as `; profile NAME` in `Issues:`) whenever `defaults.profile == name`, without checking `defaults.profile_local == is_local`. If `.blt/loop.json` is created or deleted during a run so `--profile same` comes from the other file than the run's saved default `same`, the issue runs the new `same` profile while `Issues:` shows it without `; profile same`.
- Reproduce: Start `CLAUDECODE=1 BLT_LOOP_WAIT=1 blt-loop navigate cruise B1 --parallel 3` with global default `same` (`claude`) and no `.blt/loop.json`. Create `.blt/loop.json` with `same` and `local_p` (`codex`). Run `blt-loop navigate cruise B1 --profile local_p` and `blt-loop navigate cruise B2 --profile same`. `B1`'s `roles` file still has `file=<global loop.json>`, and `Issues:` shows `B2  stop: preparation` without `; profile same` even though `B2` uses `codex`. Also start `navigate cruise B4 --profile g2 --parallel 2` when local default is `local_p`, then run `navigate cruise B5`; `B5`'s `roles` file has `profile=local_p`, `profile_local=1`, `file=<global loop.json>`.
- Expected: Changing an issue's `--profile` in cruise updates `file` to the new profile's file; adding an issue without `--profile` saves the default profile's file; and `--profile NAME` records `# choice profile NAME` whenever `!defaults.has_default || defaults.profile != name || defaults.profile_local != is_local`.

### gate-5 (P2) Missing required `Done when` tests and surviving mutants for points 3 and 5

- Kind: normal use
- Where: `tests/cli.rs:79221-79716`, `src/loop/config.rs:2396-2450`
- Problem: Case group: missing required tests for `Done when`, point 3, and point 5.
  1. `Done when` requires tests for `work`, `cruise`, `session one`, and `receive`. In `tests/cli.rs`:
     - `navigate cruise` lacks tests for: a local agent replacing a same-named global agent, `--role` over a local profile, a default only in the person's file, no local file, and a problem in the person's file.
     - `session one` lacks tests for: a default only local, a default only in the person's file, no local file, and a problem in the person's file.
     - No command tests a present `.blt/loop.json` without `supervisor.default` falling back to `supervisor.default` in the person's file.
  2. Mutant `M3b` (copying missing optional fields from a global profile or agent into a same-named local entry, breaking point 3: "nothing is mixed inside a profile or an agent") survived `cargo test --locked --bin blt-loop` and `cargo test --locked --test cli loop_local_file`, because neither global `same` nor global `shared` in the tests sets an optional field (`gate`, `rounds`, `parallel`, `sessions`, or `peak_hours`) omitted by the local entry.
  3. Mutant `M5` (validating the person's loop file with `.blt/loop.json` as fallback, breaking point 5: "in itself the person's file must be valid without the local file") survived the same tests, because no test puts a reference to a local-only profile or local-only agent in the person's file while `.blt/loop.json` defines it.
- Reproduce: Read `tests/cli.rs:79298-79716`, and run `cargo test --locked --bin blt-loop` and `cargo test --locked --test cli loop_local_file` in a temporary copy with mutants `M3b` and `M5` applied to `src/loop/config.rs`; all tests pass.
- Expected: Tests cover every `Done when` case across `work`, `cruise`, `session one`, and `receive`, kill `M3b` (global optional fields on `same` and `shared` do not leak into local `same` and `shared`), and kill `M5` (a person's file naming a local-only profile or agent is refused even when `.blt/loop.json` exists).

### gate-6 (P3) `.blt/loop.json` lacks backticks in `loop/roles/navigator.md`

- Kind: normal use
- Where: `loop/roles/navigator.md:197`
- Problem: Every other path, key, and option in `loop/roles/navigator.md` uses backticks, while line 197 writes `project's .blt/loop.json` without backticks.
- Reproduce: Read `loop/roles/navigator.md:193-198`.
- Expected: Write ``project's `.blt/loop.json` `` in `loop/roles/navigator.md` and update the navigator prompt snapshots.

### gate-7 (P3) `receive/audit.rs` duplicates invalid-file check without problem lines, and `config.rs` duplicates loop-file reading and invalid-file rendering

- Kind: normal use
- Where: `src/loop/receive/audit.rs:476-501`, `src/loop/receive.rs:472`, `src/loop/config.rs:754-829`, `src/loop/config.rs:1975-2068`
- Problem: In `src/loop/receive/audit.rs:476-501`, `audit_profile` re-reads `read_loop_files` and builds `the loop file ... is not valid:` by hand without printing any problem lines, whereas `src/loop/receive.rs:472` already validated the files with `problems_refusal`. In `src/loop/config.rs`, `read_loop_file` and `read_local_loop_file` (lines 754-829) duplicate the file-reading and JSON-stream boilerplate, and `settings_block` (lines 1975-2004 and 2049-2068) duplicates the invalid-file rendering block twice.
- Reproduce: Read `src/loop/receive/audit.rs:474-502` and `src/loop/config.rs:754-829, 1975-2068`.
- Expected: Reuse the validated `LoopFiles` (or `problems_refusal` with problem lines) in `receive`, share one JSON loop-file reader between `read_loop_file` and `read_local_loop_file`, and share one invalid-file tail in `settings_block`.

## Verified claims

- README gates: ran `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked -- --quiet`, and `cargo +1.89 test --locked -- --quiet` in `/config/workspace/Billet-b283`; all exited 0 (`14` lib tests, `118` `blt_loop` unit tests, `1015` `cli` tests, `23` `loop_prompts` tests).
- No code comments: `git -C /config/workspace/Billet-b283 diff $(git -C /config/workspace/Billet-b283 merge-base HEAD main) -- src/ | grep -E '^\+.*(//|/\*)'` found none.
- Handoff item 1 (remove `supervisor.projects`): read `src/loop/config.rs:495, 2383-2394` (`unknown_projects_key_is_refused`) and `tests/cli.rs:79667-79705`; ran `grep -rn "supervisor.projects" . --exclude-dir=.blt --exclude-dir=target --exclude-dir=tmp --exclude-dir=.git` (matched only `./packaging/notes/v1.5.5.md:14`) and `grep -rn "project entry" src/ loop/ tests/` (no matches).
- Handoff item 2 (local `.blt/loop.json` schema): read `src/loop/config.rs:617-632, 2396-2450` (`local_loop_file_accepts_only_supervisor_and_optional_keys`) and `src/loop/session.rs:1872` (`invoke` read only from `files.global`).
- Handoff items 3-8: read `src/loop/config.rs`, `src/loop/session.rs`, `src/loop/work.rs`, `src/loop/cruise.rs`, `src/loop/engine.rs`, `src/loop/receive.rs`, `src/loop/receive/audit.rs`, and assertions in `tests/cli.rs:79221-79898`; confirmed the claimed assertions pass, except for the gaps reported in `gate-1` through `gate-5`. Confirmed `receive` ignoring `BLT_DIR` matches pre-B283 behavior (`src/loop/receive/preflight.rs:164, 222` and `src/loop/receive/exec.rs:274` always use `self.main/.blt` as `receive`'s registry and strip `BLT_DIR`, so reading `self.main/.blt/loop.json` keeps `loop.json` next to `config.json`).
- Handoff item 9 (no Git rule in Billet, `blt check` clean, `/.blt/loop.json` in `.gitignore`): read `.gitignore:3`, `src/check.rs`, and `tests/cli.rs:79900-79924` (`loop_local_file_blt_check_and_git_rules`); `git -C /config/workspace/Billet-b283 check-ignore -v .blt/loop.json` printed `.gitignore:3:/.blt/loop.json`.
- Handoff item 10 (short docs in Basic English): read `loop/README.md:142-163, 869`, `loop/roles/config.md:12-18, 121-130, 169-170, 194`, `loop/roles/navigator.md:196-197`, and `tests/snapshots/loop/config/forms/expected.json`; confirmed Basic English and single-rule-with-links structure (`gate-6` notes the missing backticks in `navigator.md`).
- Round-01 probe categories:
  - files (missing, unreadable, not made by the tool, empty): checked by a probe (missing local/global/both, `chmod 000 .blt/loop.json`, hand-written UTF-8 BOM + CRLF `.blt/loop.json`, 0-byte empty local and global files, directory at `.blt/loop.json`, and malformed global JSON structures; found `gate-2`).
  - a tool or command failing in the middle of a change (all or nothing): checked by a probe (refused `work` and `navigate cruise` commands leave no `XDG_STATE_HOME/blt-loop` state files for failed starts and keep running cruise state intact).
  - parallel work (other loops, other issues changing main): checked by a probe (parallel `navigate cruise --parallel 3` with live `.blt/loop.json` creation/edit/deletion and `receive` with untracked `.blt/loop.json` in `main`; found `gate-1`, `gate-3`, and `gate-4`).
  - the repository (submodules, nested checkouts, renames, long histories): checked by a probe (nested Git checkout with its own `.blt/loop.json` and linked worktree with invalid `.blt/loop.json`; renames and long histories not used here, because `.blt/loop.json` lookup reads only the current registry directory without walking Git history).
  - the system (another OS, another git version, long paths, a file system that ignores letter case): checked by a probe (240+ character repository paths and `BLT_DIR` with relative and trailing-slash paths; Windows path normalization and case-insensitive `.blt` PR rejection verified in `src/loop/config.rs:181-196`, `src/loop/issue.rs:170-177`, and `src/loop/receive/contract.rs:229, 525`; Git version differences not used here, because reading `.blt/loop.json` adds no new Git call).
  - a run started again or stopped in the middle: checked by a probe (`work` attached after `.blt/loop.json` deletion keeps `Profile: ... (local)` from saved state, and `navigate cruise` stopped and restarted picks up current files).
- Mutants (run in an isolated copy of the repository in `tmp/`, deleted after verification):
  - Point 1 (`M1`, allow `"projects"` in `check_supervisor`): killed by `unknown_projects_key_is_refused` and `loop_local_file_profiles_defaults_agents_and_roles`.
  - Point 2 (`M2`, allow `"invoke"` in `local_loop_problems`): killed by `local_loop_file_accepts_only_supervisor_and_optional_keys` and `loop_local_file_profiles_defaults_agents_and_roles`.
  - Point 3 (`M3a`, swap local/global order in `merge_entries_with_source`): killed by `loop_local_file_profiles_defaults_agents_and_roles`; (`M3b`, copy missing optional fields from global entry into same-named local entry): survived (`gate-5`).
  - Point 4 (`M4`, drop fallback from local `default` object to global `default` when agent is absent): killed by `loop_local_file_profiles_defaults_agents_and_roles` and `loop_local_file_in_receive`.
  - Point 5 (`M5`, allow person's file to validate against local profiles/agents): survived (`gate-5`).
  - Point 6 (`M6`, ignore `blt_dir` in `local_loop_file_path`): killed by `loop_local_file_profiles_defaults_agents_and_roles`.
  - Point 7 (`M7`, report global file path when local file has problems): killed by `loop_local_file_profiles_defaults_agents_and_roles` and `loop_local_file_in_receive`.
  - Point 8 (`M8`, drop `(local)` in cruise header): killed by `loop_local_file_profiles_defaults_agents_and_roles`.
  - Point 9 (`M9`, report `.blt/loop.json` as unexpected in `blt check`): killed by `loop_local_file_blt_check_and_git_rules`.
  - Point 10 (documents) and `.gitignore` entry in Point 9: no mutant needed (documents and configuration).

## Not verified

- Native Windows run (audited on Linux; confirm by running `cargo test --locked` on Windows CI).
