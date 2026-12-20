# Audit: B234, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `9054cce897ac2da73af77b254276a730b2563ef5`,
diff `34b3a3609ef5`, untracked `e69de29bb2d1`. The audit did not change the
worktree. No other reports or contract notes were listed.

## Findings

### lead-1 (P1) A project cannot name an existing empty profile

- Kind: normal use
- Where: `src/loop/config.rs:494-509`
- Problem: An empty string is a valid name when `supervisor.profiles`
  has a profile under that key. The new check rejects it as not a text.
  A valid entry can make the shared loop file unusable for all projects.
- Reproduce: In a scratch project, define valid profiles named `one`
  and `""`. Set `supervisor.default` to `"one"` and
  `supervisor.projects.ROOT` to `""`. `blt-loop config --show` prints
  `supervisor.projects.ROOT: not a text`. Set `supervisor.default` to
  `""` and remove `projects`: the same profile gives `Problems: none`.
  `loop_cruise_empty_default_profile_name` also passes.
- Expected: A project can select any name that exists in `profiles`,
  including `""`. If `""` is not a profile, report it as a missing profile
  at the project path. Check selection in `receive` too: its empty-name
  check at `src/loop/receive/audit.rs:509-522` must not discard a selected
  project profile. Keep old behavior without `projects`.

### lead-2 (P2) A missing profile can lack the project path

- Kind: forced failure
- Where: `src/loop/config.rs:456,494-509`
- Problem: The check skips the project entry when `profiles` is absent
  or not an object. It reports the broken profile list, but not the
  `supervisor.projects.ROOT` path of the name that cannot be found.
- Reproduce: Set `supervisor.projects` to `{"ROOT":"missing"}` and
  `supervisor.default` to `"one"`. Run `blt-loop config --show` with
  `profiles` absent, then with `profiles: []`. The only supervisor
  problems are `supervisor: no "profiles" key` and
  `supervisor.profiles: not a JSON object`, in that order by case.
- Expected: In both cases also show the project path of the name that
  does not name a profile, as in point 5.

### lead-3 (P2) Tests miss the two profiles of a new cruise

- Kind: normal use
- Where: `tests/cli.rs:73185-73216`, `src/loop/cruise.rs:1514-1568`
- Problem: The project test passes `--profile` only after cruise has
  started. The older start test has no project entry. Neither test
  proves that a new cruise can use the explicit profile for its first
  issue and save the project profile for later issues.
- Reproduce: In a copy, first make the new cruise ignore `--profile`
  only when its project has an entry. In a separate copy of the code
  state, use the explicit profile's role table as the saved default
  table only in that case. Both
  `loop_supervisor_projects_applies_to_work_session_one_cruise_and_config`
  and `loop_cruise_added_profile_role_and_default_profile` pass with
  either change. On the real code a probe with different agents for
  the two profiles gets the right agent in each issue.
- Expected: A test starts cruise with a matching project entry and a
  different `--profile`, then adds an issue without the option. It
  checks the first issue's explicit profile, the header's project
  source and the later issue's project role table. Both mutants fail.

### lead-4 (P2) The new help text does not state command limits

- Kind: normal use
- Where: `loop/README.md:136-148`, `loop/roles/config.md:105-114`
- Problem: The new text lists all four commands next to the profile
  order without saying that only `work` and cruise take `--profile`.
  The README says a linked worktree gives the same result without
  saying that `receive` only runs in the main checkout. The receive
  section of the same README already says it must run there.
- Reproduce: With a valid project entry, pass `--profile one` to
  `blt-loop session one B1 dev` and `blt-loop receive 7 --audit-only`.
  Both print usage. In a linked worktree, `blt-loop receive 7
  --audit-only` says `receive runs in the main checkout, not in a
  linked worktree.` These checks run before any remote request.
- Expected: State which commands take `--profile` and that `receive`
  uses the project entry from the main checkout. Do not add options
  or change where `receive` can run for this issue.

## Verified claims

1. `src/loop/session.rs:185-220` uses the same root text as `navigator`
   in `src/loop/config.rs:1238-1252`. In scratch, exact keys work from
   the main checkout, a symlink and a linked worktree. A second
   project and a key with the wrong case do not match.
2. The new CLI tests check the project entry over the agent default,
   with a known and an unknown agent, plus the explicit override in
   `work` and when adding to cruise. A new-cruise probe checked the
   explicit first issue, the project header and the project role
   table for an issue added after the loop file changed. See `lead-3`
   for the test gap.
3. `choose_roles` and cruise's saved default use `default_in_supervisor`;
   `receive` calls it with `self.main`. The new CLI tests check `work`
   and cruise headers, the `session one` run table and the `receive`
   auditor calls, plus the fallback for a project without a match.
4. The CLI test checks the profile mark in `config --show`, including
   the case where the same profile is also the agent default, and the
   project source in both headers.
5. `supervisor_projects_checks_object_text_and_profile` and the CLI
   test check a wrong container, a non-text value and an unknown
   profile. The CLI test accepts an entry for a missing directory.
   See `lead-1` and `lead-2` for extra validation cases.
6. `loop/roles/config.md` tells the configurator to keep the key. The
   config role snapshot and `loop_prompts` pass. Both documents
   explain the new key. See `lead-4` for command limits.
7. The new CLI test checks the `config --show` marks and the `work`
   profile line without `projects`. The old prompt snapshot changes
   only for the new help text.

- Files: checked by a probe. A missing loop file and a directory at
  its path give the no-file output. An empty file, other non-JSON
  text and an unreadable file give file problems.
- Tool or command failure: checked by a probe. An invalid project
  entry refuses `work` without creating a run or changing existing
  runs. `loop_cruise_failed_profile_write_keeps_state` also passes.
- Parallel work: checked by a probe. Two projects started `work`
  with one loop file while one main branch took another commit; each
  used its own default.
- Repository: checked by a probe for a local submodule, a nested
  checkout, a linked worktree and a renamed checkout. A long history
  is not used here, because the lookup reads a root path, not history.
- System: checked by a probe for a long path, spaces and a wrong-case
  key on Linux with Git 2.43.0. The existing test with a path ending
  in a line break also passes. The Windows Clippy check passes.
- Restart and stop: checked by a probe. Attaching to `work` keeps the
  old profile; a fresh run picks the changed entry. The cruise probe
  started, added to and stopped the run. The existing interrupted
  `receive --audit-only` test passes and checks cleanup.
- Mutants: taking the first project entry, looking at the current
  directory, preferring the project over an explicit `work` choice,
  dropping the project root in `receive`, hiding the cruise source,
  dropping each of the three validation checks, and dropping the
  fallback without `projects` all fail tests. The two cruise mutants
  in `lead-3` survive. The shared function itself is checked by code
  reading and by the call path mutants. No mutant for the config role
  text or README: these are text checks.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked
  --all-targets -- -D warnings`, Windows target Clippy and `cargo test
  --locked --quiet` pass. Rust 1.89 gives the same results: 14, 79,
  877 and 23 pass; 1 CLI test is ignored. The package check passes
  with `--allow-dirty`; without it Cargo refuses the uncommitted
  handoff changes.

## Not verified

- Native Windows, a file system that ignores case and a second Git
  version were not tested. The Windows target was checked but not run.
