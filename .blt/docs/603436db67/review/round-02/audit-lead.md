# Audit: B234, round 02 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `9054cce897ac2da73af77b254276a730b2563ef5`,
diff `b220d9b29012`, untracked `e69de29bb2d1`. The audit did not change the
worktree.

## Reports used

Only the round 01 lead report was available. No other auditor report was
finished or listed for this round.

## Findings

None. The four round 01 findings are fixed and the contract has no open
finding.

## Previous findings

- `lead-1`: fixed. Empty profile names are accepted when the project entry
  names a profile, including in `receive`. The old refusal remains when the
  loop file has no `projects` entry.
- `lead-2`: fixed. Missing and non-object profile lists still report the
  project path for an unknown project profile.
- `lead-3`: fixed. The cruise test covers an explicit profile for the first
  issue and the project profile for a later issue.
- `lead-4`: fixed. README and configurator text state command limits and the
  main-checkout rule for `receive`.

## Verified claims

1. The shared resolver in `src/loop/session.rs:185-220` converts the root
   with `path_bytes`, checks the project entry first, then uses the existing
   default selection. `work` and `session one` pass the issue root. Cruise
   passes the project root. `receive` passes its main checkout root. The
   linked-worktree and other-project cases pass in
   `loop_supervisor_projects_applies_to_work_session_one_cruise_and_config`
   and `loop_receive_uses_project_entry_profile_and_default_for_other_project`.
2. `src/loop/config.rs:496-514` accepts text names, including `""` when that
   profile exists, and reports unknown names at
   `supervisor.projects.ROOT` even when `profiles` is missing or not an
   object. The CLI tests cover non-text values, unknown names, both broken
   profile-list shapes, and a missing project directory.
3. `src/loop/receive/audit.rs:509-528` keeps a selected empty project name
   and still refuses an empty default without a project entry. The receive
   test covers a known project, an unknown agent, another project, no
   `projects`, and the old empty-default refusal.
4. `src/loop/config.rs:1158-1199` marks the project profile in `config
   --show`, including when it is also an agent default. `src/loop/work.rs:411-426`
   prints the project source for an empty or non-empty name. Cruise prints the
   project source through the stored role state. The CLI tests cover these
   headers and the linked worktree.
5. Cruise resolves the saved later-issue default with the project root in
   `src/loop/cruise.rs:1551-1560`. The explicit first issue and the later
   issue without `--profile` use different profiles as required. The test
   fails when the project lookup is removed, as shown by an isolated mutant
   of `default_in_supervisor`.
6. `loop/README.md` and `loop/roles/config.md` describe the key, precedence,
   command limits, linked worktree behavior, and the main-checkout rule for
   `receive`. The prompt snapshot and `loop_prompts` pass.
7. Files without `projects` retain the old default and output. The CLI tests
   cover `config --show`, `work`, and `receive` without the key.

The changed behavior has no contract notes. No contract point needs a new
decision.

## Mutants

- Removing the project branch from `default_in_supervisor` made both project
  CLI tests fail with the agent default instead of the project profile.
- No mutant was needed for text-only documentation points. The existing
  prompt snapshot checks those points.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `git diff --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- The three B234 CLI tests: exit 0
- `cargo test --locked --quiet`: exit 0, 14 library, 79 loop, 878 CLI
  passed, 1 CLI ignored, and 23 prompt tests passed.

## Not verified

Native Windows execution and a case-insensitive file system were not run.
The Windows-target Clippy gate is recorded in the handoff and was not needed
to decide this later-round audit.
