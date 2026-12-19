# Audit lead: B220, round 01

Code: matches the handoff (fingerprint checked by blt-loop). No other auditor reports.

## Findings

None.

## Contract notes

The handoff has `Contract notes: None`. The issue has no `Contract notes:` IDs. Nothing is missing.

## Verified claims

- Script (`packaging/release.sh` Gates step, read in the diff): runs `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` when `rustc --print target-libdir` gives an existing dir; else prints one line and goes on. Matches the contract. `set -eu` makes a clippy failure stop the script before `== Push main`.
- README step 2 names the command, the condition and the one-line skip. Agrees.
- Tests: `cargo test --locked --quiet --test cli release_script` — 15 passed. The three new tests (installed, not installed, clippy fails) assert the order, the exact line once, exit 1, no push and no `cargo test` or `gh run`.
- Real host: `rustc --print target-libdir --target x86_64-pc-windows-msvc` exits 0 and gives a dir; target is installed here. For a missing target, the `-d` test covers it (checked by the not-installed test).
- Mutant 1, Windows clippy made non-fatal (`|| true`): `release_script_stops_when_windows_clippy_fails` fails. Caught.
- Mutant 2, target check forced to "not installed": the installed test and the stops test fail. Caught.
- Mutant for the "exact line once" and "no Windows call" points: covered by the not-installed test; condition forced to "installed" is the inverse of mutant 2 and not run separately (the test asserts the absent call).
- Edge cases:
  - files missing/unreadable/empty: not used here, the change reads no file; the lib dir check is covered by the not-installed test.
  - tool failing mid-change: not used here, the script changes no files in Gates; `set -eu` stops it.
  - parallel work: not used here, no shared state added.
  - repository (submodules, renames, long history): not used here, no git use added.
  - system (other OS, case, long paths): not used here; tests are Linux-only like the other release tests; `rustc` stderr is silenced and failure leads to the skip line.
  - rerun or stop in the middle: not used here, Gates holds no state; a rerun runs the gates again.
- Gates: handoff says fmt, clippy (host and Windows) and full test pass; I ran the release tests only.

## Not verified

- Full test suite and clippy gates by me. Confirm with `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked`.
- Edge: `rustc` present but the toolchain prints a path that exists with no std (partial install). Not seen.

## Verdict

accepted
