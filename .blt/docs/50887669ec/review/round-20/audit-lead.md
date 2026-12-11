# Audit: B129, round 20 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B129` gave `Code: matches the handoff (HEAD 486d107e7f0bad61066f08d2a69b51f09ede9a3e
diff b306bb394022 untracked 9f3a03eccb06)`. Worktree
`/config/workspace/Billet-b129`, branch `b129-port-blt-loop-to-rust`.
`git status --short` shows the stage 4 files of round 19 and the new
`tests/golden/loop/navigate/unix-unset-home/`; no stage 5 files. The diff
of this round (read against `486d107`) is in `src/loop/navigate.rs`:
`home()` gives `Option` (`:218`), `show` gives an empty path with no
`HOME` (`:548`), `path_of` gives an empty path for `~` and `~/...` with
no `HOME` (`:572`), `place` with no loop file path checks the target,
then refuses with `cannot write ` (`:1123`), and `navigate()` takes no
settings when there is no loop file path (`:1993`).

## Findings

None.

## Verified claims

- Gates (worktree, quiet output, all exit 0): `cargo fmt --check`;
  `cargo clippy --locked --all-targets -q -- -D warnings`;
  `cargo test --locked -q` (13 + 23 + 440 + 19 = 495, as the handoff
  says); `cargo +1.89 test --locked -q` (same); `cargo clippy --locked
  --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -q
  -- -D warnings`. The CLI tests and goldens run with the hand-off on
  (G7, `tests/loop_golden.rs:402`).
- Round 19 D1, golden: `navigate/unix-unset-home` is `written`,
  `unix_only`, `ported`; all five calls unset `HOME` and
  `XDG_CONFIG_HOME`. Calls: `navigate` (stdout `Notes:  (default) does
  not exist`), `topic x` (`the notes directory  does not exist.` and its
  `Next:`), `place /` (`the file  was not made by blt-loop.` and `Next:
  blt-loop navigate place DIR`), `place notes` (`cannot write `, exit 2,
  no files), `make` (`Notes: made `, `Not committed: index.md, open.md`,
  the four notes entries). I read `expected.json`. The reason for
  `written` is in the handoff (shell `HOME: parameter not set` lines).
- Round 19 D1, probe (1.5.0 from `git archive v1.5.0 loop` against the
  worktree script with `BLT_LOOP_RUST`; each command in its own new
  repository with `git init` and `blt init`; stdout, stderr without shell
  and system tool lines, exit code, and all files of the repository and
  of `XDG_CONFIG_HOME` compared):
  - `HOME` and `XDG_CONFIG_HOME` unset, with no notes and after
    `navigate make`: `navigate`, `make`, `topic`, `open`, `show`, `use`,
    `chapter`, `decide`, `done`, `move`, `place /`, `place notes`,
    `place ~/n`, `place ~`: same in all.
  - Four forms of the environment (`HOME` unset with `XDG_CONFIG_HOME`
    unset, set, or empty; `HOME` empty with `XDG_CONFIG_HOME` unset or
    set), each with `navigate`, `make`, `topic x`, `place ~`, `place /`,
    `place ../abs`, `.blt/config.json` with `loop.navigator` `~/n` and
    `n`, and a loop file with `navigator.<root>.dir` `~/n`: same stdout,
    stderr and exit code in all; the loop file has the same bytes after
    the folder name of the side is made equal.
  - Differences seen, all allowed: the 1.5.0 lines `HOME: parameter not
    set`, `mv: cannot overwrite directory ''…` and `mkdir: cannot create
    directory '/.config'…` (E1). When `place DIR` cannot save the loop
    file path, 1.5.0 leaves `index.md`, `open.md` and `topics/` in DIR;
    Rust leaves nothing (E3: navigator writes are all or nothing; the
    handoff names this).
- Round 19 D1, `HOME=""` stays as before: covered by the probes above
  (same bytes as 1.5.0).
- Mutants (scratch copy without `.git` and with its own target folder,
  `cargo test --locked -q --test loop_golden loop_goldens -- --exact`;
  the copy without a mutant passes):

  | Mutant | Point | Result |
  | --- | --- | --- |
  | M1 | `home()` takes an unset `HOME` as empty (`.or_else(\|\| Some(Vec::new()))`) | caught: `navigate/unix-unset-home [rust] call 0` |
  | M2 | `place` with no loop file path skips the target check (`self.layout(true)?` dropped) | caught: `navigate/unix-unset-home [rust] call 2` |
  | M3 | `show` uses an empty home when `HOME` is unset | caught: `navigate/unix-unset-home [rust] call 0` |

- Points with no mutant: `path_of` for `~` and `~/...` with no `HOME`,
  and `navigate()` with no loop file path: checked by the probes
  (`place ~`, `place ~/n`, loop file and project config with `~/n`).
- Previous decision (round 19): D1 done as above. Q3: no stage 5 work
  (`git status`, diff read).
- No comments added in code (diff read).
- The `blt-loop` header printed no `Contract notes:` IDs, so there is no
  finding for missing contract notes.
- Stage 4 as a whole: round 18 D1-D3 were checked in round 19 and their
  goldens and tests still pass in this round's gates.

## Not verified

- macOS and Windows runs of the stage 4 goldens: no such machine; night
  mode (note of 2026-12-10 21:13:50) has no CI run. The CI check by hand
  would confirm them. `navigate/unix-unset-home` is `unix_only`.
