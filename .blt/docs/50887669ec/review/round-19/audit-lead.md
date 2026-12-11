# Audit: B129, round 19 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129` gave `Code: matches the handoff (HEAD 486d107e7f0bad61066f08d2a69b51f09ede9a3e
diff e76c04eea0ec untracked 37468e0c4fb3)`. Worktree
`/config/workspace/Billet-b129`, branch `b129-port-blt-loop-to-rust`.
`git log -1` is `486d107` (stage 3). The diff of this round is stage 4
with its fixes: `loop/bin/loop`, `src/loop/config.rs`, `src/loop/json.rs`,
`src/loop/main.rs`, `src/loop/navigate.rs`, `src/loop/text.rs`,
`tests/loop_golden.rs`, `tests/loop_golden/recipe.rs`, and the new
`tests/golden/loop/config/**` and `tests/golden/loop/invoke/**`.

Audit side effect: my record run in a scratch clone used a test
program whose cargo build data was copied from the worktree, so it wrote
76 `expected.json` files in the worktree's `tests/golden` with the same
bytes (only the file times changed). `diff -r` against the clone's copy
gave no difference, and `blt-loop fingerprint` in the worktree still
gives `HEAD 486d107… diff e76c04eea0ec untracked 37468e0c4fb3`. After a
rebuild, the clone's test program used only the clone.

## Findings

### lead-1 (P2) Navigator with HOME unset: other output than 1.5.0

- Kind: rare system
- Where: `src/loop/navigate.rs:218` (`home()` gives an empty value when
  `HOME` is unset), `src/loop/navigate.rs:549` (`show`: with an empty
  home every absolute path becomes `~/...`), `src/loop/navigate.rs:1120`
  (`place` with no loop file path). This round changed `navigate.rs` for
  the same case (no loop file path), with no golden for it.
- Problem: in 1.5.0 (`set -u`) an unset `HOME` makes the shown path
  empty. Rust shows the path as if `HOME` were `/`, and `place` gives
  another refusal. This is not one of E1-E6. (With `HOME` set to an empty
  value both give the same bytes.)
- Reproduce (probe: a new repository with `git init` and `blt init`;
  1.5.0 is `git archive v1.5.0 loop`, Rust is the worktree script with
  `BLT_LOOP_RUST`; each command in its own copy of the repository;
  `env -u HOME -u XDG_CONFIG_HOME`, also `-u HOME XDG_CONFIG_HOME=`):
  - `navigate`: 1.5.0 stdout `Notes:  (default) does not exist`; Rust
    `Notes: ~/tmp/…/r2/.navigator (default) does not exist`.
  - `navigate make`: 1.5.0 `Notes: made `; Rust
    `Notes: made ~/tmp/…/.navigator` (both make the same files).
  - `navigate topic x`, `open x hi`, `show x`, `use general`,
    `chapter c sum`: 1.5.0 stderr
    `blt-loop: the notes directory  does not exist.`; Rust
    `… directory ~/tmp/…/.navigator does not exist.`.
  - `navigate place /`: 1.5.0 `blt-loop: the file  was not made by
    blt-loop.` and `Next: blt-loop navigate place DIR`; Rust
    `blt-loop: cannot read the loop file path.`.
  - `navigate place notes`: 1.5.0 fails in `mv` (`mv: cannot overwrite
    directory '' with non-directory`, then `blt-loop: cannot write `);
    Rust `blt-loop: cannot read the loop file path.`.
  - Exit codes are the same (0 or 2).
- Expected: with `HOME` unset, every navigator command gives the 1.5.0
  stdout, exit code and files, and the 1.5.0 stderr without the shell
  error lines (E1). Where 1.5.0 fails in a system tool (`place DIR` with
  no loop file path), a real error in the 1.5.0 form (E3) is allowed.
  Written goldens (G3), with the reason in the handoff, cover `navigate`,
  `navigate make`, one notes command and both `place` forms.

## Verified claims

- Gates (worktree, quiet output, all exit 0): `cargo fmt --check`;
  `cargo clippy --locked --all-targets -q -- -D warnings`;
  `cargo test --locked -q` (13 + 23 + 440 + 19); `cargo +1.89 test
  --locked -q` (same); `cargo clippy --locked --target
  x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -q -- -D
  warnings`. CLI tests set `BLT_LOOP_RUST` (G7), so they ran with the
  hand-off on.
- G2: `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden
  loop_goldens -- --exact` passed; the recorded bytes are the same as the
  files of the handoff (see Code state). Cases: 18 `recorded`, 2
  `written` (`config/unix-unset-home`, `invoke/unix-unset-home`), with
  their reason in the handoff (shell `HOME: parameter not set` lines).
- Round 18 D1 (JSON like `jq`): `src/loop/json.rs:97` tries the strict
  parse, then the repaired bytes. Probes (`invoke`, `config --show`, 1.5.0
  against Rust, about 50 files): bytes FF, FE, C0 80, ED A0 80,
  F4 90 80 80, cut sequences, F8 sequences, bad bytes in keys, profile
  names, `default`, model, nested arrays; `\udc00`, `\uDC00`,
  `\udfff\udc00`, `\ud800`, `\ud800A`, `\ud800\ud800`,
  `\udc00\ud800`, valid pairs, `\\udc00`; bad bytes with raw tab, line
  break, NUL, DEL, BOM, trailing text, two objects, bad bytes outside
  strings; `.blt/config.json` with bad bytes in other keys, `prefix`,
  `loop`, `loop.mode`, `\udc00` in `mode`: same stdout, stderr, exit code
  in every case. Goldens: `invoke/json-encoding` (byte FF),
  `config/json-encoding` (FE, `\udc00`, `\ud800`, pair, literal escape,
  bad three-byte sequence, `.blt/config.json` with FF): read in the
  recipes.
- Round 18 D2 (unset `HOME`): `config`, `config --show`, `invoke` with
  `-u HOME` and `XDG_CONFIG_HOME` set (with and without
  `CLAUDE_CONFIG_DIR`), `-u HOME -u XDG_CONFIG_HOME`, `-u HOME
  XDG_CONFIG_HOME=`, `HOME=` with `XDG_CONFIG_HOME` set and unset: same
  stdout and exit code as 1.5.0; stderr differs only in the shell
  `HOME: parameter not set` lines (E1). `unset_env` is applied after the
  call setup (`tests/loop_golden.rs:556`) and the call runs with
  `env_clear` (`tests/loop_golden.rs:398`).
- Round 18 D3: `config/unix-program-path-line-break` (entry `loop\n`,
  shell replay skipped on macOS only, as `renamed/unix-path-line-break`)
  and `invoke/unix-blt-dir-line-break` (`BLT_DIR` ends in a line break):
  recorded; expected stdout has the `sh -c 'blt_loop_line=…' sh` form.
- Hand-off: `loop/bin/loop:11286` no longer lists `config`, `invoke`;
  `src/loop/main.rs:190`; `tests/loop_golden.rs:992` checks both reach
  the stub and that `session` still runs in the shell.
- E1: `tests/loop_golden.rs:1049`. E5: `tests/loop_golden.rs:1096` is
  `cfg(windows)`; it compiles (Windows Clippy), not run.
- Mutants (scratch clone, `cargo test --locked -q --test loop_golden`,
  after a rebuild so the test runs the clone's binary):

  | Mutant | Point | Result |
  | --- | --- | --- |
  | MA | `stream` keeps the strict parse only | caught: config/json-encoding, invoke/json-encoding |
  | MB | lone high surrogate becomes U+FFFD | caught: config/json-encoding |
  | MH | pair check dropped (high surrogate kept alone) | caught: config/json-encoding |
  | MF | bad sequence counted per byte (width 1) | caught: config/json-encoding |
  | MC | loop file path from an unset `HOME` as empty | caught: config/unix-unset-home, invoke/unix-unset-home |
  | MD | skill paths from an unset `HOME` as empty | caught: config/unix-unset-home |
  | ME | M17 of round 18 (`if !newline` made `if true`) | caught: config/unix-program-path-line-break, invoke/unix-blt-dir-line-break |
  | MI | navigator uses the project folder when there is no loop path | not caught; a probe shows no change in output or files for `navigate`, `make`, `place notes`, so I count it as an equal mutant, not a finding (lead-1 covers the missing goldens) |

  An off-by-one probe (`0xdfff` made `0xdffe` in the pair check,
  `src/loop/json.rs:65`) is not caught; it is not a likely mistake (the
  same Unicode range as line 59), so it is no finding.
- Points with no mutant: role and template text (no change: `git diff
  --stat` has no `loop/roles` or `loop/templates`); `unset_env` recipe
  key (test code, checked by MC and MD).
- Previous decision (round 18): D1, D2, D3 done as above. Stage 5 did not
  start (diff read).
- No comments added in code (diff read).
- The `blt-loop` header printed no `Contract notes:` IDs, so no finding
  for missing contract notes.
- Q3/QB: this is a fix round of stage 4; diff since `486d107`.

## Not verified

- macOS and Windows runs of the new goldens and of
  `invoke_prefers_appdata_over_xdg_config_home`: no such machine; night
  mode has no CI run. The CI check by hand would confirm them.
- Other `jq` versions (1.6) for the D1 cases: only `jq-1.7` is here.
