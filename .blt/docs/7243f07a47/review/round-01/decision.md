# Decision: B150, round 01

## Verdict

changes needed

## Changes

### D1 (P3) The guard test finds every form of `/` inside a bracket expression (lead-1)

- Change: `awk_slash_in_bracket` also finds a `/` in a bracket that has a class before it (`[[:space:]/]`), in a bracket that starts with `]` or `^]` (`[]/]`, `[^]/]`), and in a regex after `?` or `:`. The test asserts these samples.
- Where: `tests/cli.rs`, `awk_slash_in_bracket` and `loop_script_awk_regexes_keep_slash_out_of_brackets`.
- Done when: the test asserts line 1 is found for `    x ~ /[[:space:]/]/`, `    x ~ /[]/]/`, `    x ~ /[^]/]/` and `    y = c ? /[^/]/ : 0`; the real script is still clean; the gates pass.

### D2 (P3) Closer conflict tests catch a change of meaning in the rewritten regexes (lead-2)

- Change: add `loop_closer_conflict_*` tests for (a) an ignored path two levels down (`a/b` must be checked for `a/b/c`) and (b) a conflict name with two `~` (`a/b~c~d` must give `a/b~c` and `a/b`).
- Where: `tests/cli.rs`, next to the other `loop_closer_conflict_*` tests. No change in `loop/bin/loop`.
- Done when: test (a) fails with mutant M3 (`loop/bin/loop:2327` `\/[^\/]*$` to `\/.*$`); test (b) fails with mutant M2 (`loop/bin/loop:2338` `~[^\/~]*$` to `~[^\/]*$`); both pass on the real script; the handoff gives these mutant runs; the gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| "Done when": 9 tests on macOS CI; CI on main green on three systems | Not a change for this round: can be checked only after main is pushed. The person decided: keep them in the contract; the closer may close after the other points pass; the person checks CI after the push and reopens if it is red. |

## Decided by the person

- lead-2: yes, D2 in this round (answer in `.blt/docs/7243f07a47/questions/02-lead.md`).
- CI points of "Done when": keep them; the closer may close after the other points pass; the person checks CI after the push and reopens B150 if it is red.
- No contract point changed; the description stays as it is.

## Sources

- Reports used: `audit-lead.md` (the only report of round 01).
- `handoff.md`, contract `blt show B150` (Hash 1df70eb9b31ab710).
