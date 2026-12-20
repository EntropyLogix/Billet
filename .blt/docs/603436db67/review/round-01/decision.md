# Decision: B234, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Accept all profile names that exist (lead-1)

- Change: Judge a text value by whether it names a profile. A project
  entry that names an existing profile under `""` must work, including
  in `receive`. If that key does not exist, report the unknown name.
- Where: `src/loop/config.rs:494-509`, `src/loop/receive/audit.rs:509-522`.
- Done when: Tests show the profile is accepted and used for a
  matching project, the same name is refused at the project path
  when the profile is absent, and `receive` without `projects` keeps
  its old behavior.

### D2 (P2) Show the project path when there is no profile list (lead-2)

- Change: Keep the problem for the broken profile list and report the
  unknown project profile at `supervisor.projects.ROOT` when the list
  is missing or not an object.
- Where: `src/loop/config.rs:456,494-509`.
- Done when: Both cases show the project path in `config --show`.

### D3 (P2) Test an override at the start of cruise (lead-3)

- Change: With a project entry, start cruise with an explicit profile
  that has different roles. Add a second issue without `--profile`.
  Check the first issue's role, the project source in the run header
  and the second issue's role from the saved project profile.
- Where: `tests/cli.rs:73185-73216`.
- Done when: The test fails if cruise ignores the explicit option at
  start, and also fails if cruise saves the explicit role table as
  the default for later issues.

### D4 (P2) State which command can use each choice (lead-4)

- Change: In the new help text say that `work` and cruise take
  `--profile`; `session one` and `receive` use the default lookup.
  State that `receive` still runs only from the main checkout.
- Where: `loop/README.md:136-148`, `loop/roles/config.md:105-114`,
  `tests/snapshots/loop/config/forms/expected.json`.
- Done when: Both texts match the command usage and the prompt
  snapshot passes.

## Rejected points

| Point | Reason |
| --- | --- |
| Add `--profile` to `session one` or `receive`, or let `receive` run from a linked worktree | Keep existing command limits. The new lookup does not need either change. |

## Decided by the person

No new decision. The contract is unchanged. Keep the key in the shared
loop file and keep the old output without the key, apart from the new
config role text.

## Sources

- `blt show B234`, points 1-6 and Done when.
- `handoff.md`, round 01.
- `audit-lead.md`, round 01: all four findings accepted for rework.
  No other auditor reports were present.
