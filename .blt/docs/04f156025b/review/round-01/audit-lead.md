# Audit lead: B213, round 01

Code: matches the handoff (HEAD e51b2fc, diff 1768d8cbc8ea).
Other reports: none. Contract notes: none in the handoff, none missing.

## Findings

none

## Verified claims

- Clean step before gates: diff shows `cargo clean -p blt` at `packaging/release.sh:111`, before `cargo fmt --check`. `set -eu` is on line 2, so a failed clean stops the script. Test `release_script_refuses_before_network` passes (12 release_script tests pass, run by me).
- Failed clean stops the script: test writes `clean-fails`, asserts exit 1 and calls `gh auth status`, `cargo clean -p blt` only. Checked by reading the assertions and running the test.
- Cause: documented in the handoff (package verify build shares `target`, rewrites the fingerprint to `target/package/...`). Not reproduced by me; it is a claim with named files and a probe. It fits the issue text (old binary after a source change). Cause is in Cargo, so no repository fix is needed.
- Gates: `cargo fmt --all -- --check` ok. Clippy and the full suite: not rerun; the handoff claims exit 0 and the changed test passes.
- Mutant: remove the clean line (copy in a temp dir) -> `release_script_refuses_before_network` fails. Caught.
- Edge cases: files, failing tool mid-change, parallel work, repository layout, other OS/git, rerun: checked by the failed-clean test or not used here, because the change is one command in a script with `set -eu`; `cargo clean -p` on a missing target dir is a no-op in Cargo (not probed).

## Not verified

- Cargo cause by own probe. A new crate that runs `cargo package`, edits a source, then `cargo test` would confirm.

## Verdict

accepted
