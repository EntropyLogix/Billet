# Audit: B162, round 05 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`, diff `2c3a803cfed0`, untracked `e69de29bb2d1`. I read the diff from the merge base with `main`. The worktree status did not change during the checks.

## Findings

### lead-1 (P3) The README names the wrong rule as missing

- Kind: normal use
- Where: `README.md:434`, `src/check.rs:755-772`
- Problem: The README lists a missing `* text eol=lf` rule as a problem. That is the old rule; its absence is not a problem.
- Reproduce: In a new local Git repo, run `blt init --no-hooks`. The file contains only `* text=auto eol=lf`. `blt check` prints `registry is clean` and exits 0. With a file that has neither rule, `blt check` reports the new rule as missing, not the old rule.
- Expected: The README says that `check` reports a missing new rule or a present old rule.

## Verified claims

- Round 04 D1: `tests/cli.rs:376-397` checks exit 1, the old rule and the `blt init` hint, the full file bytes after repair, and exit 0. The full Linux runs pass. In a clean copy at the base with only the new test file, `cargo test --locked -q --test cli gitattributes_repair_preserves_non_utf8_bytes -- --exact` failed on the check report at line 385, as the handoff states. An independent probe confirmed the exact bytes and the hint.
- Round 04 D2 and Done when 3, Windows: `sha256sum -c --quiet proof.sha256` and the worktree check against `source.sha256` pass. The hash of `proof.sha256` matches the handoff. The 172 archive members match the manifest byte for byte, including all tracked `src/`, `tests/`, and `loop/` files. The pre and post gate manifest logs cover the same file set. `results.log` records all four README gates at exit 0 on `x86_64-pc-windows-msvc`. Each test log shows 155 passed, with the non-UTF-8 repair and the binary round trip tests passing on Rust 1.100.1 and 1.89.0.
- Fresh registry: In a new local clone with the candidate diff applied, the candidate `blt check` printed `registry is clean` and exited 0. No `init` ran there.
- Done when 1 and mixed rules: `tests/cli.rs:400-534` compares the Git blob and checkout after a fresh `init` and after mixed-rule repair. Both Linux suites pass. A separate Git 2.43.0 probe with `core.autocrlf=true` confirmed that a `.dat` file with NUL and CR LF stays the same in both places, while text has LF.
- Done when 2: `tests/cli.rs:223-359` and `src/store.rs:1236-1312` check new, old, and missing rules, the repair hint, exact replacement, and no change on a second `init`. A probe also checked mixed LF and CR LF, two old rules with a new rule already present, no final LF, an empty file, and a file with only custom lines. Other bytes stayed the same and `check` passed after repair.
- Help and docs: `tests/cli.rs:361-372` checks that the help and both docs name the new rule. The candidate help and both docs do name it. See lead-1 for what the README says about the missing rule.
- Done when 3, Linux: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -q -- -D warnings`, `cargo test --locked -q`, `cargo +1.89 test --locked -q`, and `git diff --check` exited 0. Each full test run had 572 passed and 1 ignored.
- No mutants this round. The new test covers byte repair and the legacy hint; an independent probe checked both. No other behavior test changed since round 04. Text needs no mutant.
- No contract note IDs or other auditor reports were listed for this round.

## Not verified

- I checked the recorded Windows run and its source files locally. I did not run the gates again on the Windows host.
