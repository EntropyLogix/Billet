# Audit: B156, round 02 (lead)

## Verdict

accepted

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff 32af8a71d5a1 untracked e69de29bb2d1`.

## Findings

None.

## Verified claims

- `close` reads `HEAD none` in `src/loop/close.rs:414-435` and stops before Git uses that value. `tests/cli.rs:15767-15781` checks exit 2, empty stdout, and exact stderr with both options in `Next:` and no Git error.
- D1 (`lead-1`, round 01): `tests/cli.rs:15765-15791` compares Git status and handoff bytes before and after `close`. The test failed at line 15787 when a mutant added one byte to the handoff before refusal.
- D2 (`lead-2`, round 01): `tests/cli.rs:28034-28064` makes the first commit after an accepted `HEAD none` handoff. It checks exit 0, empty stderr, `commit: none`, and Git start events. A mutant that skipped `none` only while the current `HEAD` had no commit failed at line 28061 on `git merge-base none main`.
- Probe: in a new repo with staged and untracked files, I used `fingerprint` to make a `HEAD none` handoff. Both `close` and `close --finish` gave the exact refusal before and after the first commit, even with a branch named `none` after that commit. File bytes, modes, and paths, including `.git` and `.blt`, did not change. No Git start event used `none`. No extra mutant was needed for this probe.
- `rg -n 'Fingerprint:|recorded_fingerprint' src` and the callers show that `status` only compares the fingerprint (`src/loop/status.rs:706-745`). The other revision reader is `report` (`src/loop/report/proof.rs:355-383`), tested in D2. No mutant was needed for text or gates.
- `cargo test --quiet --locked --test cli head_none`: 2 passed. The same command in a test copy with both mutants exited 101 at the two checks above.
- `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, and `git diff --check HEAD` passed. `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked` each had 574 passed, 1 ignored.
- No contract note IDs were listed.

## Not verified

The checks ran on Linux with Git 2.43.0.
