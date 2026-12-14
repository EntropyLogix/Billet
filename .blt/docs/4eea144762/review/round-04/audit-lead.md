# Audit: B162, round 04 (lead)

## Verdict

changes needed

## Code state

The worktree matches the round 04 handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`, diff `3c96c1558b64`, untracked `e69de29bb2d1`. I read the diff from the merge base with `main`. The worktree status did not change during the checks.

## Findings

### lead-1 (P1) An old rule stays active when another line is not UTF-8

- Kind: normal use
- Where: `src/store.rs:632-640`, `src/check.rs:748-765`
- Problem: Git reads the file, but `blt init` and `blt check` reject it as invalid UTF-8. `init` leaves the old rule in place, and `check` gives a file permissions hint instead of telling the user to run `blt init`.
- Reproduce: In a new Git repo, run `blt init --no-hooks`, then write `b"# caf\xe9\n* text eol=lf\n*.png -text\n"` to `.blt/.gitattributes`. `git check-attr text -- .blt/docs/shot.jpg .blt/docs/shot.png` reports `set` for the JPG and `unset` for the PNG, with no error. Both `blt check` and `blt init --no-hooks` exit 1 with `stream did not contain valid UTF-8`. The file stays the same.
- Expected: `check` reports the old rule with the `blt init` hint. `init` replaces the exact old line in place, keeps the other bytes, and `check` then passes.

### lead-2 (P2) The round 04 Windows gates could not be checked

- Kind: normal use
- Where: Round 04 handoff, `Done when 3 (Windows)` and `Windows test copy`
- Problem: The handoff lists four passing gates and an archive hash, but I could not check them against the round 04 files. This does not show that a gate failed.
- Reproduce: On `billet-win`, list `tmp` and hash `tmp/billet-b162-r03-20261214T131959-2878541/source.tar` with `Get-FileHash -Algorithm SHA256`. The only B162 copy in `tmp` was round 03: `84fd4bf41cbf1bd2550a259c358747e9d598e307cb661c05e643ea2ef21278f2`, not the round 04 hash `62b145328a264c866d6bc5fe64e59c9a50fad1884b6c3db65f81a6485dc157cd`. Its `src/store.rs` and `tests/cli.rs` hashes also differ from round 04. A later SSH attempt timed out.
- Expected: Run all four README gates on native Windows on a copy that can be matched to the handoff under review. Give the commands, exit codes, and a way to verify the copy.

## Verified claims

- Round 03 D1: In a fresh local clone with the full candidate diff applied, `cargo run --locked --quiet -- check` exited 0 with `registry is clean`. No `init` ran there.
- Round 03 D2: `tests/cli.rs:442-473` checks both rule positions with `*.jpg text` between them and compares the JPG with the Git blob and checked-out file. The test passed. A separate probe used mixed LF and CR LF, an old rule with no final line end, and four parallel `init` calls. One call wrote the file, the other three made no change, the result matched byte for byte, and `blt check` passed.
- Done when 1: `tests/cli.rs:376-440` checks the blob and checkout of the JPG with NUL and CR LF bytes after a fresh `init`, and checks that text comes back with LF. The test passed.
- Done when 2: `tests/cli.rs:223-359` and `src/store.rs:1237-1311` passed. They check a fresh file, old and missing rules, the repair hint, exact replacement, line ends, and a second `init` with no change. See lead-1 for a file Git reads but these tests do not cover.
- Help and docs: `tests/cli.rs:361-372` passed; `src/commands.rs:1437-1439`, `SPEC.md:646-653`, and `README.md:432-436` all name the new rule. The spec also describes repair when both rules are present.
- Linux: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -q -- -D warnings`, `cargo test --locked -q`, `cargo +1.89 test --locked -q`, and `git diff --check` exited 0. Both full runs account for 571 tests passed and 1 ignored. The first part of the default test output was cut off; `cargo test --locked -q --lib` separately passed those 14 tests.
- Mutant: In a copy, made `init` replace only the first exact old rule. The test `store::tests::gitattributes_update_and_matching_rules` failed on the case with two old rules. No other mutants: the Git round trip, clean registry, and docs evidence did not change, and the other in-place cases were checked by a probe.
- No contract note IDs were listed. No other auditor reports were listed for round 04.

## Not verified

- The round 04 Windows archive hash and gate results were not confirmed. See lead-2.
