# Handoff: B218, round 01

## Summary

`loop/install.sh` from a checkout now installs a `blt-loop` built from that
checkout. It checks the source path reported by each `blt-loop` next to `blt`
on `PATH` and skips one that is not that build. When a local build artifact
exists, it also checks the binary matches it. If it finds no such pair, it
refuses, names the `blt-loop` it found, and prints a `Next:` line.

## Changes

- `src/loop/main.rs`: add internal `BLT_LOOP_INTERNAL=1 blt-loop __source`,
  which prints the manifest directory of the build.
- `loop/install.sh`: find a `blt` and `blt-loop` pair on `PATH` with the
  checkout version whose `blt-loop` reports this checkout's source path and,
  when a local build artifact exists, matches that artifact. Refuse with the
  found file and a `Next:` line otherwise. Use the same lookup for uninstall
  and remove-alias.
- `loop/README.md`, `README.md`: describe the checkout install behavior.
- `tests/cli.rs`: add `loop_install_refuses_an_old_blt_loop_from_a_checkout`
  and isolate `loop_install_checks_the_blt_loop_next_to_blt` from other `blt`
  entries on `PATH`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| From a checkout, install the `blt-loop` built from this checkout, or refuse and name the found file with a `Next:` line | `loop_install_refuses_an_old_blt_loop_from_a_checkout` (`tests/cli.rs:33491`): PATH has an older `blt`/`blt-loop` pair of the same version first and the checkout pair second. With only the older pair it exits 1, names `older/blt-loop`, prints a `Next:` line, and writes no skill. With both pairs it exits 0, does not run the older pair, and copies the checkout `blt-loop` bytes to `.agents/skills/blt-loop/bin/loop`. The older `blt-loop` delegates `--version` and `__source` to the checkout binary, so the test also checks the build-artifact comparison. |
| Missing or wrong `blt-loop` beside `blt` still refuses | `loop_install_checks_the_blt_loop_next_to_blt` (`tests/cli.rs:33445`) passes: it refuses a missing sibling, a `999.0.0` `blt-loop`, and a `999.0.0` `blt`. |
| Install text in `loop/README.md` agrees | `loop/README.md:1041` says a clone looks for a `blt-loop` built from that checkout next to `blt` on `PATH`, ignores one that was not built from the checkout even with the same version, and refuses with the found file and a `Next:` line. `README.md:156` agrees. |
| Uninstall and remove-alias from a checkout use the same built-from-checkout lookup | `loop_install_and_uninstall` and `loop_install_uninstall_without_blt_on_path_from_checkout` pass; `resolve_removal_binary` falls back to the installed skill binary when no such pair exists. |
| Gates | `cargo fmt --all -- --check`, `sh -n loop/install.sh`, `sh -n install.sh`, `git diff --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and `cargo test --locked --quiet` all exited 0. The full test run had 14 + 83 + 805 + 23 passing tests and 1 ignored. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `sh -n loop/install.sh`, `sh -n install.sh`, `git diff --check`: exit 0
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b218
Branch: b218-refuse-to-install-an-old-blt-loop-from-a-checkout
Fingerprint: HEAD 913c69a36676c83cf69cad70671142538bad0925 diff 47d500477da5 untracked e69de29bb2d1
