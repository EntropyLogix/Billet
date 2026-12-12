# Decision: B129, round 32

## Verdict

changes needed

## Changes

Stage 8 (archive) is accepted with no open findings. D1 and D2 of round 31
are done (see `audit-lead.md`, "Verified claims"). The verdict starts
stage 9 under Q3; it asks for no more stage 8 changes. First the stage 8
work is committed on `b129-port-blt-loop-to-rust`. Do not start stage 9
before that commit. The CI proof of D1 of round 29 is still open: the
stage 8 commit gets a CI run when the person allows the push. If that run
is red on an OS, its fix is a change of the next lead decision.

### D1 (P2) Stage 9: Sync

- Change: record the stage 9 goldens from `v1.5.0` before porting, then
  port `sync` with `issue_merge`, the replay of local commits, the dropped
  commits of issues closed upstream, and the renumbering (architecture
  stage 9; `v1.5.0` lines 8942-9664 as used by `fork_sync`, and the
  helpers they use). Turn on the hand-off for `sync` only. `contribute`,
  `receive`, `work`, `session` and the later stages stay in the shell, and
  `contribute` still works with the lock and the replay map that the Rust
  `sync` writes. `sync` runs only `git` and `blt` from `PATH` (no `tar`,
  `awk`, `sed`, `jq`). No new behavior.
- Where: `src/loop/` (a new module for sync, reusing `issue.rs` and the
  session code of `status.rs` where it fits), `loop/bin/loop` (hand-off
  only), `tests/golden/loop/sync/**`, `tests/loop_golden.rs`, and
  `tests/cli.rs` if needed (G7).
- Done when:
  - Recorded goldens with a local upstream repository cover: the usage
    refusals; no new commits; new commits with no, one and more local
    commits on top; a commit already upstream; dropped commits; a merge of
    an issue file changed on both sides; a conflict (main unchanged);
    renumbering with no change, with changes, and with numbers that wait
    for each other; a registry in a subfolder; and each refusal of
    `fork_setup`, `fork_lock`, `fork_checks`, `fork_sessions`, `fork_stay`,
    `fork_fetch`, `fork_replay`, `fork_save_replay_map`, `fork_renumber`
    and `fork_sync_run` that `sync` can reach. They check the files,
    commits, refs and worktrees that are left. The commit tokens name the
    commits of both repositories (Done when 2). Each written case, and
    each refusal with no case, has its reason in the handoff.
  - Golden or CLI tests show the result when `git` or `blt` fails in the
    middle (worktree, replay, map, reset, `blt update`, commit), when the
    run is stopped by a signal, when a lock of a dead process is left, and
    when the same command then runs again: as in 1.5.0.
  - A test runs `sync` with a `git` that refuses each Git option that
    1.5.0 does not use, or the handoff shows that the port uses only the
    options of 1.5.0. Git's error lines are shown or hidden as in 1.5.0.
  - All goldens pass against the shell and the hand-off; all CLI tests
    pass with the hand-off on. Each behavior point of the stage has a
    mutant that its tests catch; the handoff lists mutant and test.
  - The README gates, `cargo +1.89 test --locked` and Windows Clippy pass.
    No push, no CI run and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| The port does not print the shell's `Killed` line when a signal kills `git` | Text of the 1.5.0 shell about a failed command, not of Git or blt-loop (E1). Exit code, stdout and files are the same. |
| `locate_linked_worktree_uses_main_checkout_ending_in_newline` fails with a Git that has no `worktree list -z` | Only `-z` can show such a path; 1.5.0 refuses there. D1 of round 31 asks for this result only with a newer Git. |
| macOS and Windows runs of the goldens | No push and no CI (person, note of 2026-12-12 00:33:55). |

## Decided by the person

None in this round. No contract point changed, and no point of contract or
scope is open. Stage 9 starts only after the commit of stage 8 (Q3).

## Sources

- `blt show B129` (Change, Done when 2, 4, 10, Q3, QA, QB, notes of
  2026-12-11 05:08:03 and 2026-12-12 00:33:55); `architecture.md` (G1-G7,
  E1-E6, `## Steps` stages 8-10).
- `review/round-31/decision.md`; `review/round-32/handoff.md`;
  `review/round-32/audit-lead.md`, the only report of this round.
