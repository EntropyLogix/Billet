# Decision: B115, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Refuse the move when an index cannot be made

- Change: when `move` cannot read a topic or `open.md` while it makes either index, it changes nothing and refuses, as for a failed write. Both indexes stay valid.
- Where: `loop/bin/loop` `nav_index_text`, `nav_move`. Accepts `lead-1` (audit-2 `2-1`).
- Done when: a test makes the read of the moved topic fail while the target index is made (for example an `awk` shim that fails on `chapters/zed/topics/api.md`) and checks exit 2, files byte-equal to before, no temporary files, and that start and `show` work.

### D2 (P2) Keep the backups when the undo fails

- Change: when the undo of a failed `move` cannot put a file back, keep each backup that was not put back, and name those files in the refusal.
- Where: `loop/bin/loop` `nav_move_undo`, `nav_move_clean`. Accepts `lead-2` (audit-2 `2-2`).
- Done when: a test makes a write and then one restore fail, and checks that the refusal names the kept backup and that the backup has the old content.

### D3 (P3) Say which commands need the chapter prefix

- Change: the README sentence names the commands that need `CHAPTER.TOPIC` or `CHAPTER.T3` (`topic`, `decide`, `open`, `done`, `show`) and the forms of `move`; start, `use`, `chapter`, `make` and `place` take no prefix.
- Where: `loop/README.md` (`## Navigator`, near lines 605-608). Accepts `lead-3` (audit-2 `2-4`).
- Done when: the README needles in `loop_navigator_role_text_and_docs` match the new sentence.

## Rejected points

| Point | Reason |
| --- | --- |
| audit-2 `2-3` (undo changes file modes) | Every B113 write (`nav_write`: `mktemp`, then `mv`) leaves the file at `0600`; a probe on base `main` showed `644` to `600` after `open`. A refused `move` leaves the same modes as a successful command. The contract and round 01 D1 are about content, which stays byte-equal. |

## Decided by the person

None in this round.

## Sources

- `cd /config/workspace/Billet && blt show B115`
- `.blt/docs/43402fe899/design.md`
- `handoff.md`, round 02
- `decision.md`, round 01
- `audit-2.md`, round 02 (`2-1` to `2-4`)
- `audit-lead.md`, round 02 (`lead-1` to `lead-3`)
