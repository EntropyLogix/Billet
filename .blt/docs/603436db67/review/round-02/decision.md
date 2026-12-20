# Decision: B234, round 02

## Verdict

accepted

## Changes

### D1 (P1) Accept all existing project profile names

- Change: Accept a text project value when it names a profile, including an
  empty name. Keep the old empty-default refusal without `projects`.
- Where: `src/loop/config.rs:496-514`, `src/loop/receive/audit.rs:509-528`,
  `src/loop/work.rs:411-426`.
- Proof: The empty-profile CLI test passes for `config --show`, `work`, and
  `session one`. The receive test passes for an empty project entry and keeps
  the old empty-default refusal without `projects`.

### D2 (P2) Keep the project path with a broken profile list

- Change: Report an unknown project profile at
  `supervisor.projects.ROOT` when `profiles` is missing or is not an object.
- Where: `src/loop/config.rs:454-514`.
- Proof: The unit and CLI tests cover both broken profile-list shapes and
  require the project path in each output.

### D3 (P2) Cover explicit and saved cruise profiles

- Change: Test an explicit profile for the first cruise issue and the saved
  project profile for a later issue without `--profile`.
- Where: `tests/cli.rs:73275-73324`, with resolver use in
  `src/loop/cruise.rs:1551-1560`.
- Proof: The CLI test passes and the isolated resolver mutant fails both
  project profile assertions.

### D4 (P2) State command limits in help text

- Change: Explain that `work` and cruise take `--profile`, while `session
  one` and `receive` use default lookup. State that `receive` runs in the
  main checkout and uses that checkout's project entry.
- Where: `loop/README.md:136-152`, `loop/roles/config.md:105-114`, and
  `tests/snapshots/loop/config/forms/expected.json`.
- Proof: The prompt snapshot and `loop_prompts` tests pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Add `--profile` to `session one` or `receive` | The contract keeps the existing command limits. |
| Let `receive` run from a linked worktree | The contract keeps `receive` in the main checkout. |

## Decided by the person

No new decision. The contract is unchanged. All four round 01 changes are
done, so the verdict is accepted.

## Sources

- `blt show B234`, points 1-6 and Done when.
- Round 01 decision, D1-D4.
- Round 02 handoff and the lead audit in
  `.blt/docs/603436db67/review/round-02/audit-lead.md`.
