# Audit: B150, round 02 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 09bcbbb8a19d74e8070fb816ed1cfda84491176a diff a8c5f03ef49d untracked e69de29bb2d1). Worktree `/config/workspace/Billet-b150`: `git diff HEAD` shows `loop/bin/loop` (6 regexes, same as round 01) and `tests/cli.rs` (guard scanner, guard test, two new closer tests and their helper).

## Findings

### lead-1 (P3) Four rewritten regexes can change meaning and no test fails

- Where: `loop/bin/loop:2339`, `:2350`, `:2354`, `:2361`; tests `loop_closer*` in `tests/cli.rs`.
- Problem: D2 guards only `:2327` (M3) and `:2338` (M2). The same mutant on the other four rewritten lines (`\/[^\/]*$` to `\/.*$`: a path is cut straight to its first part) passes all closer tests. The code as handed over is right (each line changes only `/` to `\/` in a bracket; read of the diff, and mawk probe in round 01). The gap is in the tests from B116, as in round-01 lead-2.
- Reproduce: in a copy, change one line, run `cargo test --locked -q --test cli loop_closer_conflict` (line 2339: `23 passed; 0 failed`) or `--test cli loop_closer` (lines 2350, 2354, 2361: `86 passed; 0 failed` each).
- Expected: a closer test fails for each of these mutants, if the person puts it in scope. Not a contract point: scope question for the person.

### lead-2 (P3) The guard scanner does not see a regex after `=`, `==`, `+` or `return`

- Where: `tests/cli.rs` `awk_slash_in_bracket`, the list `"(,~!{;&|'?:"`.
- Problem: in awk a regex literal can also follow `=`, `==`, `<`, `>`, `+`, `-`, `*`, `%`, `^` and `return`. The scanner gives no line for `    x = /[^/]/`, `    if (a == /[^/]/) y = 1`, `    return /[^/]/`, `    x = a + /[^/]/`. The forms named in round-01 D1 are all found. A probe that adds `=<>+-*%^` and `return` to the list finds these samples, but also gives a false line in the real script: `loop/bin/loop:5674` (shell `"${RECEIVE_WORK%/*}/blt-loop-pr-..."*/pr`). Today the script has no awk regex in these places (the guard and the round-01 grep are clean).
- Reproduce: temporary test in a copy that calls `awk_slash_in_bracket` on the four lines above: each gives `[]`.
- Expected: per contract, a test fails for every `/` in a bracket of an awk regex. Advice: accept as a known limit of a line scanner (no full awk parser; the wider list gives false lines), with no change.

## Verified claims

- Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked`: lib 13 passed, `cli` 404 passed, 0 failed (Linux, mawk).
- D1: `loop_script_awk_regexes_keep_slash_out_of_brackets` (`tests/cli.rs`, after `awk_slash_in_bracket`) asserts `vec![1]` for `    x ~ /[[:space:]/]/`, `    x ~ /[]/]/`, `    x ~ /[^]/]/`, `    y = c ? /[^/]/ : 0`, `    y = c ? 0 : /[^/]/`; empty for the escaped forms; empty for `loop/bin/loop`. Read and passed in the full run. Own probe: `/[a-z/]/`, `/[\]/]/`, `/[[:alpha:][:digit:]/]/`, `/a\/[^/]/`, a line-start pattern and `awk '/[^/]/'` give `[1]`; `n = a / 2; m = b / 3` gives `[]`.
- D2a: `loop_closer_conflict_keeps_ignored_path_two_levels_above_an_upstream_file` asserts through `assert_closer_keeps_ignored_path` that `close --rebase` refuses with `Ignored path at risk: a/b`, keeps the ignored bytes and the git state. Passes on the real script.
- D2b: `loop_closer_conflict_keeps_ignored_path_with_two_tildes`, upstream `a/b~c` and `a/b`, ignored `a/b~c~d`; same asserts. Passes on the real script.
- Mutants (in a copy in a temporary directory, the worktree not changed):
  - M3 (`:2327` `\/[^\/]*$` to `\/.*$`): `..._two_levels_above_an_upstream_file` fails; `22 passed; 1 failed`. Caught.
  - M2 (`:2338` `~[^\/~]*$` to `~[^\/]*$`): `..._with_two_tildes` fails; `22 passed; 1 failed`. Caught.
  - M4 to M7 (`:2339`, `:2350`, `:2354`, `:2361`, same change as M3): not caught; see lead-1.
- No mutant for "no other awk regex has `/` in a bracket": checked by the guard test on the real script and by the round-01 grep; the code did not change in this round.
- Contract notes: the `blt-loop` header has no `Contract notes:` line, and the handoff says "None"; nothing missing.
- Round-01 decision: D1 done (samples above); D2 done (M2, M3 caught; mutant runs in the handoff). The rejected CI points stay as the person decided.

## Not verified

- The 9 `loop_closer_conflict_*` tests on macOS CI, and CI on main green on all three systems: no macOS awk here. Confirmed only by a CI run after the push of main (person's rule from round 01).
