# Decision: B159, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Report a committed removal as committed

- Finding: `lead-1` accepted.
- Change: Keep pre-commit undo. Once a removal commits, tell the caller it did; keep a repairable journal if cleanup fails. Do not tell the caller a completed removal failed.
- Where: `src/loop/navigate/batch.rs`, navigator removal output.
- Done when: An injected pre-commit error leaves every old file and no success output. An injected prune error after commit does not report a failed removal, and the next run clears the journal while keeping the removal.

### D2 (P1) Keep old thread number limits

- Finding: `lead-2` accepted.
- Change: Take the old limit from all thread rows before removing any or renaming a chapter. Keep it under both chapter names, and keep any higher limit already held under the new name.
- Where: `src/loop/navigate/model.rs`, `src/loop/navigate/edits.rs`.
- Done when: Start with 1.5.x files and no saved limit. Removing the highest thread directly, with its topic, or with its chapter does not reuse it. Renaming and then using the old name again preserves both limits.

### D3 (P1) Read empty old topics after the first edit

- Finding: `lead-3` accepted.
- Change: A saved number map must still allow an old topic with zero decisions. Keep the map checks for old decisions that do have numbers.
- Where: `src/loop/navigate/model.rs`.
- Done when: A first edit in another topic or a `pause` does not make an empty 1.5.x topic unreadable.

### D4 (P1) Keep old free lines safe across the format change

- Finding: `lead-4` accepted.
- Change: Keep old free lines as free text after migration, even if their first words look like a new decision row.
- Where: `src/loop/navigate/model.rs`.
- Done when: The old probe line is readable before and after an edit, still is not a decision, and does not change any true decision's number or text.

### D5 (P1) Honor a thread's closed source scope

- Finding: `lead-5` accepted.
- Change: For thread close, reopen and move, check the chapter and the thread's source topic when it still has one. Name a closed chapter before a closed topic. Keep the supported move of a closed orphan to an open topic.
- Where: `src/loop/navigate/edits.rs`, open views.
- Done when: The closed-topic reopen and move probes both give the right reopen hint without a write. No open view shows a note hidden by its parent.

### D6 (P1) Make Git-free lookup agree with normal lookup

- Finding: `lead-6` accepted.
- Change: Tell a separate Git directory or a submodule apart from a linked worktree. Read valid link paths without losing line breaks or path bytes. Keep the refusal for a missing linked main path.
- Where: `src/loop/issue.rs`.
- Done when: `show` and `remove` use the same notes in a submodule, a separate Git directory and a linked worktree with a newline in the main path. Run with the no-Git shim and compare registry, branch copy and index bytes as needed.

### D7 (P1) Rename a chapter with old move links

- Finding: `lead-7` accepted.
- Change: Rename a chapter and write its affected history in one step even when a stored move link names that chapter. Keep the old row, and do not treat it as a new thread.
- Where: `src/loop/navigate/edits.rs`, `src/loop/navigate/batch.rs`.
- Done when: The move, remove and two-rename case can rename to `gamma`, and the old history is still readable. A failure in that write leaves the old name and every old file.

### D8 (P2) Keep orphan threads out of a new topic's history

- Finding: `lead-8` accepted.
- Change: Use the thread's topic link, not just its topic name, for topic history.
- Where: `src/loop/navigate/views.rs`.
- Done when: Recreating the old name does not add the orphan to topic history. Chapter history and `find` still show it, and an explicit move can attach it.

### D9 (P2) Check the pause before the `place` target

- Finding: `lead-9` accepted.
- Change: Check the pause under the source lock before validating `DIR`.
- Where: `src/loop/navigate.rs`.
- Done when: A paused `place` with a line break in its target gives the resume hint and changes no files.

### D10 (P2) Match the thread forms and close text to the design

- Finding: `lead-10` accepted.
- Change: Print `Closed thread THREAD` for `close thread` and keep `THREAD is done` for `done`. Reject blank close results and summaries, including a summary of only a non-breaking space. Keep the optional result in the old-ID close hint. Require a full topic name for `move thread` when chapters exist.
- Where: `src/loop/navigate/edits.rs`, `tests/cli.rs`.
- Done when: Exact output and refusal tests cover the cited cases and check that refusals do not change the notes.

### D11 (P2) Bring help, usage and guide into line

- Finding: `lead-11` accepted.
- Change: Show each form, its needed arguments and the optional prefixes. State which writes work during a pause and that edits are all-or-nothing. Give results with `close thread`, not `done`.
- Where: `src/loop/text.rs`, `src/loop/navigate.rs`, `loop/README.md`, `loop/roles/navigator.md` and affected snapshots.
- Done when: The navigator role, usage, help and guide agree with the issued contract and the exact design forms.

### D12 (P2) Make the CLI tests prove the required behavior

- Finding: `lead-12` accepted.
- Change: Add the missing cases in lead-12 and regressions for D1-D10. Test outputs and effects, not how the code gets there.
- Where: `tests/cli.rs`, navigator fault fixture and snapshots as needed.
- Done when: Both surviving mutants fail the new tests. The missing cases in lead-12 are tested, and the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings are within the current contract. |

## Decided by the person

The person asked if a removed thread number can be reused. The current
B159 text says no. No contract change was requested or made.

## Sources

- `audit-lead.md`: sole auditor report, `lead-1` through `lead-12`.
- `handoff.md`, B159, `design.md` and `architecture.md`.
