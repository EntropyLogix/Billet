# Audit: B150, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD b2703a0ff0872cf118971b4266d730d5cffb7cb2 diff e7b7d850f54c untracked e69de29bb2d1). Worktree `/config/workspace/Billet-b150`: changed `loop/bin/loop` (6 lines) and `tests/cli.rs` (new `awk_slash_in_bracket` and one test).

## Findings

### lead-1 (P3) The guard test misses some forms of `/` inside a bracket expression

- Where: `tests/cli.rs` `awk_slash_in_bracket` (after line 7627).
- Problem: the scanner sets "open" at every `[` and "closed" at every `]`, and starts a regex only after one of `(,~!{;&|'`. So it does not see a `/` in a bracket that has a class before it (`[[:space:]/]`), a bracket that starts with `]` (`[]/]`, `[^]/]`), or a regex after `?` or `:`. The old awk lexer ends the regex at the first unescaped `/` in all these forms, so they break on macOS the same way.
- Reproduce: in a copy, call `awk_slash_in_bracket` on each line: `    x ~ /[[:space:]/]/`, `    x ~ /[]/]/`, `    x ~ /[^]/]/`, `    y = c ? /[^/]/ : 0`. Each gives `[]`. (Probe: temporary test in `tmp/audit-lead-b150.CSNU`; `x ~ /a[/]/`, `x !~ /[^/]/` and `/[^/]x/ {` at line start give `[1]`.)
- Expected: each of these lines is found (line 1). Contract "Done when": a test fails when an awk regex in `loop/bin/loop` has a `/` inside a bracket expression.

### lead-2 (P3) Closer tests do not catch a change of meaning in the changed regexes

- Where: `loop/bin/loop:2327`, `loop/bin/loop:2338`; tests `loop_closer_conflict_*` in `tests/cli.rs`.
- Problem: the issue rewrote 6 regexes of the closer check. Two mutants that change what they cut pass all 21 `loop_closer_conflict` tests:
  - M2: `2338` `~[^\/~]*$` to `~[^\/]*$` (a name with two `~` skips the middle name).
  - M3: `2327` `\/[^\/]*$` to `\/.*$` (a path cuts straight to its first part, so `a/b` is not checked for `a/b/c`).
  The code as handed over is right (read of the diff: each change is only `/` to `\/` in a bracket; mawk probe below). The gap is in the tests from B116, but a wrong rewrite of these exact lines, on any system, is not caught.
- Reproduce: in a copy, make the change, run `cargo test --locked -q --test cli loop_closer_conflict`: `21 passed; 0 failed` for each mutant.
- Expected: a `loop_closer_conflict_*` test fails for M2 and for M3 (an ignored path two levels down, and a conflict name with two `~`). Not a contract point: scope question for the person.

## Verified claims

- Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` 13 + 402 passed, 0 failed (includes the `loop_closer_conflict_*` tests on Linux, mawk 1.3.4).
- No other awk regex in `loop/bin/loop` has a `/` in a bracket: own `grep -nE '\[\^?[^] "]*/'` over the script; the only hits outside lines 2327-2361 are shell `case` patterns (149, 3265, 4301) and one jq `test("^[/~]")` (927), which are not awk.
- Same meaning after the change (mawk): `sub(/\/[^\/]*$/, ...)` on `a/b/c` gives `a/b`, `a`, the same as the old `[^/]`; `sub(/~[^\/~]*$/, ...)` on `a/b~c~d` gives `a/b~c`, `a/b`.
- Guard test on the old script: with `main:loop/bin/loop` in a copy, `loop_script_awk_regexes_keep_slash_out_of_brackets` fails with `left: [2327, 2338, 2339, 2350, 2354, 2361]`.
- Mutants:
  - M1 (point: the test fails on a `/` in a bracket): line 2354 back to `[^/]`; the guard test fails with `left: [2354]`. Caught.
  - M2, M3 (point: the check keeps its meaning): not caught; see lead-2.
- No mutant for "no other awk regex has `/` in a bracket": checked by grep and by M1.
- Contract notes: the handoff says "None", and the issue has no `Contract notes:` line; nothing missing.

## Not verified

- The 9 `loop_closer_conflict_*` tests on macOS CI, and CI on main green on all three systems: no macOS awk here (`awk`, `nawk` are mawk; no onetrue awk, no yacc to build one). The claim that the macOS lexer keeps `\/` as an escaped `/` is from reading, not a run. Confirmed only by a CI run after the push of main.
