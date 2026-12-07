# Audit: B114, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 65bdc5eeefef untracked e69de29bb2d1`. The diff changes only `tests/cli.rs`. After the probes, `git status --short` still listed only that file in the issue worktree.

## Findings

### lead-1 (P2) A refusal check rejects `bin/loop` in a path

- Where: `tests/cli.rs:7722-7738`, called by `loop_session_one_checks_the_loop_file_and_the_agents`.
- Problem: The changed test no longer looks for `work` in the whole refusal, but `loop_checked_refused` still looks for `bin/loop` in all of stderr. It rejects a correct refusal when the path to `loop.json` contains that text.
- Reproduce: In the issue worktree, make a new directory under `tmp/` and a `bin/loop` directory inside it. Set `TMPDIR` to the full path of that child. Run `cargo test --locked --test cli --quiet loop_session_one_checks_the_loop_file_and_the_agents -- --exact`. In the probe, the built CLI test binary exited 101 at `tests/cli.rs:7734` on the first refusal, which names the path to `config/blt/loop.json`. The same binary and test passed with `TMPDIR` ending in `workspace`.
- Expected: The test passes in both paths. The assertion checks the command name as part of the message, not as text in a file path.

## Verified claims

- `blt` isolation: `init_and_nested_discovery` passed under the worktree's `tmp/`. `tests/cli.rs:193-212` checks `init`, discovery from a child, and refusal to nest. In a direct probe with a Git checkout and a registry above the project, `blt init --no-hooks` refused to nest before the two boundaries were added. With the boundaries, `blt ready` found no parent registry. A registry made inside the project still worked from a child.
- D1, Git isolation: `loop_closer_refuses_a_registry_outside_the_repository` passed with `workspace:colon` in `TMPDIR`. `tests/cli.rs:15202-15211` checks the full refusal and that the refusal changes nothing. In the direct probe, Git 2.43.0 found the outer checkout before the boundaries were added. With them, `git rev-parse --show-toplevel` exited 128 with `not a git repository` on both plain and colon paths. After `git init` in the project, it printed that project's path.
- D2, cleanup: After `init_and_nested_discovery` ran in a fresh `TMPDIR`, `find "$TMPDIR/billet-tests" -mindepth 1 -print` printed nothing. `tests/cli.rs:27-43` removes only the root the guard owns and skips removal on panic. `tests/cli.rs:7684-7688` still keeps the paths that tests ask to keep.
- Refusal text: `loop_session_one_checks_the_loop_file_and_the_agents` passed with `workspace` in `TMPDIR`. The new check at `tests/cli.rs:12463-12476` compares the full refusal, the expected skill path, and `Next:`. The shared check still has the fault in `lead-1`.
- With `CARGO_NET_OFFLINE=true`, `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed. `git diff --check` passed. `cargo test --locked --quiet` passed with default `TMPDIR` and with a new directory under the worktree's `tmp/`. `cargo +1.89 test --locked --quiet` passed with default `TMPDIR`. Each full run passed 13 unit and 290 CLI tests. These results are from the issue worktree.
- `Contract notes` lists no IDs. No mutants: the changes are to test setup and expected text, not product code. Direct probes check the boundaries and the refusal path.

## Not verified

- The checks ran on Linux only.
