# Decision: B159, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Keep remove out of a bare repository's parent

- Finding: `lead-1` accepted.
- Change: Do not take a linked checkout's non-bare setting as proof
  that its bare common `.git` has a main checkout. Keep the no-Git rule
  and `BLT_DIR` override.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: A real bare clone in `PARENT/.git` with valid notes in
  `PARENT` and linked `core.bare=false` refuses `remove` with no success
  text or Git call, and leaves all notes, registries and indexes alone.
  Keep the round 02 bare cases passing.

### D2 (P1) Keep old thread IDs from naming new work after rename

- Finding: `lead-2` accepted.
- Change: Keep live thread numbers and do not reuse a full thread ID.
  Refuse a chapter rename if it would give a live thread an ID already
  used by a different thread there. Do not point old links at different
  threads. Keep valid renames and the next-number limits.
- Where: `src/loop/navigate/edits.rs`, thread ID data and navigator CLI
  tests.
- Done when: In the `lead-2` case the rename refuses without changing
  any file, and the old moved row cannot lead to the unrelated thread.
  A rename to a name with no such conflict still keeps numbers and
  updates live links.

### D3 (P1) Refuse place when it cannot read the active pause state

- Finding: `lead-3` accepted.
- Change: Keep a read error apart from a missing pause. Check the active
  state under the notes lock, before looking at the new path.
- Where: `src/loop/navigate.rs`, navigator CLI tests.
- Done when: With an unreadable active `.state.json`, `place` gives no
  success text, leaves the loop file alone and does not make the new
  directory. When file access comes back, start still shows the pause.

### D4 (P1) Find the same main notes with a local Git include

- Finding: `lead-4` accepted.
- Change: Keep lookup parity when the main checkout's `core.bare=false`
  is in a local `include.path` file. Keep refusal safe when no main
  checkout can be found. Do not run Git for `remove`.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: With the local include in `lead-4`, `show` and `remove`
  use the same main notes, only the intended note set changes, and the
  failing Git shim records no calls.

### D5 (P1) Count only threads in force in the start chapter list

- Finding: `lead-5` accepted.
- Change: Do not report a stale 1.5.x index total as the count of open
  threads. Keep normal reads local for current-format notes and do not
  write on start.
- Where: `src/loop/navigate.rs`, legacy navigator CLI tests.
- Done when: With `general` current and the stale `alpha` fixture in
  `lead-5`, start and `show chapter alpha` both count 0 open threads,
  `find` gives the closed row, and all note bytes stay the same. Run the
  README gates after all changes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings are in the current contract. |

## Decided by the person

No new contract or scope decision was needed. No contract text changed.
Keep safe lookup without Git, stable thread IDs, pause across sessions
and open counts for old notes.

## Sources

- Round 03 `audit-lead.md`: only auditor report, `lead-1` through `lead-5`.
- Round 03 `handoff.md`, round 02 `decision.md`, B159, `design.md` and
  `architecture.md`.
