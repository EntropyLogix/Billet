# Decision: B113, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Remove the notes language

- Change: accept `lead-1`, as the changed contract says. No `navigator language` command, no `language` key in the loop file, no `Language:` line at start, no language question in the role, and no "Talk in the person's language..." rule in the role. Add the "Notes text" rules of the contract to the Notes part of `loop/roles/navigator.md`. Change README, usage and tests to match.
- Where: `loop/bin/loop` (usage, `nav_settings`, `nav_start`, the `language` command, loop file check), `loop/roles/navigator.md`, `loop/README.md`, `tests/cli.rs:25279`.
- Done when: a test shows that start has no language line and that `navigator language X` is refused as an unknown command; `grep -i language loop/roles/navigator.md` prints nothing; the role Notes part has the "Notes text" rules.

### D2 (P3) Index count text right for every count

- Change: accept `lead-2`. Use a form that is right for every count, for example `- api: decisions 1, open threads 1`.
- Where: `loop/bin/loop`, `nav_index`; README if it shows the line.
- Done when: a test checks the index line with 1 and with 2.

### D3 (P1) Write only into notes made by blt-loop

- Change: accept `2-1` and `2-2`. `make` and `place` write only into an empty or new directory, or into notes that blt-loop made; the check does not trust a title or one line that a person's file can also have. Start shows a directory as ready, and `topic`, `decide`, `open` and `done` write, only when it holds notes that blt-loop made. Else they refuse before any write, name the file, print `Next: blt-loop navigator place DIR`, exit 2, and leave the files and the loop file as they were.
- Where: `loop/bin/loop`, `nav_has_layout`, `nav_need_dir`, `nav_setup`, `nav_start`.
- Done when: tests for the two reproduce cases of `2-1` and the case of `2-2` (start, then `topic plan`): exit 2 or the setup step, files and loop file unchanged; notes made by `make` still work with start, `place` and all note commands.

### D4 (P1) A new thread is always on its own line

- Change: accept `2-3`. `open` (and every write to `open.md` or a topic file) keeps each item on its own line, also when the file has no final newline.
- Where: `loop/bin/loop`, `nav_open`, `nav_decide`, `nav_done`.
- Done when: a test removes the final newline of `open.md`, runs `open`, and checks two thread lines, the index count 2, and `done T2` exit 0; the same for a topic file and `decide`.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings need changes. |

## Decided by the person

- In another session the person changed the contract (lead note 2026-12-07 05:25:10 UTC): no notes language setting; notes in Basic English unless the repository rules or the person say other; one-line decisions and threads; a changed decision names the one it replaces. This gives D1. Contract points changed: "Notes text" (new), "At the first start ... language" (removed), Done when ("no language question, command or setting").
- The person asked for D2 (count text).

## Sources

- `.blt/docs/82e110affe/review/round-03/handoff.md`
- `.blt/docs/82e110affe/review/round-02/decision.md`: D1 done for a plain foreign file; gaps in D3.
- `.blt/docs/82e110affe/review/round-03/audit-2.md`: 2-1, 2-2, 2-3 reproduced and accepted as D3, D4.
- `.blt/docs/82e110affe/review/round-03/audit-lead.md`: lead-1, lead-2 as D1, D2.
