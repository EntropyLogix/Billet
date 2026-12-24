# Navigator trial of round 01 on real talks

The debug build ran on copies of the state of Billet, ZXLore and EntropyFX.

- Person texts: 588, none missing in the load file. (One `<agent-message>` record is left out, that is right.)
- Navigator texts in turns of the person: 782, none missing. After a notice inside the turn (N1): 42, none missing.
- Hook (N2): with cwd `/tmp` it printed 7,788 characters and named the project directory. Role session, other session and `clear`: nothing.

## N4 (P3) The lines for left out parts are mostly noise

Each line repeats the full path of the day file (about 150 characters), and most lines stand for one or two work lines and no report. Wanted: the day file is named once, at the start of its part in the load file; the line holds only the times and the counts, and leaves out a count of 0, for example `(07:54-08:03: 7 reports, 9 work lines)`. This keeps the meaning of point 11: each gap has a line, and the reader knows the file.
