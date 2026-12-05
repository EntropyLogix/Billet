# Audit: B93, round 01 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff fingerprint. The change is in `tests/cli.rs` and is uncommitted as expected for review.

## Findings

None.

## Verified claims

- The cause is named in the handoff: `tree_bytes` raced with files managed by Git in the test tree.
- `.git` directories are skipped at `tests/cli.rs:2289-2291`.
- Missing entries and files are ignored when `file_type` or `read` returns `NotFound` at `tests/cli.rs:2282-2286` and `tests/cli.rs:2297-2301`.
- The remaining file is still included by `tree_bytes_skips_file_removed_during_walk` at `tests/cli.rs:2311-2324`. The exact test passed.
- `cargo fmt --all -- --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `cargo test --all-targets --all-features -q` passed: 205 tests, 0 failed.
- Mutant for the changed disappearance handling: replacing the `NotFound` match with `unwrap()` made the exact regression test fail with `NotFound`. The mutant was killed.
- No mutant was made for the `.git` filter because the contract checks the snapshot scope directly and the implementation is a direct directory-name filter; no new test claims that behavior.

## Not verified

None.
