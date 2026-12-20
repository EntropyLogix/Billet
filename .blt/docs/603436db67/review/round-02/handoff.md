# Handoff: B234, round 02

## Summary

Fixed the four round 01 findings. A project entry can now name an existing empty profile (`""`) and that profile is used in `work`, `session one` and `receive`; an absent empty profile is reported at `supervisor.projects.ROOT`. A missing or broken profile list does not hide the project path of an unknown project profile. The cruise test now starts with an explicit profile and checks both the explicit first issue and the saved project default. The README and the configurator text now say which commands take `--profile`, which use the default lookup, and that `receive` runs only in the main checkout and uses the entry of that checkout.

## Changes

- `src/loop/config.rs`: a project value is wrong only when it is not a text or when its text does not name a profile; `""` is a valid text. The project lookup check is separate from the check of the profile list shape, so a missing or non-object `profiles` list still gives `supervisor.projects.ROOT`. Extended `supervisor_projects_checks_object_text_and_profile`.
- `src/loop/receive/audit.rs`: the empty-name refusal now looks at the resolved source. It accepts `""` only when it comes from the project entry; without `projects`, the old refusal stays.
- `src/loop/work.rs`: the header prints `Profile:  (project entry)` for an empty project profile instead of the no-profile text.
- `tests/cli.rs`: extended the project test with the broken-profile-list cases and the new cruise start case; added `loop_supervisor_projects_empty_profile_name`; extended the receive test for an empty project profile, fallback to another project, no `projects`, and an empty default without `projects`. Made `state_root_of` use the same root hash as the code, because the test uses two projects and the old first-directory choice was not stable.
- `loop/README.md`, `loop/roles/config.md`: added the command limits and the main-checkout rule for `receive`.
- `tests/snapshots/loop/config/forms/expected.json`: updated for the configurator text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `ROOT` is found and compared as in `navigator` | `src/loop/session.rs:185-189` uses `path_bytes` and `String::from_utf8_lossy`, the same form as the `navigator` lookup. The canonical main root is used in `tests/cli.rs:73028-73045`; the linked worktree cases pass at `tests/cli.rs:73079-73084`, `73112-73115`, `73135-73142` and `73212-73220`. |
| 2. Order `--profile`, project entry, `supervisor.default`; every agent | `src/loop/session.rs:199-220`. `work` checks a known agent, an unknown agent, a linked worktree and the explicit override at `tests/cli.rs:73093-73119`; `session one` at `tests/cli.rs:73121-73150`; cruise at `tests/cli.rs:73182-73233`; receive with a known and an unknown agent at `tests/cli.rs:73521-73547`. Another project still gets the agent default at `tests/cli.rs:73116-73119`, `73174-73180` and `73263-73273`, and in receive at `tests/cli.rs:73565-73579`. |
| 3. One shared function in `work`, `session one`, `navigate cruise` and `receive` | `default_in_supervisor` is in `src/loop/session.rs:199-220`; cruise calls it at `src/loop/cruise.rs:1557` and receive at `src/loop/receive/audit.rs:509`. The command coverage is the test evidence in row 2. |
| 4. `config --show`, `work` and cruise headers mark the project entry | `tests/cli.rs:73070-73084` checks the `config --show` mark in main and in a linked worktree; `tests/cli.rs:73097-73115` checks `work`; `tests/cli.rs:73194-73195` and `73213-73214` check cruise. For an empty profile, `tests/cli.rs:73429-73449` checks the config mark, the exact header `Profile:  (project entry)`, and the stored roles. |
| 5. Validation problems at `supervisor.projects.ROOT`; missing directory allowed | `src/loop/config.rs:1665-1722` covers a valid missing directory, a non-object container, non-text `3`, absent empty `""`, absent `"missing"`, and both broken profile-list cases. CLI evidence is `tests/cli.rs:73336-73362` and `73364-73390`. |
| 6. Configurator and README text | `loop/README.md:136-152` and `loop/roles/config.md:105-114` explain the key. `loop/roles/config.md:169` tells the configurator to keep `supervisor.projects`. The prompt snapshot is updated and `loop_prompts` passes. |
| D1 case group: an empty profile name in a project entry | Accepted and used: `tests/cli.rs:73409-73462` checks `config --show`, `work` and `session one`; `tests/cli.rs:73549-73563` checks receive with project entry `""` and codex audit agents. Refused when absent: `src/loop/config.rs:1691-1701` and `tests/cli.rs:73351-73362` expect `supervisor.projects./b: no profile named ""`. Old receive behavior without `projects`: normal fallback at `tests/cli.rs:73581-73600`, and an empty default still refuses before audit at `tests/cli.rs:73602-73618`. |
| D1 fault probes | Probe copies under `tmp/probes` (deleted after use), with command form `cargo test --quiet --test cli TEST -- --exact --nocapture`: a control copy passed `loop_supervisor_projects_empty_profile_name`. Restoring the empty-text rejection made the same test fail with exit 101 and `supervisor.projects.ROOT: not a text`. Making receive refuse every empty resolved name made `loop_receive_uses_project_entry_profile_and_default_for_other_project` fail with exit 101 and `has no default profile for the agent claude`. Making `work` treat every empty name as no profile made the empty-profile test fail with exit 101: `Profile: none: every role runs in claude...` instead of `Profile:  (project entry)`. |
| D2 case group: project path with no usable profile list | `tests/cli.rs:73364-73379` checks missing `profiles`; `tests/cli.rs:73380-73390` checks `profiles: []`; both require the broken-list problem and `supervisor.projects.ROOT`. `src/loop/config.rs:1703-1720` covers the same two cases. Fault probe with the same CLI test command form: changing the project check back to one that needed a JSON object profile list made `loop_supervisor_projects_applies_to_work_session_one_cruise_and_config` fail with exit 101 at `tests/cli.rs:73375`; output had only `supervisor: no "profiles" key`. |
| D3 case group: explicit start profile and saved project default in cruise | `tests/cli.rs:73275-73324` starts cruise with project profile `two` and explicit `--profile one`, checks header `Profile: two (project entry)`, first issue roles `profile=one` plus dev claude, then adds an issue without `--profile` and checks `profile=two`, `why=project entry`, dev codex and no `# choice profile`. Fault probes with the same CLI test command form (with only the probe wait limit shortened): ignoring the explicit start option failed with exit 101 at `explicit cruise dev starts claude`; saving the explicit role table as the default failed with exit 101 at `project default cruise dev starts codex`. |
| D4 case group: command limits in help text | `loop/README.md:140-146` and `loop/roles/config.md:108-113` say that `work` and cruise take `--profile NAME`; `session one` and `receive` use the default lookup and have no `--profile` option; `receive` runs only in the main checkout and uses the entry of that checkout. `tests/snapshots/loop/config/forms/expected.json` matches. Fault probe: removing that command-limit sentence from the configurator text made `cargo test --quiet --test loop_prompts loop_prompts -- --exact --nocapture` fail with exit 101 in the `config/forms` snapshot. |
| Files without `projects` work as before | `tests/cli.rs:73392-73404` checks unmarked `config --show` output and the old `work` profile line without the key. Receive fallback and empty-default refusal without the key are checked at `tests/cli.rs:73581-73618`. The full existing suite passes. |
| README gates | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, Windows-target Clippy and `cargo test --locked --quiet` all exited 0. Details under Checks run. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `git diff --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 lib passed; 79 `blt-loop` passed; 878 CLI passed and 1 ignored; 23 `loop_prompts` passed)
- Mutant probes in copies under `tmp/probes`: all listed probes failed as expected; copies deleted; `git status --short` after deletion listed only the nine intended work files
- `blt-loop fingerprint`: `HEAD 9054cce897ac2da73af77b254276a730b2563ef5 diff b220d9b29012 untracked e69de29bb2d1`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b234
Branch: b234-set-a-default-profile-for-each-project-in-the-loop-file
Fingerprint: HEAD 9054cce897ac2da73af77b254276a730b2563ef5 diff b220d9b29012 untracked e69de29bb2d1
Change: 38b39c98460b97e9264604e2ed154f98a2030ea6
Change base: 9054cce897ac2da73af77b254276a730b2563ef5
Change tree: 94f39595e699b1e6798d2659bc3d050d9ecf2e94
