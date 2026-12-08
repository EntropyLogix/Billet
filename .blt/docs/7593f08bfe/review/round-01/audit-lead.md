# Audit: B133, round 01 (lead)

## Verdict

accepted

## Code state

`blt-loop status B133` matched the handoff: HEAD `f3ae6f58eca9597a093c6fb6e659316cb9334bcd`, diff `89c9c1fed665`, untracked `e69de29bb2d1`. I read the diff from the base and checked that Git status was the same after the probes.

## Findings

None.

## Verified claims

- `tests/cli.rs:24603-24618` checks the full list of `Dropped:` lines: 3 commits, local `B3`, the same key, and upstream `B4`. `loop/bin/loop:7740-7750,7884-7894` reads both numbers before `main` moves and prints the lines after it moves. The test failed with 4 commits when I removed `-u` from the sort in `fork_dropped_keys` in a copy.
- `tests/cli.rs:24643-24667` checks that a shared commit that stays adds no `Dropped:` line and that the other issue stays. The test failed with a false `Dropped:` line when I counted keys in the kept branch of `fork_replay` in a copy.
- A probe in a copy passed: a commit with docs for two issues counted once for each key, a second docs commit counted for only the first key, and one unrelated commit stayed. The two lines used different old and new numbers and the right singular and plural forms. A second sync printed no `Dropped:` line. No mutant was needed for these probe checks.
- `sh -n loop/bin/loop` and `git diff --check` passed. `cargo test --locked --test cli loop_sync_` passed all 13 tests.
- All README Development gates passed: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --lib --test cli`, and `cargo +1.89 test --locked`. Each test run passed 13 library and 331 CLI tests.
- `blt show B133` listed no contract note IDs. The handoff lists none either.

## Not verified

None.
