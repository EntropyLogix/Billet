# Decision: B115, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep the notes whole when a move fails

- Change: `move` changes nothing when any write fails: the topic file and its open threads stay in the source, the target `open.md` is unchanged, and both indexes stay valid. Then it refuses.
- Where: `loop/bin/loop` `nav_move`. Accepts `lead-1` (audit-2 `2-1`).
- Done when: a test makes one write of `move` fail (for example a `mv` that fails for the target `open.md`) and checks that the files are the same as before and that start and `show` still work.

### D2 (P2) Do not read the threads of other chapters

- Change: start with a chapter other than `general` current, and a command on another chapter, do not read root `open.md`; start takes the `general` count from its index.
- Where: `loop/bin/loop` `nav_layout`, `nav_start`. Accepts `lead-2` (audit-2 `2-2`).
- Done when: a test with root `open.md` not readable and another chapter current passes for start and for `show CHAPTER.TOPIC`.

### D3 (P2) Only start reads `current.md`

- Change: commands other than start do not read `current.md`. `use` replaces it; it may refuse a file with no blt-loop mark line, but not a file with a bad chapter name. `loop/README.md` says the same in Basic English.
- Where: `loop/bin/loop` `nav_layout`, `nav_use`; `loop/README.md` (Navigator). Accepts `lead-3` (audit-2 `2-3`).
- Done when: tests: with `current.md` not readable, `show CHAPTER.TOPIC` and `use general` work; with a bad name on its second line, `use general` fixes it and start then works.

### D4 (P3) Keep the B113 error order with no chapters

- Change: with no chapters, `topic BAD` gives the bad name error before the notes directory check, as in B113.
- Where: `loop/bin/loop` `nav_topic`. Accepts `lead-4` (audit-2 `2-4`).
- Done when: a test with no notes directory checks the bad name error.

## Rejected points

| Point | Reason |
| --- | --- |
| audit-2 "Not verified": every output line names the chapter, also raw Markdown, `- none`, `Not committed:` | `design.md` gives these exact views; the code matches them. |

## Decided by the person

- Contract changed with the person's approval (after this audit): the start and `use` line is `Chapter: CHAPTER (TEXT)`, not `Chapter: NAME: TEXT`; Start step 4 names the current chapter. The developer changes the code and tests to `Chapter: CHAPTER (TEXT)`.

## Sources

- `cd /config/workspace/Billet && blt show B115`
- `.blt/docs/43402fe899/design.md`
- `handoff.md`, round 01
- `audit-2.md`, round 01 (`2-1` to `2-4`)
- `audit-lead.md`, round 01 (`lead-1` to `lead-4`)
