# Decision: B129, round 48

## Verdict

changes needed

## Changes

Stage 13a (prompts) is accepted. Round 47 D1-D3 are done:
- D1: `session/launch-prompts` skips only its shell replay on macOS
  (`recipe.json:4`); the Rust hand-off runs there
  (`tests/loop_golden.rs:1036-1053`).
- D2: the two `-e1` cases wrap `mkdir` (`tests/loop_golden/stub.rs:298-321`);
  their `expected.json` did not change. With a `mkdir` that prints
  `mkdir: Already exists` (the CI text) the goldens pass (8 hits). Without
  the `wrap_tool` lines both cases are red as in CI 49156963327.
- D3: a forced `gh pr checkout` failure makes the test fail in 0.37 s with
  receive's status and output (`tests/cli.rs:40652`).

All local gates pass (my runs and report 2): fmt, `git diff --check`,
Clippy, Windows Clippy, `cargo test --locked` 579,
`cargo +1.89 test --locked` 579, `tests/cli.rs` with no `blt` 488. The
navigator's runs on this fingerprint are green: billet-mac 3 of 3
(cli 467, golden 30), billet-win (cli 75, golden 22). Proof: `audit-lead.md`
and report 2, "Verified claims".

Report 2 has two P3 findings (2-1, 2-2). They do not make any current case
or run wrong: each is a guard against a future fault. They are D2 and D3
below, done in the next round with stage 14.

The verdict starts stage 14 under Q3. First the stage 13a work is
committed on `b129-port-blt-loop-to-rust`. Do not start stage 14 before
that commit. The navigator then runs CI on that commit. If ubuntu is red
in `session/one-e1` or `session/start-status-e1` there, it is a change of
the next decision. No install from the branch into the person's `PATH`.

### D1 (P2) Stage 14: Switch and remove

- Change: stage 14 of `architecture.md` `## Steps`:
  - The Rust binary is the entry. `loop/bin/loop` and `BLT_LOOP_RUST`
    are removed, and `tests/cli.rs` runs the binary. Tests of the script
    file go with it (`## Affected code`). A test that shims a system tool
    the Rust code no longer runs gets a fault the Rust code meets, or goes
    with a reason in the handoff (Done when 4, G7).
  - The stage 13a prompt cases become plain snapshot tests: Rust output
    against full expected texts in the repository, byte for byte, with no
    recorder and no `v1.5.0` tag. They stay when the other goldens go
    (Done when 11). The source coverage test stays and checks these
    snapshots.
  - E7: `blt-loop archive` prints the text of the summary template in place
    of the path `SKILL-FOLDER/templates/summary.md (template)`. This is the
    only text change. Add a test that every skill file path that blt-loop
    output names exists in the installed skill folder.
  - Install and release (Done when 1, 6-9; A7):
    - `loop/install.sh` needs no `jq`. It installs `bin/loop.exe` from a
      Windows archive. In a clone it installs the `blt-loop` next to the
      `blt` on `PATH`. When that one is missing or of another version, it
      refuses and names `cargo install --path . --locked`.
    - Files that change: `install.sh`; `install.ps1` (only the line before
      `Next:`); `.github/workflows/release.yml` (build `blt-loop`, put it
      at `loop/bin/loop[.exe]`, keep the CR check off the binary, no `jq`
      install); `.github/workflows/ci.yml` if needed;
      `packaging/homebrew/formula.sh` only if needed.
    - Documents: `README.md`, `loop/README.md`, `CONTRIBUTING.md`,
      `TESTING.md`, as `## Affected code` says.
  - `loop/SKILL.md`, `loop/roles/*.md`, `loop/templates/*.md` and
    `loop/agents/openai.yaml` do not change.
  - `skip_shell_macos` goes with the shell replay; if a golden still runs
    the shell, see D3.
- Where: as `## Affected code`, "Last stage", plus `loop/bin/loop`,
  `tests/cli.rs`, `tests/loop_golden.rs`, `tests/loop_golden/*`,
  `tests/golden/loop/**`, `Cargo.toml`.
