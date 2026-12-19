# Audit: B214, round 01 (lead)

## Verdict

accepted

## Code state

Code matches the handoff (HEAD 955eec3, diff b523b324bfdc).

## Findings

none

## Verified claims

- release.sh uses `--target-dir "$package_target"` (`target/package-check`) for `cargo package` (line 116) and `cargo publish` (line 151) and in both fallback messages: read in the diff.
- `cargo test --locked --test cli release_script -- --quiet`: ran, 12 passed. The tests assert the exact call strings with the target dir for both commands (`tests/cli.rs` ~31548).
- Other places: `git grep` shows `.github/workflows/release.yml:49` (last step of the `test` job, `build` job has its own runner) and the README (changed). `packaging/notes/v1.4.2.md` is a historical note. Accepted.
- Probes (handoff): not rerun; the mechanism is standard Cargo behavior and the change is small. Not rerun.
- Edge cases: missing/unreadable files, mid-change failure, parallel work, repo layout, other OS, rerun: not used here, because the change is a fixed flag in a script and the text of its tests; the path is relative to the repository root, where the script already runs.
- Mutants: none made. Auto mode blocked the copy of the repository. Points are covered by exact-string assertions that fail if the flag is dropped from either command.

## Not verified

- Handoff probes were not repeated. A rerun would confirm `cargo test` after `cargo package --target-dir` gives a new binary.
- No mutant run. A copy of release.sh without the flag on `cargo publish` should fail `release_script_publishes_to_crates_io_after_the_release`.
