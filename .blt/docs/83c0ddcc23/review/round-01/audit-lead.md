# Audit: B143, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop status B143` matched the handoff: HEAD `922ffa18fe481cf33d1fa94c7c9b654bf4c1576e`, diff `b325796ddf4d`, untracked `e69de29bb2d1`. The diff from `git merge-base main HEAD` includes all ten changed files. `git status --short` after the probes showed no change to the code state.

## Findings

### lead-1 (P1) Next can claim the issue in another registry

- Where: `loop/bin/loop:145-149`, `loop/bin/loop:161-181`.
- Problem: The old name refuses, but its `Next:` line can change `BLT_DIR`. A shell expands the unquoted `~` after `BLT_DIR=`. `blt` reads a literal value in its environment as a path, not as a shell expression (`src/store.rs`, `named_registry`).
- Reproduce: In a new temporary directory, put two Git projects with Billet registries at `./~/registry` and `$HOME/registry`, each with an open `B1`. Set `HOME` to a test home and put the new `blt-loop` on `PATH`. From the temporary directory run `BLT_DIR='~/registry/.blt' blt-loop designer B1`. It exits 2 and leaves both issues open. Run the printed `Next:` command, `BLT_DIR=~/registry/.blt blt-loop design B1`, through `sh`. It exits 0 and claims `B1` under `$HOME/registry`; the intended issue stays open. With no registry under `$HOME/registry`, the printed command exits 2 instead.
- Expected: The old command runs no role. Its `Next:` command changes only the command name and preserves the original arguments and registry. Running it claims only the intended `B1`.

## Verified claims

- Direct roles: `tests/cli.rs:8074-8081`, `8123-8128` and `31110-31138` check the role, stored claim names and navigator output. Tests caught all three mutants: send `design` to the architect, send `arch` to the designer, or run `nav make` on a bare `nav`.
- Sessions: `tests/cli.rs:11433-11438`, `12591-12610`, `13396-13403` and `13478-13489` check the two forms, agent prompts and stored names. Tests caught the stored words in place of command words in the agent prompt and the wrong stored role for `arch`.
- Refusal: `tests/cli.rs:11669-11741` checks all three old commands and both session forms, including the exact `Next:` line and no work by the roles. The test caught a mutant that starts the old navigator before refusing. The `BLT_DIR` case was checked by a separate probe, not a mutant.
- Old data: `tests/cli.rs:8940-8970` and `8995-9013` check old role notes. The test caught a mutant that no longer reads `architect first:`. The session tests check old profile keys and session names; `tests/cli.rs:31178` checks the saved navigator format.
- Command text: `tests/cli.rs:17711` checks usage and role rules. `git grep` for the old command names in `loop`, `README.md`, `CONTRIBUTING.md` and `site` found only the navigator file marker and index signature. Both identify stored data, not commands. No mutant for text.
- Gates: `sh -n loop/bin/loop`, `git diff --check 922ffa18fe481cf33d1fa94c7c9b654bf4c1576e`, `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed all 377 tests, including the handoff tests. No mutant for the gates.

## Not verified

None.
