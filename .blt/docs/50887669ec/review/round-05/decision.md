# Decision: B129, round 05

## Verdict

changes needed

## Changes

Round 04 D1 is done: 40 of 40 golden runs passed and all six mutants failed their tests. Stage 1 still has four findings. By Q3, round 06 fixes stage 1 only; do not commit the stage or start stage 2. Reports used: `audit-lead.md` of this round (the only report).

### D1 (P1) Keep the CI registry check working (lead-1)

- Change: Set `blt` as the Cargo package's default binary. Keep the existing CI command.
- Where: `Cargo.toml` `[package]`; `.github/workflows/ci.yml:27`.
- Done when: `cargo run --locked -- check` selects `blt` and reaches the registry check; on a healthy checkout it exits 0.

### D2 (P1) Run the exact file named by the hand-off (lead-2)

- Change: When `BLT_LOOP_RUST` names an executable file in the current folder by its bare name, run that file without a `PATH` search. Keep absolute paths, paths with slashes and the fallback for missing files as they are.
- Where: `loop/bin/loop:11288-11289`.
- Done when: A test with an executable `rust-entry` in the current folder and that folder not on `PATH` proves it gets the original arguments. The same test with a different `rust-entry` on `PATH` still runs the checked file. The existing test still proves unported commands use the shell.

### D3 (P1) Use the caller's execute permission for the reinstall warning (lead-3)

- Change: For a Unix installer file, use the permission of the user running the command, not the presence of any execute bit, to decide if the warning needs `sh `.
- Where: `src/loop/main.rs:44-55`, `src/loop/version.rs:144-148`.
- Done when: A non-root owner with mode `0650` gets the exact 1.5.0 warning with `sh ~/loop/install.sh`; the mode `0750` warning has no `sh `. The `SOURCE` form and existing tests still pass.

### D4 (P1) Keep Unix program lookup when `PATH` is unset (lead-4)

- Change: Use the Unix default search path when `PATH` is unset. Do not replace a `PATH` value the caller set.
- Where: `src/loop/main.rs:62-73`.
- Done when: With `PATH` unset and Git on the default search path, both 1.5.0 and Rust print the same fingerprint and exit 0 in an empty Git worktree. With `PATH` set to a folder with no Git, both still refuse. Cover both cases.

Run the README gates, `cargo check --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden`, and the existing CI command. Keep the 40-run copy check if the harness copy changes again. Nothing is installed from the branch (A10).

## Rejected points

| Point | Reason |
| --- | --- |
| M13 with only `canonicalize` removed on Linux | Linux `current_exe` already gives the real path; this does not change behavior on Linux. The invoked-path mutant fails. |
| Copy from another file system | The stub made a byte-for-byte copy. Git treats the name `git-copy` as a command name, so its launch under that name is not a copy failure. Native entry launches passed the golden tests. |
| Contract notes B105, B138, B115, B147 not done | The handoff gives their later stages, as set in `## Steps`. |

## Decided by the person

No new contract or scope decision. No contract point changed.

## Sources

- `blt show B129`; `architecture.md` A3, A5, A8 and stage 1; `handoff.md` and `audit-lead.md` of round 05; round 04 `decision.md`.
