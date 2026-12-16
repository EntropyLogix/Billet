# Handoff: B175, round 01

## Summary

Prepared Release 1.5.2 metadata (`Cargo.toml`, `Cargo.lock`, `README.md`) and release notes (`packaging/notes/v1.5.2.md`) covering all 6 dependencies and all 13 closed issues since `v1.5.1`; passed `packaging/check-release.sh 1.5.2 v1.5.2`, all 4 README gates, and `cargo package --locked --allow-dirty`. Left `blt release 1.5.2`, tagging, and publishing for the person.

## Changes

- `Cargo.toml:4`: bumped package version from `"1.5.1"` to `"1.5.2"`.
- `Cargo.lock:7`: bumped `blt` package version from `"1.5.1"` to `"1.5.2"`.
- `README.md:153`: updated source install tag from `--tag v1.5.1` to `--tag v1.5.2`.
- `packaging/notes/v1.5.2.md` (new untracked work file): wrote release notes for all 12 code commits / 13 closed issues since `v1.5.1` (`B119`, `B149`, `B152`, `B156`, `B157`, `B158`+`B161`, `B159`, `B160`, `B162`, `B163`, `B164`, `B176`) and post-update steps (`loop/install.sh`, `blt init`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| All dependencies are closed and main has them | `cd /config/workspace/Billet && blt show` confirms all 6 dependencies are `status: closed` (`B159` `df28620`, `B164` `f8edc9e`, `B157` `6b618ee`, `B149` `a457926`, `B163` `695cf5f`, `B176` `b63f673`), and `git log v1.5.1..HEAD --oneline -- . ':!.blt'` lists all 12 code commits on `main` (`9067997`), covering all 13 unsealed closed issues (`B119`, `B149`, `B152`, `B156`, `B157`, `B158`, `B159`, `B160`, `B161`, `B162`, `B163`, `B164`, `B176`). |
| `Cargo.toml`, `Cargo.lock` and `README.md` name 1.5.2, and `packaging/notes/v1.5.2.md` names the changes since 1.5.1 | `sh packaging/check-release.sh 1.5.2 v1.5.2` exited 0 (`release check: 1.5.2`); `cargo package --locked --allow-dirty` exited 0 (`Packaged 105 files`); `tests/cli.rs:24135,24212,25875` (`release_metadata_check_matches_package_lock_readme_and_tag`, `release_workflow_trial_run_publishes_nothing`, `release_metadata_matches_package_version_and_tag_check`) passed in both `cargo test` runs. |
| The gates from the README pass on main | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet` all exited 0 in `/config/workspace/Billet-b175` (branched from `main` `9067997`); closer and `packaging/release.sh 1.5.2` re-run them on `main`. |
| `blt release 1.5.2` names the closed issues of this release | `not verified`: per `loop/roles/dev.md`, `loop/roles/common.md`, and `README.md` (`### Releases`), the developer does not run `blt release`, tag, or publish; after `B175` closes, the person runs `packaging/release.sh 1.5.2`, which runs `blt release 1.5.2` to seal the 13 closed issues above plus `B175`. |

## Contract notes

None (no `Contract notes:` line in the header).

## Checks run

In `/config/workspace/Billet-b175`:
- `sh packaging/check-release.sh 1.5.2 v1.5.2`: exit 0 (`release check: 1.5.2`)
- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 48 + 572 + 23 = 657 passed, 0 failed, 1 ignored)
- `cargo +1.89 test --locked --quiet`: exit 0 (14 + 48 + 572 + 23 = 657 passed, 0 failed, 1 ignored)
- `cargo package --locked --allow-dirty`: exit 0 (packaged and built `blt v1.5.2`)
- `git status --short`: only `M Cargo.lock`, `M Cargo.toml`, `M README.md`, `?? packaging/notes/v1.5.2.md`
- `blt-loop fingerprint`: exit 0 (`stderr` gave the expected single untracked-file warning for the new `packaging/notes/v1.5.2.md`)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b175
Branch: b175-release-1-5-2
Fingerprint: HEAD 90679978492693e58416a1a5a975b1290a3fee88 diff 0bc0c442f2a8 untracked f0dbcd59a89e
Change: 6cef07a79283c6f679c2d52f3142f50a5d1857fd
Change base: 90679978492693e58416a1a5a975b1290a3fee88
Change tree: 0f4e7360673cf8cd8b4be37fcb4690b6dec4a911
