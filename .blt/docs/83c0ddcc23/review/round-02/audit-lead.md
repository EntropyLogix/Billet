# Audit: B143, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop status B143` matched the handoff: HEAD `32f1b01ffd647eba173b048abe2ec6fed4e3632d`, diff `62602d75e852`, untracked `e69de29bb2d1`. I read the diff from `git merge-base HEAD main`. `git status --short` after the checks showed the same ten files and no new files.

## Findings

### lead-1 (P1) Next drops an empty BLT_DIR override

- Where: `loop/bin/loop:178-180`.
- Problem: `BLT_DIR=` clears an exported registry for one command. The refusal drops the empty value from `Next:`. Running `Next:` in the same shell then uses the exported registry and can claim the wrong issue.
- Reproduce: In a temporary directory, make two Git projects, `intended` and `other`, with Billet registries and an open `B1` in each. Put the new `blt-loop` first on `PATH`. From `intended`, export `BLT_DIR=/absolute/path/to/other/.blt` and run `BLT_DIR= blt-loop designer B1`. It exits 2 and leaves both issues open. Run the printed `Next: blt-loop design B1` command in that shell. It claims `B1` in `other` and leaves `intended` open. The control, `BLT_DIR= blt-loop design B1`, claims `B1` in `intended`.
- Expected: The refusal changes neither registry. Its `Next:` command keeps the empty override and claims only `B1` in `intended`.

### lead-2 (P1) Next can use a different copy of blt-loop

- Where: `loop/bin/loop:17-23`, `loop/bin/loop:174-177`.
- Problem: When `blt-loop` on `PATH` points to another `skills/blt-loop/bin/loop`, the refusal prints `blt-loop` even if the script that refused was run by path. The other copy may not know the new name.
- Reproduce: In a temporary Git project with a Billet registry and an open `B1`, leave a pre-rename installed copy on `PATH` linked to `skills/blt-loop/bin/loop`. Run the new worktree script by path with `designer B1`. It exits 2 and leaves `B1` open. Run its `Next:` command, `blt-loop design B1`. The installed copy exits 2 with `unknown role "design"`. The same new worktree script run by path with `design B1` starts the designer and claims the issue.
- Expected: The old name runs no role. Running `Next:` uses the copy that gave the refusal and starts the renamed role.


## Verified claims

- Direct roles: `tests/cli.rs:8074-8081`, `8123-8128` and `31157-31181` check the new commands, role output and stored claim names. The tests caught routing `design` to the architect, routing `arch` to the designer, and making notes on bare `nav`.
- Sessions: `tests/cli.rs:11430-11438`, `12641-12660`, `13446-13453` and `13528-13539` check session commands, prompts and stored names. The tests caught use of stored names in place of command names in both prompts and a wrong stored name for `arch`.
- Old names: `tests/cli.rs:11669-11741` checks exit 2, exact `Next:` output and no role work for the old commands and both session forms. The test caught a mutant that starts the old navigator before refusing. The two `Next:` failures above were checked by probes in new temporary directories.
- Old data: `tests/cli.rs:8940-8970` and `8995-9013` check notes with stored names; the test caught dropping `architect first:`. The session tests check stored names and settings. `tests/cli.rs:31225-31229` checks the stored navigator marker and index text. No mutant for that text.
- Round 01 D1: `tests/cli.rs:11746-11792` checks that both registries stay as they were after refusal and that running `Next:` keeps a literal `~` in `BLT_DIR`. The test caught use of the old quoting. An empty override still fails; see `lead-1`.
- Text: `tests/cli.rs:17761-17895` checks help and role rules. `git grep` for the old commands in `loop`, `README.md`, `CONTRIBUTING.md` and `site` found only the stored navigator marker and index text. No mutant for text.
- Gates: `sh -n loop/bin/loop`, `git diff --check` against the base, `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed. The two `loop_renamed_command` tests passed. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed all 378 tests. No mutant for gates.

## Not verified

None.