- Done when:
  - `loop/bin/loop` and `BLT_LOOP_RUST` are gone
    (`rg -n 'BLT_LOOP_RUST'` finds nothing outside the issue documents).
    All goldens and all of `tests/cli.rs` pass against the binary on
    Linux. The navigator's runs pass on billet-mac (cli and goldens) and
    billet-win (goldens).
  - The prompt snapshots need no `v1.5.0` tag and no recorder (a run with
    the tag absent passes). A changed byte in one snapshot fails (mutant
    in the handoff). The coverage test still fails when a role file, a
    template file, `SKILL.md`, the loop part of `README.md` or one
    `{{NAME}}` is in no snapshot.
  - E7 has a case. The skill-path test fails when a path named in output
    is missing from the installed skill folder (mutant in the handoff).
  - `cargo install --path . --locked` into a temporary root installs `blt`
    and `blt-loop` of one version. `cargo package --locked` builds.
  - `loop/install.sh` run from a clone into a temporary home gives the
    skill folder of Done when 7. With no `jq` on `PATH` it works. With a
    missing or other-version `blt-loop` it refuses with the
    `cargo install` text. These are tests or probes in the handoff.
  - `rg -n 'jq|Git Bash|POSIX shell' README.md loop/README.md
    CONTRIBUTING.md TESTING.md install.sh loop/install.sh install.ps1`
    finds no `jq` need. Git Bash or a POSIX shell is named only as the
    way to run `loop/install.sh` (Done when 9).
  - The person's checks stay for them: the release trial on `main`, the
    archive install in Git Bash, and CI on Linux, macOS and Windows
    (Done when 5).
  - The README gates (`cargo fmt --check`,
    `cargo clippy --locked --all-targets -- -D warnings`,
    `cargo test --locked`), `cargo +1.89 test --locked`, Windows Clippy
    (`cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`)
    and `tests/cli.rs` with no `blt` on `PATH` pass. No push, no CI run
    and no install from the branch into the person's `PATH`.

### D2 (P3) `loop_receive_signal_during_take_cleans_up` has an upper bound again

- Change: from 2-1. The wait loop at `tests/cli.rs:40650-40658` has no
  limit. A receive that hangs before `wait_ci` hangs the suite with no
  message from the test. The CI workflows set no `timeout-minutes`.
  Add a long limit that only a real hang meets. When the limit is reached,
  kill receive and fail with "receive never entered wait_ci", the time
  passed, and receive's stdout and stderr. Keep the early-exit check and
  the end checks.
- Where: `tests/cli.rs` (this test only).
- Done when: a probe in a scratch copy where receive hangs before `wait_ci`
  fails the test at the limit with that message and output. The forced
  `gh` failure still fails at once. The normal test passes on Linux and
  in the navigator's macOS runs. The limit is named in the handoff, with
  why it is far above a slow host.

### D3 (P3) `skip_shell_macos` never gives a case with no mode

- Change: from 2-2. With `"ported": false`, `skip_shell_macos` makes
  `modes` return no mode on macOS. The case then passes with nothing run
  (`tests/loop_golden.rs:1036-1062`). No case has this today. If shell
  replay is gone after D1, remove the flag with it. If not, the recipe
  parser refuses `skip_shell_macos: true` unless `ported: true`.
- Where: `tests/loop_golden/recipe.rs`, `tests/loop_golden.rs`.
- Done when: the flag is gone (`rg skip_shell_macos tests` finds nothing).
  Or a harness test shows the parser refusal for a recorded case with
  `ported: false` and `skip_shell_macos: true`.

## Rejected points

| Point | Reason |
| --- | --- |
| 2-1 and 2-2 as blockers of stage 13a | Both are taken as D2 and D3. Neither makes a current case or run wrong. The only `skip_shell_macos` case is ported (`session/launch-prompts`). The test passed 3 of 3 on macOS and on Linux, so stage 13a has no wrong behavior to fix. |
| Report 2, "Not verified": D3 probe of the handoff not re-run | The lead re-ran it: forced `gh pr checkout` failure, test fails in 0.37 s with receive's output (`audit-lead.md`). |

## Decided by the person

- Question 1 (`questions/05-lead.md`): report 2 is done; this decision uses
  it.
- No contract point changed.

## Sources

- `blt show B129` (Done when 1, 4-11; Q3, QA, QB; navigator notes
  2026-12-13 20:33:36, 2026-12-14 00:43:09; notes 2026-12-11 23:56:29 and
  2026-12-12 05:08:36 on E7).
- `architecture.md` (`## Affected code`, `## Steps` 13a and 14, E7, G7, A7).
- `review/round-47/decision.md`; `review/round-48/handoff.md`; reports
  `review/round-48/audit-lead.md` and `review/round-48/audit-2.md`.
- `tmp/remote/billet-mac-20261214-{002841,005257,011807}.log`,
  `billet-win-20261214-002841.log`.
- My runs: all gates, the `mkdir` shim probe and its negative control, the
  D3 forced `gh` failure.
