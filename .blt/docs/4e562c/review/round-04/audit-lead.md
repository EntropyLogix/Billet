# Audit: B95, round 04 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B95`: `Code: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 76a602ed49f2 untracked e69de29bb2d1)`, before and after my mutant run (the mutant ran in a copy in the project's `tmp/`, deleted afterwards). Report 2 says its mutant ran in the worktree for a short time; the fingerprint is the same, and my full test run in the worktree after it passed (288 passed).

## Findings

None.

## Verified claims

- Previous decision D1: read `tests/cli.rs:24633-24670` (`loop_contribute_first_run_removes_the_new_branch_when_the_push_fails`). No local `contribute/KEY` before the run; a gate pushes an owner commit to `origin`'s `contribute/KEY`. It asserts exit 2, `blt-loop: git push to origin failed:`, `origin`'s branch is the owner commit, `git rev-parse -q --verify refs/heads/contribute/KEY` fails, no `.git/blt-loop-fork`, no `pr create` in the `gh` log. Every point of D1's "Change" is asserted. No code comments.
- Code under test: read `loop/bin/loop:5394-5414` (`fork_push`): with `fp_old` empty, a failed push runs `git branch -D "$BR"` at `:5407`.
- Mutant D1, in a copy (with `target` removed first, because the test binary has `CARGO_MANIFEST_DIR` built in): `loop/bin/loop:5407` `git -C "$MAIN" branch -D "$BR" >/dev/null 2>&1` -> `:`. `cargo test --locked -q`: 13 passed; 287 passed, 1 failed: only `loop_contribute_first_run_removes_the_new_branch_when_the_push_fails`. Caught; matches the handoff.
- Gates in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` no output; `cargo test --locked -q` 13 + 288 passed; `cargo +1.89 test --locked -q` 13 + 288 passed; `blt check` in the main checkout: `registry is clean`, exit 0.
- Contract notes: the handoff lists CA1 and CA2 as `done`. CA1: `loop/bin/loop:4852` prints `worktree PATH (detached)`; `fork_lock` at `loop/bin/loop:4749`; test `loop_sync_and_contribute_remove_the_lock_of_a_run_that_was_killed` passes in the suite. CA2: `CONTRIBUTING.md:28-37` ("With `blt-loop`") tells the person to take upstream's copy of each issue closed upstream in a manual rebase.
- Points without mutants: CA1 and CA2 (no change this round; text and earlier rounds); no other product code changed this round.

## Not verified

- The handoff's "No change to `loop/bin/loop`" since round 03: there is no snapshot of round 03's code to diff against. The D1 mutant line and `fork_push` are as round 03's decision quotes them.
