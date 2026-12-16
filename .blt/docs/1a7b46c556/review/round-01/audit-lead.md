# Audit lead: B117, round 01

## Verdict

accepted

## Code state

Code matches the handoff (HEAD 8c59caa, diff 9bd69bf56d4a, untracked 6030da200a88). No other reports.

## Findings

None.

## Verified claims

- Full suite with colon TMPDIR (`tmp/lead:colon`, `cargo test --locked --quiet`): 14, 0, 48, 577 (1 ignored), 23 passed. Run by me.
- Test projects stay under TMPDIR: seen in the run (`billet-tests`, `billet-loop-golden` under the colon dir).
- Gates: `cargo fmt --check` and `cargo clippy -D warnings` pass (run by me).
- No `.billet-test-path-*` alias left after the run; git status shows only the expected files.
- Contract notes: handoff says None; nothing missing.

## First-round cases

- files missing/unreadable/empty: not used here, because the change only builds PATH aliases for existing dirs; the symlink failure path panics at once (`tests/test_paths.rs`, unwrap).
- tool failing mid-change: not used here, because test-only code and two small script lines.
- parallel work: checked by the colon run (tests in parallel threads share one locked alias table; no clash).
- repository (submodules, nesting): checked by the colon run; the sandbox `.git` boundary is covered by `loop_prompts`.
- system (other OS, case-insensitive FS): not used here, because non-Unix code is a pass-through (`cfg(not(unix))`); cannot run on this machine.
- run again or stopped: not used here, because alias dir names carry pid and a nonce; a killed run may leave an empty hidden dir (cleanup uses atexit).

## Mutants

- `src/loop/proposals.rs:21` return `true` for any `.git` dir (drop the HEAD check): `loop_prompts` fails (1 failed). Caught.
- `loop/install.sh:272` ignore `BLT_INSTALLED`, with colon TMPDIR: `release_install_alias_late_refusal_keeps_old_state` and `release_scripts_trust_only_published_checksums` fail. Caught.
- Test helper changes (`tests/test_paths.rs`): no mutant, because they are test code and the colon run is the evidence.

## Not verified

- Windows and macOS runs.
