# Decision: B129, round 34

## Verdict

changes needed

## Changes

Stage 9 (sync) is accepted with no open findings. D1-D5 of round 33 are
done (see `audit-lead.md`, "Verified claims"). The verdict starts stage 10
under Q3; it asks for no more stage 9 changes. First the stage 9 work is
committed on `b129-port-blt-loop-to-rust`. Do not start stage 10 before
that commit. The Windows proof of D1 of round 33 is still open: the
navigator's CI run on the stage 9 commit. If that run is red on an OS, its
fix is a change of the next lead decision.

### D1 (P2) Stage 10: Contribute

- Change: record the stage 10 goldens from `v1.5.0` before porting, then
  port `contribute ID [--force]` (architecture stage 10; `v1.5.0` lines
  9664-10266: `fork_contribute` and the helpers it uses, for example
  `fork_secret`, `fork_replay_commit`, `fork_code_covered`,
  `fork_code_commits`, `fork_dependencies`, `fork_body`, `fork_branch`,
  `fork_files`, `fork_gates`, `fork_push`, `fork_pull_request`, and the
  `fork_receive_*` and `fork_number_bytes` helpers where `contribute` uses
  them). Turn on the hand-off for `contribute` only. `receive`, `work`,
  `session` and the later stages stay in the shell, and shell `receive`
  still works with what the Rust `contribute` leaves (branches, refs, the
  replay map, the lock). `contribute` runs only `git`, `gh` and `blt`
  from `PATH` (no `tar`, `awk`, `sed`, `jq`). No new behavior.
- Where: `src/loop/` (a new module for contribute, reusing `sync.rs`,
  `issue.rs` and the session code where it fits), `loop/bin/loop`
  (hand-off only), `tests/golden/loop/contribute/**`,
  `tests/loop_golden.rs`, and `tests/cli.rs` if needed (G7).
- Done when:
  - Recorded goldens with a local upstream repository and a stubbed `gh`
    (G6) cover: the usage refusals; a success path that makes the branch,
    pushes it and opens the pull request; `--force`; a change found
    through the replay map that `sync` wrote; the dependency and secret
    checks; and each refusal of the stage 10 functions that `contribute`
    can reach. They check the files, commits, refs, branches and
    worktrees that are left. The commit tokens name the commits of every
    repository of the case (Done when 2). Each written case, and each
    refusal with no case, has its reason in the handoff.
  - Golden or CLI tests show the result when `git`, `gh` or `blt` fails in
    the middle (branch, pick, gates, push, pull request), when the run is
    stopped by a signal, when a lock of a dead process is left, and when
    the same command then runs again: as in 1.5.0.
  - A test runs `contribute` with a `git` that refuses each Git option
    that 1.5.0 does not use, or the handoff shows that the port uses only
    the options of 1.5.0. Git's and `gh`'s error lines are shown or hidden
    as in 1.5.0.
  - No path that `contribute` gives to Git or prints is in Windows
    verbatim form (use `src/loop/paths.rs`).
  - All goldens pass against the shell and the hand-off; all CLI tests
    pass with the hand-off on. Each behavior point of the stage has a
    mutant that its tests catch; the handoff lists mutant and test.
  - The README gates, `cargo +1.89 test --locked` and Windows Clippy pass.
    No push, no CI run and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| D1 of round 33 not run on Windows in this round | No push and no CI in a dev round (note of 2026-12-11 05:08:03). The code and the `#[cfg(windows)]` tests are read and pass Windows Clippy; the navigator's CI run on the stage 9 commit is the proof. |
| macOS runs of the stage 9 goldens and CLI tests | The same CI run. |

## Decided by the person

None in this round. No contract point changed, and no point of contract or
scope is open. Stage 10 starts only after the commit of stage 9 (Q3).

## Sources

- `blt show B129` (Change, Done when 2, 4, 10, Q3, QA, QB; notes of
  2026-12-11 05:08:03 and 2026-12-12 05:18:36); `architecture.md` (G1-G7,
  E1-E7, `## Steps` stages 9-10).
- `review/round-33/decision.md`; `review/round-34/handoff.md`;
  `review/round-34/audit-lead.md`, the only report of this round.
- `git show v1.5.0:loop/bin/loop`, lines 9319-9321, 9551-9625,
  9664-10266.
