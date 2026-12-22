# Handoff: B255, round 01

## Summary

Removed the Git worktree and project checkout refusals from `blt-loop navigate shared DIR`. Shared notes now work in any directory that does not overlap the project notes or the loop file, including inside a Git repository or a project checkout, and `blt-loop` never commits shared files. Updated the shared-notes documentation in `loop/README.md` and updated the tests in `tests/cli.rs`.

## Changes

- `src/loop/navigate.rs`: removed `nearest_existing_dir`, `git_not_repo`, and `git_worktree`; updated `Nav::validate_shared_path` to check only overlap with the project notes directory and the loop file (after resolving symlinks), and removed the project root and Git worktree checks.
- `loop/README.md`: updated the shared-notes paragraph in `## Navigator` to state that shared notes may live in any non-overlapping directory (including inside a Git repository or project checkout) and that `blt-loop` never commits shared files (the person, or the navigator on the person's word, commits them).
- `tests/cli.rs`: updated `loop_navigator_shared_setup_refusal_config_and_compatibility` to remove the dropped checkout/worktree refusals and check exact overlap messages (including parent symlinks); replaced `loop_navigator_shared_refuses_when_git_fails` with `loop_navigator_shared_accepts_git_repo_and_project_checkout_without_committing`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Remove Git worktree and project checkout refusals in `navigate shared DIR` | `src/loop/navigate.rs:1530-1554`; `tests/cli.rs:77455-77644` (`~/workspace/Navigator/shared`, `inside-shared`, `other2/a/b/c/shared`, `linked_wt/deep/missing` all exit 0 and create `index.md`) |
| Keep project notes overlap (self, child, parent, symlinks) and loop file checks | `src/loop/navigate.rs:1539-1552`; `tests/cli.rs:77154-77203`, `tests/cli.rs:77487-77507` (refuses with `shared notes overlap the loop file or project notes.`) |
| `blt-loop` never commits shared files | `tests/cli.rs:77535-77643` (with `navigator_commit` set to `on`, shared setup/edits/say and cross-notebook move leave `HEAD` unchanged for shared paths and keep `shared/` files uncommitted, while `topic local-only` commits only `Billet/` files) |
| Update help, role text and documentation naming removed refusals | `loop/README.md:810-824`; `rg` across `src/`, `loop/`, `README.md`, `SPEC.md` found no other help, role text, or docs naming those refusals |
| `navigate shared ~/workspace/Navigator/shared` works alongside `~/workspace/Navigator/Billet` in one Git repo | `tests/cli.rs:77471-77533` (`place ~/workspace/Navigator/Billet`, `shared ~/workspace/Navigator/shared`, `config --show` prints `Shared notes: ~/workspace/Navigator/shared`) |
| README gates pass | All commands listed under `Checks run` exited 0 |

## Contract notes

none

## Checks run

All checks ran in `/config/workspace/Billet-b255` with the default `TMPDIR`:

- `cargo fmt --check`: passed (exit 0)
- `cargo clippy -q --locked --all-targets -- -D warnings`: passed (exit 0)
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed (exit 0)
- `cargo test -q --locked`: passed in 125s (`14 + 0 + 91 + 922 + 23 + 0 + 0 = 1050` passed, 0 failed, 1 pre-existing ignored `loop_fixture_json` at `tests/cli.rs:43341`)
- `cargo run -q --locked -- check`: passed (`registry is clean`, exit 0)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b255
Branch: b255-let-shared-navigator-notes-live-in-any-directory
Fingerprint: HEAD c439b0013fec6ec1569aefbbeb07c55b604bd02f diff 3646e6614367 untracked e69de29bb2d1
