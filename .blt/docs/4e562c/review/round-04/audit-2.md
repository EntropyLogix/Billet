# Audit: B95, round 04 (2)

## Verdict

no findings

## Code state

`blt-loop audit B95 --extra 2`: `Code: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 76a602ed49f2 untracked e69de29bb2d1)`.

Incident: by my mistake (`rsync` missing, so `cd` to the copy failed), the mutant of `loop/bin/loop:5407` was made in the worktree, not in a copy, for the length of one filtered test run (`cargo test --test cli loop_contribute`, with its build). I put the line back with `sed` right after; `sed -n 5405,5409p` shows the original line, and `blt-loop audit B95 --extra 2` again prints `Code: matches the handoff` with the same fingerprint. Another auditor who ran tests in that time may have seen `loop_contribute_first_run_removes_the_new_branch_when_the_push_fails` fail.

## Findings

None.

## Verified claims

- Previous decision D1 (test that a failed first push removes the new branch): read `tests/cli.rs:24633-24670`. The test makes no local `contribute/KEY` before the run; a gate pushes an owner commit to `origin`'s `contribute/KEY`; it asserts exit 2, `blt-loop: git push to origin failed:`, `origin`'s branch is the owner commit, `git rev-parse -q --verify refs/heads/contribute/KEY` fails, no `.git/blt-loop-fork`, no `pr create` in the `gh` log. All points of the decision's "Change" are asserted. No code comments in the test.
- Path under test: read `loop/bin/loop:5394-5414` (`fork_push`). With no remote branch (`FORK_REMOTE_OLD` empty, set at `loop/bin/loop:5285`) the push has no lease, the gate's commit makes it non-fast-forward, and with `fp_old` empty the branch is removed at `:5407`.
- Mutant (D1): `loop/bin/loop:5407` `git -C "$MAIN" branch -D "$BR" >/dev/null 2>&1` -> `:`; `cargo test --locked -q --test cli loop_contribute`: 15 passed, 1 failed, the failing test is only `loop_contribute_first_run_removes_the_new_branch_when_the_push_fails`. Caught. (See "Code state" for where it ran.)
- Gates, run by me in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0, no output; `cargo test --locked -q`: 13 passed and 288 passed, 0 failed; `blt check` in the main checkout: `registry is clean`, exit 0.
- Points without mutants: CA1 and CA2 (handoff "Contract notes"): no change claimed this round, checked in round 03; no new product code this round, so no other mutant.

## Not verified

- Handoff: "No change to `loop/bin/loop`" since round 03. I have no snapshot of round 03 to compare; a diff of `loop/bin/loop` against the round-03 code would confirm it.
- `cargo +1.89 test --locked` (handoff "Gates"): not run by me. Running it would confirm it.
