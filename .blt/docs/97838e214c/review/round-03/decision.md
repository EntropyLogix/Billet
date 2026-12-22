# Decision: B247, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Prefix shared brainstorm listing labels and keep the shared Next runnable

- Change: In `src/loop/navigate/brainstorm.rs`, pass `self.shared` to `row_line` for both open and closed rows in `brainstorm_list`, so a listing on shared notes prints `shared:` labels. Keep bare `blt-loop navigate brainstorm --history` project-only. Make sure the `Next:` command printed for a missing shared brainstorm (`Next: blt-loop navigate brainstorm shared:--history`) runs and lists shared brainstorms with prefixed labels. Add a CLI test.
- Where: `src/loop/navigate/brainstorm.rs:667,677`; `src/loop/navigate.rs:147`; `tests/cli.rs`
- Done when: A CLI test saves a shared brainstorm in section `shared:ch`, runs `show brainstorm shared:ch.missing`, runs the printed `Next:` command, sees exit 0 and `- brainstorm shared:ch.idea`, and sees that `blt-loop navigate brainstorm --history` still lists only project brainstorms.

### D2 (P2) Refuse a shared path when Git cannot confirm it is outside a work tree

- Change: In `git_worktree` (`src/loop/navigate.rs:595-625`), treat a Git start failure and any nonzero result that is not Git's normal not-a-repository result as "inside a Git work tree". `validate_shared_path` must then refuse with the existing named error `shared notes cannot be inside a Git worktree.` and `Next: blt-loop navigate shared DIR`. Keep normal outside-repository paths accepted. Add a CLI test with a failing `git` earlier on `PATH` (exit 128 with `fatal: detected dubious ownership` or exit 1) and a shared path inside another project checkout.
- Where: `src/loop/navigate.rs:595-625`; `tests/cli.rs`
- Done when: The CLI test exits 2, prints the Git-worktree refusal and `Next:`, leaves the other repository and the loop file unchanged, and a normal path outside Git still attaches.

### D3 (P2) Add the missing cross-notebook conflict, general-move and thread-renumbering tests

- Change: Extend `tests/cli.rs` near the cross-notebook move test with:
  1. shared to project and project to shared destination conflicts for topic, chapter and brainstorm (existing destination record);
  2. `move chapter` of `general` across notebooks in both directions;
  3. a cross-chapter move where the moved thread old number differs from the destination next free number (for example remove `T1` first so the chapter has `T2`), asserting the destination thread number and `thread_ids`.
  For the refusals, assert exit 2 and both notebooks byte-unchanged.
- Where: `tests/cli.rs:75760-76050`; `src/loop/navigate/edits.rs:1826,2043-2061,2183-2188`
- Done when: The new tests pass and the `src/loop/navigate/edits.rs:2183` mutant `let new_n = *old_n;` makes the thread-renumbering case fail.

### D4 (P2) Add the missing channel cursor, wait and text validation tests

- Change: Extend the channel test in `tests/cli.rs` with:
  1. after an own `say`, reset or delete the own cursor, run `inbox`, assert no own record is printed and the cursor advances to the own record's sequence;
  2. after `say`, assert the cursor file under the state directory equals the new sequence;
  3. with an unread foreign record present, run `inbox --wait`, assert it prints the record and exits 0;
  4. send empty, newline and control text to `say` and `say --allow`, assert exit 2 and no channel record.
- Where: `tests/cli.rs:76052-76418`; `src/loop/navigate/channel.rs:295-343,392,409-440`
- Done when: Each new check fails when its product change is reverted: dropping the own-sender filter, dropping the `say` cursor write, skipping the first `with_unread` in `wait_unread`, and disabling `single_line` validation.

### D5 (P2) Add the cruise output compatibility test without shared notes

- Change: Extend the cruise test in `tests/cli.rs` to start and read a cruise run on a project with no `shared` key and with `shared: false`. Assert the output has no `--- shared messages ---` section and keeps the old `Next:` output.
- Where: `tests/cli.rs:76420-76592`; `src/loop/cruise.rs:497-501`
- Done when: The test passes and the mutant that adds a shared messages header to the `SharedDir::Unset` branch fails it.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None.

## Sources

- Contract: `cd /config/workspace/Billet && blt show B247` (hash `fbb7902e892c412b`).
- Architecture: `.blt/docs/97838e214c/architecture.md`.
- Contract audit: `.blt/docs/97838e214c/contract-audit.md`.
- Handoff: `.blt/docs/97838e214c/review/round-03/handoff.md`.
- Gate audit: `.blt/docs/97838e214c/review/round-03/audit-gate.md`.
