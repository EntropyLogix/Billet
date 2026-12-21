# Handoff: B238, round 01

## Summary

The snapshot check now accepts the Windows roles mirror: on Windows, a
`roles` file becomes the link `run` only when its bytes equal the `run`
file bytes. The Unix symlink check stays as it was. No product code changed.

## Changes

- `tests/loop_prompts/sandbox.rs`: add `link_roles_mirrors`; `snapshot`
  calls it only when `cfg!(windows)`. It maps `roles` to `Entry::Link(b"run")`
  only when both `roles` and `run` are files with equal bytes.
- `tests/loop_prompts.rs`: add the Windows test
  `snapshot_windows_accepts_roles_mirror_only_with_run_bytes`. Equal mirror
  bytes pass the snapshot comparison; other mirror bytes fail it.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Change 1: accept the Windows roles mirror; keep the Unix symlink check | `tests/loop_prompts/sandbox.rs:452` `link_roles_mirrors`, called at line 476 under `cfg!(windows)`. Equal file bytes become `Entry::Link("run")`; other bytes stay `Entry::File`. On Unix `walk` reads the `roles` symlink as `Entry::Link` and never calls this helper. Linux: `cargo test --locked --test loop_prompts --quiet` gave `23 passed; 0 failed`. Windows: both runs below gave `19 passed; 0 failed`. |
| Change 2: do not change how blt-loop writes roles | The change touches only `tests/loop_prompts.rs` and `tests/loop_prompts/sandbox.rs`; no file in `src/` changed. No fault in the writer was found. |
| Done when 1: `loop_prompts` passes on billet-win and Linux | Windows `CLEAN=1`: `CLEAN=1 sh tmp/remote-test.sh billet-win /config/workspace/Billet/tmp/b238-clean cargo test --locked --test loop_prompts` gave exit 0, `19 passed; 0 failed` (log `tmp/remote/billet-win-20261221-060434.log`). The temporary clone commit `11a9e92` had the same two-file diff; the developer leaves the worktree uncommitted. Windows worktree run without `CLEAN=1`: `sh tmp/remote-test.sh billet-win /config/workspace/Billet-b238 cargo test --locked --test loop_prompts` gave exit 0, `19 passed; 0 failed` (log `tmp/remote/billet-win-20261221-055534.log`). Linux: `cargo test --locked --test loop_prompts --quiet` gave `23 passed; 0 failed`. |
| Done when 2: a Windows test fails when the roles mirror has other bytes | `tests/loop_prompts.rs:1549` `snapshot_windows_accepts_roles_mirror_only_with_run_bytes` writes the same `state\n` bytes to `run` and `roles`, then asserts `compare(&actual(), &expected, "roles-mirror").unwrap()` at line 1577. It writes `other\n` to `roles` at line 1578 and asserts `compare(&actual(), &expected, "roles-mirror").is_err()` at line 1579. This test passed on billet-win in both runs above. |
| Done when 3: README gates pass | See `Checks run`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: pass.
- `cargo test --locked --quiet`: pass (14 lib, 0 bin, 80, 887 passed and 1 ignored of 888, 23 loop_prompts).
- `cargo +1.89 test --locked --quiet`: pass (same counts).
- `git diff --check`: pass.
- `cd /config/workspace/Billet-b238 && blt-loop fingerprint`: `HEAD f6f7383cf0295305d50595c9ecf36d80ac7021a8 diff 29616360701a untracked e69de29bb2d1`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b238
Branch: b238-make-the-loop-prompts-snapshot-pass-on-windows
Fingerprint: HEAD f6f7383cf0295305d50595c9ecf36d80ac7021a8 diff 29616360701a untracked e69de29bb2d1
Change: fdba0c0406a27d8ce989cf49e78bbe0f8341ba81
Change base: f6f7383cf0295305d50595c9ecf36d80ac7021a8
Change tree: 97a6886b78530c06be4f4b2352aff6742afc0790
