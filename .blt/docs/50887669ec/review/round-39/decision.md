# Decision: B129, round 39

## Verdict

changes needed

## Changes

Stage 11 (`receive N --audit-only`) is accepted with no open findings.
Round 38 D1 is done: the navigator's macOS run of this fingerprint passes
`cargo test --locked` (`tmp/remote/billet-mac-20261213-031302.log`), and
Windows (`tmp/remote/billet-win-20261212-230118.log`) and Linux (my runs)
are green (`audit-lead.md`, "Verified claims"). The verdict starts stage
12 under Q3; it asks for no more stage 11 changes. First the stage 11 work
is committed on `b129-port-blt-loop-to-rust`. Do not start stage 12 before
that commit. No push, no CI run and no install from the branch.

### D1 (P2) Stage 12: Receive

- Change: record the stage 12 goldens from `v1.5.0` before porting, then
  port `receive N` and `receive N --no-audit` (architecture stage 12;
  `v1.5.0` lines 6700-7464: `receive_merge_settings`,
  `receive_workflow_id`, `receive_list_runs`, `receive_run_identity`,
  `receive_proven`, `receive_ci_check`, `receive_ci_inspect`,
  `receive_wait_ci`, `receive_ci_verify`, `receive_pr_checks`,
  `receive_lease_push`, `receive_wait_own_pushed_head`,
  `receive_fetch_base`, `receive_merge_and_confirm`,
  `receive_check_main_ff`, `receive_fast_forward_main`,
  `receive_cleanup`, and the taking flow of `role_receive`; reuse what
  stage 11 ported). Turn on the hand-off in `loop/bin/loop` for all
  forms of `receive`; `work`, `session` and the later stages stay in the
  shell. `receive` runs only `git`, `gh`, `blt` and the configured audit
  agents from `PATH` (no `jq`, `awk`, `sed`, `timeout`, `gtimeout`,
  `mktemp`, `date`, `sh`). The CI wait and its deadlines run in Rust
  (E5). No new behavior.
- Where: `src/loop/` (the receive module of stage 11), `loop/bin/loop`
  (hand-off for `receive`), `tests/golden/loop/receive/**`,
  `tests/loop_golden.rs`, and `tests/cli.rs` if needed (G7).
- Done when:
  - Recorded goldens from `v1.5.0` with a local upstream/fork repository
    and stubbed `gh` and agents (G6) cover: usage refusals of `receive N`
    and `--no-audit`; the audit gate before taking (accepted, changes
    needed, `--no-audit`); confirmation (yes, no); lease push and a lost
    lease; the wait for the own pushed head; CI wait, inspect and verify
    (success, failure, no run, a run of another head, time limit); PR
    checks; fetch of the base; merge and its confirmation (merged, not
    merged, merge settings refusal); main fast-forward and its refusals
    (dirty main, main not a fast-forward); cleanup of the temporary
    worktree and lock. Commit tokens name the commits of every repository
    of the case (Done when 2, G4). Each written case, and each refusal
    with no case, has its reason in the handoff.
  - Golden or CLI tests show the result when `git`, `gh`, `blt` or an
    agent fails or times out in the middle (push, CI wait, merge,
    fast-forward), when the run is stopped by a signal, and when a lock
    is held or left: as in 1.5.0.
  - A test or the handoff shows that the port uses only the Git and `gh`
    options of 1.5.0, and Git's and `gh`'s error lines are shown or
    hidden as in 1.5.0.
  - No path that `receive` gives to Git, `gh`, agents or prints is in
    Windows verbatim form (use `src/loop/paths.rs`).
  - All goldens pass against the shell and the hand-off; all CLI tests
    pass with the hand-off on (any test that shimmed a system tool Rust
    no longer runs, for example `date` for receive deadlines (R2),
    follows G7 and is listed in the handoff). Each behavior point of the
    stage has a mutant that its tests catch; the handoff lists mutant and
    test.
  - The README gates (`cargo fmt --check`,
    `cargo clippy --locked --all-targets -- -D warnings`,
    `cargo test --locked`), `cargo +1.89 test --locked`, Windows Clippy
    (`cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`),
    and `tests/cli.rs` with no `blt` on `PATH` pass. No push, no CI run
    and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P3): the handoff's host cause of the round 38 macOS failures is not proven | Round 38 D1 allowed a host cause with evidence and no code change; its "Done when" is met (macOS full run green on this fingerprint, the two tests alone green, Windows and Linux green). The cause stays open under "Not verified" in `audit-lead.md`, with the checks that would confirm it. If the two `renamed_file` tests fail again on macOS (the CI run on the stage 11 commit, or a later remote run), that is a change of the next decision: make them not depend on Git's background maintenance, or fix the cause found then. |

## Decided by the person

None in this round. No contract point changed, and no point of contract or
scope is open. Stage 12 starts only after the commit of stage 11 (Q3).

## Sources

- `blt show B129` (Change, Done when 2, 4, 5, 10, Q3, QA, QB, E5; notes
  of `2026-12-11 05:08:03`, `2026-12-13 01:41:26`, `02:11:32`,
  `02:37:35`, `02:55:24`); `architecture.md` (G1-G7, E1-E8, R2,
  `## Steps` stages 11-12).
- `review/round-38/decision.md`; `review/round-39/handoff.md`;
  `review/round-39/audit-lead.md`, the only report of this round.
- `tmp/remote/billet-mac-20261212-230118.log`, `-230713.log`,
  `-20261213-031142.log`, `-20261213-031302.log`;
  `tmp/remote/billet-win-20261212-230118.log`; `tmp/remote-test.sh`.
- `git show v1.5.0:loop/bin/loop`, lines 6700-7464.
- My runs: gates, `cargo +1.89 test --locked`, `tests/cli.rs` with no
  `blt` on `PATH`, and a Git auto-maintenance probe in a temp directory.
