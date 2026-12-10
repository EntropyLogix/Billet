# Audit: B129, round 05 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff 3b75b0bfd54d untracked ba3f16887ccc)`. Read the stage 1 diff from the stage 0 commit `83fccf3`, with the new files. Probes and mutants ran in new scratch folders, not on project files. `git status --short` after cleanup showed no worktree change. Nothing was installed from the branch.

## Findings

### lead-1 (P1) The CI check cannot choose a binary

- Kind: normal use
- Where: `Cargo.toml:31`, `.github/workflows/ci.yml:27`.
- Problem: Adding `blt-loop` makes `cargo run` need a binary name. The existing CI step stops before it runs `blt check`.
- Reproduce: Run `cargo run --locked -- check` in the worktree. It exits 101: ``error: `cargo run` could not determine which binary to run.`` It lists `blt, blt-loop`.
- Expected: The unchanged command selects `blt` and runs the registry check.

### lead-2 (P1) The hand-off checks one file but can run a different one

- Kind: normal use
- Where: `loop/bin/loop:11288-11289` (A8).
- Problem: With a file name and no slash, `-f` and `-x` check the file in the current folder, but `exec` searches `PATH`.
- Reproduce: In a scratch folder copy the Rust binary to `rust-entry`. With `PATH=/usr/bin:/bin`, `BLT_LOOP_INTERNAL=1` and `BLT_LOOP_RUST=rust-entry`, run the worktree's `loop/bin/loop help` from that folder. It exits 127 with `exec: rust-entry: not found`. With `BLT_LOOP_RUST=./rust-entry` it exits 0 and prints `Usage:`.
- Expected: The shell runs the executable it checked with the same arguments, even for a bare file name. A missing file still leaves the command in the shell.

### lead-3 (P1) The version warning can print a command the user cannot run

- Kind: normal use
- Where: `src/loop/main.rs:44-55`, `src/loop/version.rs:144-148` (A5, Done when 8).
- Problem: Any execute bit counts as permission to run the installer. That is not the same as permission for the user running blt-loop.
- Reproduce: As a non-root user put the released script and Rust binary in the same scratch skill `bin/` with `VERSION` set to `1.5.0`. Have `blt --version` print `blt 999999.0.0`, set `HOME` to the scratch folder, and set the owner-owned `loop/install.sh` to mode `0650`. Run both with `--help`. The installer has no execute permission for the owner (`X_OK=false`). The shell prints `sh ~/loop/install.sh`; Rust prints `~/loop/install.sh`. Both print the same warning form at modes `0750` and `0640`.
- Expected: The warning uses `sh ` when the user cannot run the installer directly, as in 1.5.0.

### lead-4 (P1) `fingerprint` refuses with `PATH` unset even when Git is available

- Kind: rare system
- Where: `src/loop/main.rs:62-73`, `src/loop/fingerprint.rs:51-53` (A3, `## Change`).
- Problem: The Rust lookup treats an unset `PATH` as an empty search. The 1.5.0 shell uses its default search path in that case.
- Reproduce: Make an empty Git worktree with `git init -q` in scratch. With `PATH` unset, run the absolute paths of the released script and Rust binary with `fingerprint` from that folder. With Git in `/usr/bin` on Linux, the shell exits 0 with `HEAD none diff e69de29bb2d1 untracked e69de29bb2d1` and no stderr. Rust exits 2 with `blt-loop: git is required but not installed`.
- Expected: With `PATH` unset the native command uses the default lookup on Unix. It gives the 1.5.0 result where that lookup finds Git, and still refuses if `PATH` is set to a folder with no Git.

## Verified claims

- Round 04 D1: each of 40 runs of `cargo test --locked --quiet --test loop_golden` passed all 16 tests. `tests/loop_golden.rs:350-361` sends each native entry copy to the stub. `tests/loop_golden/stubs.rs:30-45` waits for it; `tests/loop_golden/stub.rs:89-99` copies and exits. No other test thread in the parent can pass the write handle to a child. A copy from `/usr/bin/git` to scratch on a different file system passed `cmp`; a missing source gave exit 1 and made no target file.
- Round 03 D1: `tests/loop_golden.rs:809-855` checks the exact reinstall line for the `~/` form, the `sh ` form and the installer from `SOURCE`. M1 (lose `sh `), M2 (lose `~/`), and M4 (ignore `SOURCE`) each failed the assertion at line 839 in a separate copy.
- Round 03 D2: `tests/loop_golden.rs:859-880` checks silence on a failed version call and on an internal call. M3 and M12 each failed the assertion at line 876. `tests/loop_golden.rs:884-910` checks the exact `Next:` line when called through a link; M13 (use the invoked path) failed at line 910. Each failed on output, not at build or launch.
- Round 03 D3 and D4: both full runs passed `loop_goldens` and `loop_shows_people_only_the_usage_forms`. The `written` case `fingerprint/unix-top-path-line-break` checks the status, the full line, empty stderr and no file changes; 1.5.0 drops the last line break and refuses, and E4 now allows the Rust result. `tests/cli.rs` runs the usage check with `BLT_LOOP_RUST` via `loop_command_at`. These checks had no change in this round; no new mutants.
- Gates: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden`, and `git diff --check` all passed. Each full suite passed 460 tests (430 CLI and 16 golden harness tests). The separate CI step fails (lead-1).
- G2: recorded the goldens again in a scratch copy with `BLT_LOOP_GOLDEN=record` and `v1.5.0` present; `diff -r` of `tests/golden/loop` found no change.
- Contract notes: no `Contract notes:` IDs in the role header. B153 is covered on Linux by `renamed/unix-path-line-break` and `loop_renamed_command_next_quotes_script_and_args`. B105/B138, B115 and B147 are named in the handoff with their stages (2 and 13, 3, and 2).
- First-round cases (QA) for this round: a missing copy input and a tool failing before launch were checked by a probe; the copy made no target. Other file cases do not use the changed copy step in these tests: it reads the built executable. Parallel tests and a new run were checked by 40 repeats; this helper keeps no state between runs. Nested worktree paths use the stage 1 checks above; repo renames and long histories do not enter the copy helper. A second file system was checked by a probe. Other OS, Git version and case rules were not used for this round's copy fix, which takes paths and does not call Git.
- No mutant for the copy helper or the four new findings: each was checked by a probe or a repeated run. The six test claims with product mutants are listed above.

## Not verified

- macOS and Windows runtime, including the B153 case on macOS. Confirm with CI. The Windows check here only compiles.
- Stages 2-14 and the final release layout and checks are out of scope for stage 1.
