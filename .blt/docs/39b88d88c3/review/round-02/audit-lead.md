# Audit: B119, round 02 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `b19c6a7374664ee89cd2dd25374d0a289cf2ea87`,
diff `25deb11d1a5f`, no untracked files. I read the diff from the merge
base in `Billet-b119`, including the worktree changes.

## Findings

None.

## Verified claims

- Round 01 D1 is done. `src/loop/version.rs:170-198` ignores write
  errors for both warnings. `src/loop/main.rs:182-185` still runs the
  command. The test at `tests/cli.rs:25325-25333` checks exit 0 and
  unchanged stdout with stderr on `/dev/full`, for older and newer
  `blt`. In a separate probe, `/dev/full` returned `ENOSPC` and `flow`
  still gave the same stdout and exit 0 in both cases. A pipe with no
  reader gave the same result.
- The CLI test at `tests/cli.rs:25160-25229` checks the older, equal,
  and newer cases, including the exact path and install `Next:` line.
  It checks that stdout and exit codes 0 and 2 do not change. A probe
  reversed the order of two `blt` stubs on PATH. The warning named
  the older stub when it came first and was absent when the equal
  stub came first. The probe also checked the newer warning, a
  prerelease, build data, and missing, failed, or bad version output.
- `cargo test --locked --quiet --test cli loop_warn` passed both
  tests. All README gates passed: `cargo fmt --all -- --check`,
  `cargo clippy --locked --quiet --all-targets -- -D warnings`,
  `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet`.
  Each full suite had 575 passes and one ignored test.
  `git diff --check` passed. The probes and gates left git status
  unchanged.
- No mutants this round. The new test covers D1, which I checked by
  a direct probe. The other behavior tests did not change this round.
- `blt show B119` lists no contract note IDs. `Contract notes` in
  the handoff says `None.`

## Not verified

- I ran the probes on Linux with stubs, not on macOS or Windows or
  with Homebrew. Run the PATH and version cases there to check them.
