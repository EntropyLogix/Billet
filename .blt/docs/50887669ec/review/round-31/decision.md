# Decision: B129, round 31

## Verdict

changes needed

## Changes

Stage 8 gets one more fix round (Q3) with D1 and D2. D1 of round 30 is
done; only the CI proof of D1 of round 29 is open. Do not start stage 9.

### D1 (P1) Find the main checkout with a Git that has no `worktree list -z` (lead-1)

- Change: in a linked worktree, the registry lookup works with each Git
  that 1.5.0 works with. When Git does not know `-z` for `worktree list`,
  blt-loop gives the exit code, stdout, stderr and files of 1.5.0, with no
  Git usage text. With a newer Git nothing changes, also for a main
  checkout whose name ends in a line break.
- Where: `src/loop/issue.rs` (`worktree_main`, `locate`).
- Done when: a test with a `git` that refuses `worktree list` with `-z`
  (error text, exit 129) runs `status`, `dev` and `close` in a linked
  worktree and compares exit code, stdout and stderr of the shell, the
  hand-off and the binary. `locate_linked_worktree_uses_main_checkout_ending_in_newline`
  and the five `loop_git_*` tests pass; a real failure of `worktree list`
  still shows its error line once. A mutant that always needs `-z` fails
  the new test.

### D2 (P3) Keep the main registry when `git rev-parse --git-dir` fails (lead-2)

- Change: when this call fails in a linked worktree, blt-loop uses the
  registry of the main checkout, as 1.5.0 lines 305-307. It never reads or
  writes the branch's copy of `.blt` in this case.
- Where: `src/loop/issue.rs` (`locate`, the condition with
  `git_dir.is_some()`).
- Done when: a test with a `git` that fails only for `rev-parse --git-dir`
  runs `design` in a linked worktree whose branch has `.blt`; `Root:` and
  the new document are in the main checkout, and the output is the same as
  1.5.0 for the hand-off and the binary. A mutant with the old condition
  fails it.

The README gates, `cargo +1.89 test --locked` and Windows Clippy pass. No
push, no CI run and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| When `git worktree list` itself fails, the port refuses earlier than 1.5.0 | Only a stub makes it. The port shows Git's error, refuses and writes nothing. |
| From a linked worktree, the port finds a main checkout whose name ends in a line break; 1.5.0 refuses | Shown in the handoff of round 09 (B147, E4) and tested; not a new point. |
| Windows cause of the red close goldens is not named | As in round 30: no push (person, note of 2026-12-12 00:33:55). A red OS in the next CI run is a change of the next lead decision. |

## Decided by the person

None in this round. No contract point changed.

## Sources

- `blt show B129`; `architecture.md` (G2-G5, E1-E6, stage 8);
  `review/round-30/decision.md`; `review/round-31/handoff.md`;
  `review/round-31/audit-lead.md`, the only report of this round.
