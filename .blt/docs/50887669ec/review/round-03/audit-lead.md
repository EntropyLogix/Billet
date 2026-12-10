# Audit: B129, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff 00b58350a1e6 untracked d62e148b6d21)`; `blt-loop fingerprint` in the worktree after the audit prints the same line. Stage 1, read as the diff since the stage 0 commit `83fccf3`: `Cargo.toml`, `loop/bin/loop` (hand-off lines 11285-11292), `tests/cli.rs`, `tests/loop_golden.rs`, `tests/loop_golden/recipe.rs`, new `src/loop/{main,text,version,fingerprint}.rs`, 13 new golden cases. Probes and mutants ran in a copy in the scratch folder (clone of the worktree plus its diff and new files), not in the worktree.

## Findings

### lead-1 (P2) The Rust version warning has no test of the reinstall command forms

- Kind: normal use
- Where: `src/loop/version.rs:116-150` (`installer`, `reinstall`); Done when 8; A5, E6.
- Problem: on Unix every golden runs the shell's own warning (A8: the shell warns, then `exec`), so the Rust `warn` is only run by `rust_flow_uses_embedded_readme_and_builtin_version`, and the Windows run of `usage/version-warning` has `SOURCE` naming a missing file. Both check only the URL form. No test runs the Rust warning with an installer that exists. Mutants in the copy, each with `cargo test --test loop_golden`, `--bin blt-loop` and `--test cli -- loop_renamed loop_shows_people`, all passing (survived):
  - M1: no `sh ` before a not executable installer (`version.rs:144`);
  - M2: no `~/` form under `HOME` (`version.rs:136`);
  - M4: `SOURCE` not read, always `install.sh` of the skill folder (`version.rs:119`).
  The code is right today: a probe put the Rust binary and the 1.5.0 script in the same skill folder (blt 1.6.0, skill 1.5.0) and got the same warning line for an executable `install.sh` (`~/'my skills/blt-loop/install.sh'`), a not executable one (`sh ~/...`), a `SOURCE` outside `HOME` with a quote and two end line breaks, an unreadable `SOURCE` (URL), and no `HOME`.
- Reproduce: make one of M1, M2, M4 in a copy; run the tests above; all pass.
- Expected: a test that runs the Rust binary directly (not through the shell) checks the exact warning for the `~/` form, the `sh` form and a `SOURCE` installer; each mutant above fails it.

### lead-2 (P3) Native-only paths of the Rust core are not run on Unix

- Kind: normal use
- Where: `src/loop/version.rs:163`, `src/loop/main.rs:84`, `src/loop/main.rs:163-164`.
- Problem: on Unix the goldens run only through the hand-off, so code used only by a direct run is not tested there. Mutants that survived the same tests as lead-1:
  - M3: a failed `blt --version` (exit 1) still gives the warning;
  - M12: `BLT_LOOP_INTERNAL=1` does not stop the warning in a direct run;
  - M13: `current_exe` not resolved (A4: "the resolved real path of the running binary"), so a call through a link such as `~/.local/bin/blt-loop` prints the link, not the skill's `bin/loop`, in the `Next:` of an old name.
  M3 and M12 would fail only the Windows run of `usage/version-silent` and `usage/internal` (not run here); M13 fails no test on any system. A probe shows the code is right today: `blt-loop nav open 'a b'` through a link on `PATH` prints `env -u BLT_DIR <dir>/skills/blt-loop/bin/loop navigate open 'a b'` from the Rust binary and from the 1.5.0 script.
- Reproduce: make M3, M12 or M13 in a copy; run the tests above on Linux; all pass.
- Expected: Unix tests that run the Rust binary directly (as `rust_flow_uses_embedded_readme_and_builtin_version` does) for these three points; each mutant fails one.

### lead-3 (P2) `fingerprint` in a repository whose folder name ends in a line break differs from 1.5.0

- Kind: rare system
- Where: `src/loop/fingerprint.rs:54-70`; allowed differences E1-E6 of `architecture.md`.
- Problem: 1.5.0 takes the top folder with `$(git rev-parse --show-toplevel)`, which drops the end line break, so `cd` fails: stderr `.../loop: 885: cd: can't cd to .../nl`, exit 2. The Rust code keeps the real path and prints a fingerprint, exit 0. The Rust result is the better one and follows the real path rule of B147, but E4 allows only B147 and B153, and says paths with an end line break give the Linux 1.5.0 output. No golden covers this case. This is a contract point for the person.
- Reproduce: `git init "$T/nl<line break>"`, commit a file, run `blt-loop fingerprint` in it with the 1.5.0 script and with the Rust binary (`BLT_LOOP_INTERNAL=1`).
- Expected: the person decides. Advice: keep the Rust result, add it to E4 (`architecture.md`, and the contract if needed), and add a `written` golden with its reason in the handoff (G3). Else the Rust code gives the 1.5.0 refusal.

### lead-4 (P3) One `tests/cli.rs` test of a ported command runs without the hand-off

