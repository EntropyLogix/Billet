# Decision: B115, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Refuse when the thread numbers cannot be read

- Change: `move` and `open` check the read of the thread numbers in `open.md`. When it fails, they refuse and change nothing. When it works, the new thread gets the next free number in that chapter.
- Where: `loop/bin/loop` `nav_move` (`:9955-9956`), `nav_open` (`:9817-9818`). Accepts `lead-1` (audit-2 `2-2`).
- Done when: a test makes `sed` fail on the target `open.md` for `move`, and on `open.md` for `open`, and checks exit 2, all notes byte-equal, and no second row with the same ID.

### D2 (P1) Do not lock the notes when the read after `topic` fails

- Change: `topic` prints `Topic … added` only after the index is written. When the index cannot be made after the topic file was written, it removes the new topic file and refuses. Start and `show` work after. The README sentence on read errors says what happens.
- Where: `loop/bin/loop` `nav_topic` (`:9746-9763`), `nav_index` (`:9577-9580`); `loop/README.md:628-630`. Accepts `lead-2` (audit-2 `2-1`, the `topic` part).
- Done when: a test makes the read of the new topic file fail only after it is written (for example an `awk` shim on `*/topics/new.md`) and checks exit 2, no `added` line, no `topics/new.md`, `index.md` byte-equal, and that start and `show` then exit 0.

### D3 (P2) Test each read check of the index

- Change: tests catch the loss of each of the three checks: the per-topic `grep -c` status, the chapter total `grep -c` status (a chapter with no topics), and the refusal in `nav_index` after a read that fails only after the first write.
- Where: `tests/cli.rs` near `loop_navigator_index_refuses_when_a_file_cannot_be_read`. Accepts `lead-3` (audit-2 `2-3`).
- Done when: with each of these checks removed in a copy, a test fails; each test checks exit 2 and the old `index.md` bytes.

## Rejected points

| Point | Reason |
| --- | --- |
| audit-2 `2-1`, the `decide` part (and the same in `open` and `done`) | When only the read after the write fails, the command refuses and keeps the old `index.md`, as the contract asks; it never writes empty counts. The notes stay usable and the next write makes the index right (probe: `decide` with an `awk` shim on the third read of `topics/api.md`). The left write is not a lock. See the scope question below. |

## Scope question for the person

The new P1 findings of rounds 02 and 03 come from shims that make one read fail after the same file was read or written a moment before. They are in the error paths of the shell code. B129 (P0, 1.5.1) moves blt-loop to Rust.

- Question: may `decide`, `open` and `done` keep their write when only the read after the write fails (the old index stays; the next write fixes it), with a note on B129 that each navigator command writes all its files in one step in the port?
- Advice: yes. Fix D1 to D3 now; they stop wrong IDs and a lock. Put the rest on B129. If the person says no, add D4: `decide`, `open` and `done` put back the old file when the index cannot be made after the write.

## Decided by the person

- Scope question: yes. `decide`, `open` and `done` may keep their write when only the read after the write fails; the old index stays and the next write fixes it. No D4. Fix D1 to D3. A note on B129 records the one-step write for the port.

## Sources

- `cd /config/workspace/Billet && blt show B115`
- `.blt/docs/43402fe899/design.md`
- `handoff.md`, round 03
- `decision.md`, round 02
- `audit-2.md`, round 03 (`2-1` to `2-3`)
- `audit-lead.md`, round 03 (`lead-1` to `lead-3`)
