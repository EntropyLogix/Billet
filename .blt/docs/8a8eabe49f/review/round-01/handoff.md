# Handoff: B222, round 01

## Summary

Update serde, serde_core and serde_derive in Cargo.lock from 1.0.229 to
1.0.230. Change no other package.

## Changes

- `Cargo.lock`: `serde`, `serde_core` and `serde_derive` 1.0.229 -> 1.0.230,
  with their new checksums.
- No other file and no other package changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Cargo.lock has these three packages at 1.0.230 | `git diff -- Cargo.lock` in the worktree shows only the version and checksum of `serde`, `serde_core` and `serde_derive`, each `1.0.229` -> `1.0.230`. `grep -n -A4 'name = "serde' Cargo.lock` shows `serde`, `serde_core` and `serde_derive` at `1.0.230`. |
| No other package changed | `git diff --stat`: `Cargo.lock | 12 ++++++------`, 1 file changed, 6 insertions, 6 deletions. `cargo update -p serde@1.0.229 -p serde_core@1.0.229 -p serde_derive@1.0.229 --precise 1.0.230` updated only these three packages. |
| These versions are not yanked | `curl https://crates.io/api/v1/crates/<package>/1.0.230` for each package: `serde 1.0.230 yanked=False`, `serde_core 1.0.230 yanked=False`, `serde_derive 1.0.230 yanked=False`. |
| README gates pass with --locked | See `Checks run`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: pass.
- `cargo test --locked`: pass.
- `cargo +1.89 test --locked`: pass.
- `cargo package --locked --target-dir target/package-check`: pass in a
  clean clone of the worktree with this `Cargo.lock` committed. In the worktree
  it stops on the expected dirty-tree check because `Cargo.lock` is not
  committed, as the loop rules require.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b222
Branch: b222-update-the-yanked-serde-1-0-229-in-cargo-lock
Fingerprint: HEAD 5394d400e8d9336443693e7339fd8d52cb8113aa diff 5e6398a25914 untracked e69de29bb2d1
Change: 40109d0a4808b9d7c1fc9d781664ff1374e4c055
Change base: 5394d400e8d9336443693e7339fd8d52cb8113aa
Change tree: 9938524a055f9a8e8af42e93622506c8dc25f356
