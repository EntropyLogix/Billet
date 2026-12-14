# Audit: B162, round 03 (lead)

## Verdict

changes needed

## Code state

The worktree matches the round 03 handoff: `HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 4fa97f307e98 untracked e69de29bb2d1`. The probes left its status unchanged.

## Findings

### lead-1 (P1) The CI registry check fails

- Kind: normal use
- Where: `.blt/.gitattributes:1`, `.github/workflows/ci.yml:27`
- Problem: The tracked registry still has `* text eol=lf`. The new binary rejects it, so the existing CI step fails.
- Reproduce: `cargo run --locked --quiet -- check` exits 1 in the worktree and names the main registry. In a new Git repo with `.blt` and `AGENTS.md` from `git archive HEAD`, the same binary also exits 1. Changing only the rule in that copy makes `blt check` exit 0.
- Expected: The CI step passes in a fresh checkout without first repairing its tracked files. `blt check` still reports the old rule in registries that have not been moved to the new rule.

### lead-2 (P1) Removing the old rule can leave Git changing binary files

- Kind: normal use
- Where: `src/store.rs:79-86`, `SPEC.md:648-651`, `tests/cli.rs:345-363`
- Problem: When both rules are present, `blt init` drops the old line instead of replacing it in place. A rule between the two can then win. The tests put the two rules next to each other and miss this case.
- Reproduce: In a new registry, set `.blt/.gitattributes` to these three lines in order: `* text=auto eol=lf`, `*.jpg text`, `* text eol=lf`. Run `blt init --no-hooks`, then `blt check`; both pass. Add and commit a JPG with NUL and CR LF bytes under `.blt/docs/<id>/`, remove it, and check it out. `git check-attr text` says `set`, and the blob and checked-out file have LF in place of CR LF. In a control with the old line replaced in place, Git says `auto` and both keep the CR LF bytes.
- Expected: `blt init` puts the new rule in the old rule's place and keeps other lines as they were. The control case keeps all bytes in the JPG.

## Verified claims

- `tests/cli.rs:396-474` checks binary blob and checkout bytes, LF on text checkout, and the old rule as a control. A separate probe in a new repo confirmed the binary round trip with the default rule and reproduced lead-2 with mixed rules.
- `tests/cli.rs:223-392` checks the exact old line, other lines, a second `init`, `check` on old and new files, the `blt init` hint, and the rule in help, `SPEC.md`, and `README.md`. `src/store.rs:1246-1319` also checks LF, CR LF, and a line with no end. The named tests passed in the full Linux test runs.
- The Linux README gates passed: format, clippy, and both full test runs (571 passed, 1 ignored in each). `git diff --check` passed. The separate CI registry check failed as in lead-1.
- Previous decision D1: the Windows logs in `tmp/b162-win.qLEPgg/` record 154 tests passed on each toolchain, including Rust 1.89, and both focused CLI tests passed on Rust 1.89. Clippy finished and the format log has no output, as recorded in the handoff. The local archive SHA-256 matches the handoff, and all files in the archive match the worktree, including all 14 changed files. The final logs show that the test that failed when release files were missing now passes.
- There are no contract notes to check and no other auditor reports for round 03.
- No mutant was needed: no code or tests changed in this round, and the probes tested the binary behavior and the CI failure directly.

## Not verified

The Windows runs are recorded results from the handoff, not fresh runs in this audit. No new copy was sent.
