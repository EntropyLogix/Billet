# Handoff: B180, round 01

## Summary

All three tests no longer depend on macOS-only behavior: the rebase
sequence editor works with GNU and BSD `sed`, the non-UTF-8 file name check
skips with a message when the file system refuses the name, and the
PowerShell installer test serves a release archive for both Windows CPU
targets that `install.ps1` selects. Product code did not change.

## Changes

- `tests/cli.rs` (`loop_accept_refuses_git_operations`): the sequence editor
  runs `sed 's/^pick/edit/' "$1"` to a temporary file and moves it back.
  It no longer uses `sed -i`, whose suffix rule differs between GNU and BSD.
- `tests/cli.rs` (`loop_fingerprint_escapes_untracked_names`): both writes
  of non-UTF-8 names are checked. On an error the test prints that the file
  system refuses names that are not UTF-8 and returns. Otherwise it keeps
  the current warning and fingerprint assertions.
- `tests/cli.rs` (`powershell_install_script_validates_alias_before_writes`):
  stages, hashes, and serves archives for `x86_64-pc-windows-msvc` and
  `aarch64-pc-windows-msvc`, not only x86_64.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Test 1: portable `sed` edit | `loop_accept_refuses_git_operations` (`tests/cli.rs:44921`, editor at lines 44964-44969) uses POSIX `sed 's/^pick/edit/' "$1" > "$1.tmp"` and `mv`. Targeted test passed on Linux with GNU `sed`; BSD behavior is from the command form, not a local run. macOS CI is not verified locally. |
| Test 2: skip refused non-UTF-8 names | `loop_fingerprint_escapes_untracked_names` (`tests/cli.rs:45107`, writes at lines 45117-45125) catches the write error, prints "the file system refuses names that are not UTF-8 (...); skipping the untracked name escape check", and returns. Targeted test passed on Linux and checks both warnings as before. APFS refusal was not run locally; macOS CI is not verified locally. |
| Test 3: cause of the macOS 404 | `install.ps1:24-30` maps `RuntimeInformation.OSArchitecture`: `X64` to `x86_64-pc-windows-msvc` and `Arm64` to `aarch64-pc-windows-msvc`. `macos-latest` is ARM64, so `$archive` is `blt-9.9.9-aarch64-pc-windows-msvc.zip`. The old test staged only the x86_64 archive and its server returned 404 for any other path; the first failing case is `Legacy` because it runs first. `install.ps1` is a Windows installer and its mapping is correct, so the cause is the test fixture. The test (`tests/cli.rs:27540`, fixture at lines 27545-27584, server at lines 27612-27615) now creates both archives, both `SHA256SUMS` lines, and both server paths. Targeted test passed on Linux with `pwsh` 7.6.4. macOS CI is not verified locally. |
| Done when 1: three tests pass on macOS, Ubuntu, Windows | Local Linux `cargo test --locked --quiet`: all three targeted tests passed and the full suite passed. macOS and Windows are not verified locally; the code reasons are above and the CI run after merge gives the proof. |
| Done when 2: handoff gives the cause of test 3 | Test 3 row above gives the cause with code and fixture references. |
| Done when 3: README gates pass | See `Checks run`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 lib, 47 blt-loop, 576 passed (1 ignored) cli, 23 prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- Targeted `cargo test --locked --quiet --test cli` for `loop_accept_refuses_git_operations`, `loop_fingerprint_escapes_untracked_names`, and `powershell_install_script_validates_alias_before_writes`: exit 0.
- Not run: macOS APFS and BSD `sed`; native Windows CI.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b180
Branch: b180-fix-three-tests-that-fail-on-macos-ci
Fingerprint: HEAD e6ad325698b5096354214e44998a1d7915c1348b diff 6b4b3151500a untracked e69de29bb2d1
Change: 343e92804bcbc6d8c641db72230ebeeafc78ae42
Change base: e6ad325698b5096354214e44998a1d7915c1348b
Change tree: f68221c4204e05c146eb2537d63052aeeae120a1
