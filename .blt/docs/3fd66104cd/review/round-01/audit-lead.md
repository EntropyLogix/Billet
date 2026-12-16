# Audit: B180, round 01 (lead)

## Verdict

accepted

No code change is needed. lead-1 is closed: the navigator ran the remote tests (see its note on B180).

## Code state

The code matches the handoff (HEAD e6ad325, diff 6b4b3151500a). Only `tests/cli.rs` changed. No product code changed.

## Findings

### lead-1 (P3, closed) No Mac and Windows run in the handoff

Closed: `tmp/remote/billet-mac-20261216-154025.log` shows the three B180 tests `ok` on macOS (lines 149, 330, 583). `tmp/remote/billet-win-20261216-154025.log` has no failure. The one macOS failure, `output_with_limit_stops_child_that_keeps_stdout_open`, is B164 code and is recorded as B181, not a B180 finding.

- Kind: normal use
- Where: handoff, "Checks run"; `tmp/remote/` in the main checkout
- Problem: the navigator note on B180 asks the developer to run `tmp/remote-test.sh billet-mac` and `billet-win` on the worktree and to put the result in the handoff. The handoff has no such run. `tmp/remote/` has no log dated 20261216.
- Reproduce: `ls tmp/remote | grep 20261216` gives nothing.
- Expected: logs of both runs, or the person's word that CI after the merge is enough. I did not run them: the script sends the repository to other machines, and that needs the person's explicit yes.

## Verified claims

- Test 1 (sed): diff read. The editor script uses `sed 's/^pick/edit/' "$1" > "$1.tmp"` and `mv`: POSIX, no `-i`. Test passes on Linux (ran it). BSD behavior: not run.
- Test 2 (non-UTF-8 names): diff read. A write error prints a message and returns; otherwise the assertions at `tests/cli.rs:45130` are unchanged. Test passes on Linux (ran it). APFS: not run. Other non-UTF-8 uses (`tests/cli.rs:6568`, `46338`, `46804`, `tests/loop_prompts.rs:2045`) are arguments or in-memory, not file names; macOS CI did not list them as failing.
- Test 3 (cause): `install.ps1:21-26` maps X64 to x86_64 and Arm64 to aarch64. The old fixture served only x86_64 and answered 404 otherwise; macos-latest is ARM64. The new fixture stages, hashes and serves both targets. Test passes on Linux with `pwsh` (ran it). Cause given in the handoff: yes. Product code unchanged: `git diff main --stat` shows only `tests/cli.rs`.
- Gates: `cargo fmt --check` exit 0 (ran it). The handoff reports clippy and the full suite; I ran the three targeted tests only.
- Mutants: none. The contract points are about tests and the cause; there is no product behavior to mutate.
- First-round cases: missing, unreadable or empty files, failure in the middle, parallel work, submodules, renames: not used here, because the change is three test bodies with temporary directories. Another OS and case-insensitive file system: not run (no local Mac); covered by lead-1. A run started again: the tests use fresh temporary directories (`dir(...)`).

## Not verified

- macOS (BSD `sed`, APFS, ARM64 `pwsh`) and Windows runs. They are confirmed by the remote runs (lead-1) or by CI on main after the merge.
- Whether `Legacy` is the only mode that downloads on macOS. After the fix, other modes may use other paths. Confirmed by a Mac run.
