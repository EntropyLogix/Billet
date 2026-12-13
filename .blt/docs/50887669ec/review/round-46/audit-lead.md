# Audit: B129, round 46 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD b7bb02dd7f04
diff 324443644221 untracked d4f3b2724067)`. The only file in the worktree
changed after the round 45 decision (18:26) is
`tests/golden/loop/session/git-failure-after-start/recipe.json` (my run:
`find . -newermt "2026-12-13 18:27"`, `target/` left out). Its
`expected.json`, the normalizer and the Rust and shell sources did not
change.

## Findings

None.

## Verified claims

- Round 45 D1 (macOS `session/git-failure-after-start`): done.
  - The means: `recipe.json:4` has `"skip_shell_macos": true`.
    `tests/loop_golden.rs:1028-1044` (read): on macOS the flag removes only
    the shell mode; `ported: true` with `cfg!(unix)` still adds the
    hand-off mode, so the Rust side runs there and checks the Linux
    bytes. On Linux and Windows the flag changes nothing. The flag is an
    existing harness means (`tests/loop_golden/recipe.rs:20, 942`; used
    already by 3 other cases) and is the G4 "listed set" of 1.5.0 shell
    differences on macOS (`architecture.md`:178-179); round 45 D1 named
    it.
  - Done when (navigator runs on billet-mac after the handoff, same
    code): `tmp/remote/billet-mac-20261213-195236.log` and `-201445.log`:
    cli 467 ok, `loop_golden` 28 ok; `-194809.log`: cli red only in
    `loop_closer_conflict_handles_two_stops_in_one_rebase`
    (tests/cli.rs:16906, B160 flake, also red on `main`, note
    2026-12-13 08:02:28), goldens not run; `-203313.log`: `loop_golden`
    28 ok. Goldens on macOS: 3 of 3 green. Windows:
    `billet-win-20261213-194809.log` cli 75 ok, `loop_golden` 20 ok.
  - Part of the cause, checked in the round 45 log
    (`billet-mac-20261213-182119.log`:596-599): the failure is in the
    shell call 0 at `normalize[2]`, and its `Log:` line points into the
    case's `xdg/state/...` folder, so `Log:` is not the cause (as the
    handoff says).
- Gates, my runs on this fingerprint: `cargo fmt --check` 0,
  `git diff --check` 0, `cargo clippy --locked --all-targets -- -D
  warnings` 0, Windows Clippy (`--target x86_64-pc-windows-msvc`) 0,
  `cargo test --locked` 577 passed (13 + 45 + 31 + 488), `cargo +1.89
  test --locked` 577 passed, `cargo test --locked --test cli` with no
  `blt` on `PATH` 488 passed.
- Contract notes: the handoff says "No contract change"; the header names
  no `Contract notes:` IDs. Nothing to check.
- Mutants: none. The change is test configuration (a recipe flag); no
  product code changed in this round. The flag's effect is checked by the
  code read above and the macOS runs.
- Q3: no stage 13a work, no commit, push, CI run or install from the
  branch (handoff; `git status` shows HEAD `b7bb02d` and only stage 13
  files).

## Not verified

- The handoff's cause: on macOS the 1.5.0 `mktemp -d` (v1.5.0
  `loop/bin/loop`:8049) gives `/var/folders/.../T/tmp.*` also with
  `TMPDIR` set, so the `tmp=<tmp>/` rule finds no anchor. No log of that
  probe is in `tmp/remote/`, and the round 45 failure output does not
  print the `info` file. To confirm: on billet-mac, `TMPDIR=<dir> mktemp
  -d` prints a path outside `<dir>`. The fix does not depend on it: on
  macOS the shell side of this case is skipped whatever it writes, and
  the Rust side is checked byte for byte.
