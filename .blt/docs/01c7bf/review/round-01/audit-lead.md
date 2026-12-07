# Audit: B118, round 01 (lead)

## Verdict

accepted: no findings.

## Code state

`Code:` line from blt-loop: matches the handoff (HEAD 35657b6, diff e910de6ffeb6). `git status --short` in the worktree: only `tests/cli.rs` changed. Base: `git merge-base HEAD main` is HEAD 35657b6.

## Findings

None.

## Verified claims

- Fails before the change on macOS: the old `tests/cli.rs` (`git show HEAD:tests/cli.rs`) in a temporary copy, `cargo test -q --test cli loop_receive_stops_for_contract_problems`: panicked at tests/cli.rs:26218, `case-alias: ... more than one issue key`. Confirmed.
- Passes on a case-insensitive file system: same command in the worktree, default `TMPDIR` (APFS): `1 passed`. Assertion `err.contains(message)` at tests/cli.rs:26221 with message `files outside` for case `case-alias`. Confirmed.
- Passes on a case-sensitive file system: probe with a case-sensitive APFS sparse image in a temporary directory; `touch tmp/A` then `ls tmp/a` failed (case-sensitive); `TMPDIR` on it (test fixtures use `std::env::temp_dir()`, tests/cli.rs:48): `1 passed`. Image detached and deleted. Confirmed.
- Only the test changed, check in `loop/bin/loop` not changed: `git diff` shows 3 added lines in `tests/cli.rs` only. Confirmed.
- Gates: `cargo fmt --check` exit 0; `cargo clippy -q --all-targets -- -D warnings` exit 0; `cargo test -q` exit 0 (13, 293 and two empty suites passed). Confirmed.
- AGENTS.md: no comments added in code. Confirmed by the diff.
- Contract notes: the header has no `Contract notes:` line; nothing to check.

Mutants (in a temporary copy, own `CARGO_TARGET_DIR`):

- Case check in receive (`loop/bin/loop:4137`, `if $parts[0] != ".blt" then .other = true` changed to `if false then ...`): the test fails at tests/cli.rs:26221 with `case-alias: ... more than one issue key`. Caught. This also shows that the commit holds the path `.BLT/open/0abcde.md`.
- No other points: the change is one test case; the check code did not change.

## Not verified

None.
