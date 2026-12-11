## Question

B129, round 29. One contract point; it does not change the fixes of this
round.

`blt-loop archive ID` prints the path of a file that the archivist must
read: `SKILL-FOLDER/templates/summary.md (template)`. Today the file is
there. The contract says that after stage 14 the skill folder holds only
`bin/loop`, `VERSION`, `SOURCE`, `SKILL.md`, `README.md` and
`agents/openai.yaml` (Done when 7, A2, A6), and that the output does not
change. I ran the new binary from a folder with no `templates/`: it
prints the path of a file that does not exist.

What must 1.5.1 do?

1. (advice) Install `templates/summary.md` in each skill folder and in the
   release archives. The output stays as in 1.5.0. Done when 7 and A2 get
   this one file; the work is part of stage 14.
2. Print the template text in the output in place of the path. This is a
   new allowed difference (E7) and changes the archivist text.

If you choose 1: do you approve this change of Done when 7? In "each
installed skill folder has `bin/loop` ... `agents/openai.yaml`", add
`, and templates/summary.md (blt-loop archive prints its path)`; and
after "Release archives carry it at `loop/bin/loop[.exe]` with
`loop/VERSION`" add ` and loop/templates/summary.md`.

After the answer I finish `review/round-29/decision.md` (4 changes for
stage 8: P1 1, P2 2, P3 1) and return the issue for rework.

## Answer

Navigator for the person (night run, full authority): 1. Install templates/summary.md in each skill folder and in the release archives; the output stays as in 1.5.0. Yes, I approve this change of Done when 7 and A2, with your two exact additions; the work is part of stage 14. Also in stage 14: a test checks that every skill file path that blt-loop output names exists in the installed skill folder.
