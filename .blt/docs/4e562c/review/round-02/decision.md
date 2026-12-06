# Decision: B95, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Test the lock of a run that was killed (2-1)

- Change: a test where `.git/blt-loop-fork` has the temporary worktree and a `.pid` whose first line is the id of a process that has ended (second line `blt-loop sync` or `blt-loop contribute ID`): sync (or contribute) removes the old worktree and the lock and goes on as normal (sync ends with `Next: none`), and `.git/blt-loop-fork` is gone after the run.
- Where: `tests/cli.rs`, near `loop_sync_with_nothing_new_changes_nothing`; `loop/bin/loop:4753` (`fork_lock`).
- Done when: the mutant `kill -0 "$fl_pid" 2>/dev/null` -> `true` fails the test; the handoff names the test.

### D2 (P3) Test that a failed push puts back the local `contribute/KEY` when the rebuilt tip is new (lead-1)

- Change: a rerun test where the rebuilt tip is not the tip of the first push (for example upstream moved before the rerun) and the push fails (for example a gate pushes to `origin`, as in `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run`): exit 2, `blt-loop: git push to origin failed:`, `origin` keeps its commit, and the local `contribute/KEY` is still the tip of the first push.
- Where: `tests/cli.rs:24567` (change that test, or add one next to it); `loop/bin/loop:5403-5408` (`fork_push`).
- Done when: the mutant that does not put the branch back (line 5405 `git -C "$MAIN" branch -f "$BR" "$fp_old"` -> `:`) fails the test; the handoff names the test.

### D3 (P3) The handoff names the right test for the `--force` mutant (2-3)

- Change: the next handoff says that the mutant `--force-with-lease=...` -> `--force` is caught by `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run` only (in `loop_contribute_again_stops_for_a_commit_on_origin_that_it_did_not_push` the stop comes before the push).
- Where: `review/round-03/handoff.md`, D1 evidence and "Disputed".
- Done when: the handoff text says this; no code change.

## Rejected points

| Point | Reason |
| --- | --- |
| 2-2 (test for `the temporary worktree ... is gone`) | The check at `loop/bin/loop:5374` is a second guard. Each gate runs as `cd "$FORK_WT" && ...` (`loop/bin/loop:5383`), so with the worktree gone a gate fails and contribute stops; `Gates: passed` cannot print without a run when the template has gates. The cause seen in round 01 (another run removed the worktree) is tested by `loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on`. A test would need a hook made only to remove the worktree. |
| Handoff "Disputed", D1 mutant "lease from `ls-remote`" with the stop kept | Accepted as the handoff says: `loop/bin/loop:5287` stops unless the `origin` value equals the local tip, so both leases are the same at the push (code read by the lead and report 2). No test is needed. |
| Handoff "Disputed", D8: remove the `none)` branch of `finish_next` | Keep it: it gives the design section 3 line when no step is left (for example an issue with no docs), and `loop_closer_names_contribute_when_the_archive_step_is_not_offered` tests it. |
| Handoff "Disputed", open from round 01 (absolute A13 path, the design's conflict stop text, no real `gh`) | No change: no report of round 01 or 02 asks for one; the texts follow the design and CA2, and "Done when" asks for a `gh` shim, not GitHub. |
| Report 2 and lead "Not verified": lock race and a reused process id | Not reproduced (lead probe: 60 runs at the same time, five times, one lock each time). No change unless a probe shows it. |

## Decided by the person

No question in this round: no contract or scope point changes. The changes above are tests and handoff text only. Contract points changed: none.

## Sources

- `review/round-02/audit-2.md` (report 2, finished): 2-1 (D1), 2-2 (rejected), 2-3 (D3).
- `review/round-02/audit-lead.md`: lead-1 (D2).
- `review/round-02/handoff.md`: "Disputed" items, each with a verdict above; "Contract notes" CA1 and CA2 `done` (checked in the lead report).
- `blt-loop status B95`: report 2 finished; no other report in progress.
- `blt show B95` (Version 01b250b81a3f3b7d), not changed.