- Kind: normal use
- Where: `tests/cli.rs:19745` (`loop_shows_people_only_the_usage_forms`).
- Problem: the test runs `Command::new(loop_script())` with no `BLT_LOOP_RUST`, so it checks the shell's usage text, not the Rust one. Done when 4 says all tests in `tests/cli.rs` pass with the hand-off on. All other loop tests use `loop_command_at` (`tests/cli.rs:7774`), which sets it. The goldens `usage/*` do check the Rust usage bytes, so no behavior is open today.
- Reproduce: `grep -n 'Command::new(loop_script())' tests/cli.rs`.
- Expected: this test runs with the hand-off on, like the others.

## Verified claims

- Gates in the worktree: `cargo fmt --check` 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` 0; `cargo test --locked --quiet` 0 (430 CLI, 13 golden harness, 1 `blt-loop` unit, lib tests); `cargo +1.89 test --locked --quiet` 0; `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` 0; `git diff --check` 0.
- D1 of round 02 (stage 1 scope): `Cargo.toml` has `[[bin]] blt-loop` and `include` of the loop texts; the shell hands off only the commands outside its list (`loop/bin/loop:11285-11292`); the CLI harness sets `BLT_LOOP_RUST` (`tests/cli.rs:7774`, with lead-4); no shell command body was removed (diff of `loop/bin/loop` is 9 added lines).
- Done when 1 (repeated, the handoff did not repeat it): in the copy `cargo package --locked --offline --allow-dirty` packaged and verified (32 `loop/` files in the crate); `cargo install --path . --locked --offline --root <temp>` installed `blt` (`blt 1.5.0`) and `blt-loop` (prints usage).
- A2: the first line of each of the 30 files in `loop/roles` and `loop/templates` is in `target/debug/blt-loop` (`grep -aF`). E2: `rust_flow_uses_embedded_readme_and_builtin_version` runs `flow` with no README next to the binary.
- A3: `src/loop` runs only `git` and `blt`, from `PATH`; `fingerprint/unix-missing-git` checks the refusal with an empty tool path.
- G2: `BLT_LOOP_GOLDEN=record ... loop_goldens` in the copy (tag `v1.5.0` present) gave the same bytes for all of `tests/golden` (`diff -r`). No `written` case.
- E6 (round 02 "Not verified"): `usage/version-warning` makes only the skill version a token; the native test sets `VERSION` 0.0.0 and checks the built-in version. The shell and hand-off runs use the shell's warning. See lead-1 and lead-2 for what this leaves untested.
- B153 (Contract notes, done): mutant M5 (the Rust side ignores `BLT_LOOP_SCRIPT_ARG0` and prints the shell's `SELF`) fails `loop_renamed_command_next_quotes_script_and_args` with the `readlink -n` shim on Linux. macOS run: not verified (below).
- Contract notes B105, B138, B115, B147: not done, with the stage of each (2, 13, 3, 2). That is the plan of `## Steps`; no finding. The header lists no `Contract notes:` IDs.
- Mutants (copy, tests as in lead-1). Caught: M5 (above); M6 no `(blt_loop_line=...` wrapper; M7 empty `BLT_DIR` taken as unset; M8 no `.blt` exclude in `ls-files`; M9 wrong empty tree for an unborn `HEAD`; M10 leading blank lines of `flow` kept; M11 no usage on stderr for an unknown name; M14 `flow` with one extra argument allowed; a sanity mutant of the old-name message. Survived: M1, M2, M4 (lead-1); M3, M12, M13 (lead-2). Version order (`newer`) has a unit test with the awk cases; no extra mutant, a probe below matched.
- Probes, Rust binary against the 1.5.0 script (`git archive v1.5.0 loop`):
  - files missing, unreadable, not made by the tool, empty: unreadable and missing `SOURCE`, missing installer, no README (E2), unreadable untracked file in `fingerprint` (same line, same git error): same result;
  - a tool failing in the middle: a `git` stub failing on `diff`, `ls-files`, `rev-parse`: same output and exit. Failing on `hash-object`: same result line; Rust prints 8 git error lines, 1.5.0 printed 3, because in 1.5.0 the failed last `hash-object` closes the pipe and stops the loop (the count depends on timing). No finding;
  - parallel work: not used here, because stage 1 commands write nothing and read no registry;
  - the repository: a submodule (from the parent and from inside it), untracked names with a line break, a tab, a leading space and non-ASCII, a path of 30 folders: same line. A top folder name with an end line break: lead-3;
  - the system: other OS and case-insensitive file systems: not used here, no macOS or Windows (below); old names through a link on `PATH` (lead-2 probe): same;
  - a run started again or stopped: not used here, because stage 1 commands write no files and keep no state.
- AGENTS.md: no comments in `src/loop` or in the added test lines.

## Not verified

- macOS and Windows runs of the goldens and of the B153 case (only a Windows compile check here). Confirm with the person's CI.
- The Windows run of `renamed/actions` (path form `O'Brien loop.exe` after the normalizer) and of `usage/version-silent`, `usage/internal`: they would show M3 and M12 there. Confirm with CI.
