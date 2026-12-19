# Handoff: B218, round 02

## Summary

`loop/install.sh` now uses the reported `__source` path as the proof that a
`blt-loop` was built from the checkout. It no longer compares bytes with
`target/`. The older same-version pair in the test now reports another
`__source` path and is refused, and a new test accepts a checkout build whose
bytes differ from the `target/debug` artifact.

## Changes

- `loop/install.sh`: remove `artifact_matches` and the `cmp`/`target/` check
  from `checkout_built`. It checks only that the reported source path equals
  the checkout root.
- `tests/cli.rs`: in `loop_install_refuses_an_old_blt_loop_from_a_checkout`
  (`tests/cli.rs:33491`), the older `blt-loop` reports another `__source`
  directory and is refused; with the checkout pair later on `PATH`, the
  checkout pair is installed. Add
  `loop_install_accepts_a_checkout_build_that_differs_from_target`
  (`tests/cli.rs:33552`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Fixed lead-1 (P1): a checkout build must not be refused because another build in `target/` differs. Case group: cargo install after `cargo test`; any release build with a debug build present; `CARGO_TARGET_DIR` set to another place. | `loop/install.sh:42` `checkout_built` now returns only the source-path comparison; no `cmp` or `target/` lookup remains. `loop_install_accepts_a_checkout_build_that_differs_from_target` (`tests/cli.rs:33552`) installs a checkout build whose bytes differ from `target/debug/blt-loop` and asserts exit 0 and the installed bytes. Probe in `tmp/b218probe` (removed): release build in a separate target dir, `cmp` against existing `target/debug/blt-loop` differed (exit 1), `loop/install.sh --codex` exited 0 and installed bytes equal that release binary. `cargo install --path . --locked` into a temp root after the debug build also exited 0 and installed bytes equal the installed `blt-loop`. |
| Fixed lead-2 (P2): add a test where the older `blt-loop` reports another `__source` and is refused, failing when the source check is removed. | `loop_install_refuses_an_old_blt_loop_from_a_checkout` (`tests/cli.rs:33491`) creates `older/blt-loop` with the same version that prints `other/` for `__source`. With only `older` on `PATH`, it asserts exit 1, names `older/blt-loop`, prints a `Next:` line, writes no skill, and does not run `older/blt-loop`. Mutant probe: replaced `[ "$reported" = "$checkout_root" ]` in `loop/install.sh` with `true`; `cargo test --locked --quiet --test cli loop_install_refuses_an_old_blt_loop_from_a_checkout` failed (test exit 101, install exit 0). |
| Contract: from a checkout, install the `blt-loop` built from this checkout, or refuse and name the found file with a `Next:` line. | `loop_install_refuses_an_old_blt_loop_from_a_checkout` (`tests/cli.rs:33491`) and `loop_install_accepts_a_checkout_build_that_differs_from_target` (`tests/cli.rs:33552`) pass. With `older` and `newer` on `PATH`, the install exits 0, does not run `older/blt-loop`, and copies the checkout `blt-loop` bytes to `.agents/skills/blt-loop/bin/loop`. |
| Done when: a test has two `blt` and `blt-loop` pairs of the same version on `PATH`, the older first, and the script does not install the older one silently. | `loop_install_refuses_an_old_blt_loop_from_a_checkout` (`tests/cli.rs:33491`): `older/blt` and `newer/blt` both report `blt <version>`, and both `blt-loop` programs report `blt-loop <version>`. `older` comes first on `PATH`. |
| Done when: the install text in `loop/README.md` agrees. | `loop/README.md:1044` says a clone looks for a `blt-loop` built from that checkout next to `blt` on `PATH`, ignores one not built from the checkout even with the same version, and refuses naming the found `blt-loop` with a `Next:` line. `README.md:157` agrees. |
| Missing or wrong `blt-loop` beside `blt` still refuses. | `loop_install_checks_the_blt_loop_next_to_blt` (`tests/cli.rs:33445`) passes. |
| Uninstall and remove-alias from a checkout use the same built-from-checkout lookup. | `loop_install_and_uninstall` and `loop_install_uninstall_without_blt_on_path_from_checkout` pass in `cargo test --locked --quiet --test cli loop_install` (15 passed). |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `sh -n loop/install.sh`, `sh -n install.sh`, `git diff --check`: exit 0
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0
- `cargo test --locked --quiet --test cli loop_install`: 15 passed, exit 0
- `cargo test --locked --quiet`: exit 0 (14, 0, 83, 806 passed with 1 ignored, 23, 0, 0)
- Mutant probe in `loop/install.sh` (`[ "$reported" = "$checkout_root" ]` -> `true`): `loop_install_refuses_an_old_blt_loop_from_a_checkout` failed, as required by lead-2.
- Lead-1 probes in `tmp/b218probe` (removed): release build and `cargo install --path . --locked` both installed with exit 0 although `target/debug/blt-loop` existed and differed.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b218
Branch: b218-refuse-to-install-an-old-blt-loop-from-a-checkout
Fingerprint: HEAD 913c69a36676c83cf69cad70671142538bad0925 diff f054034e8d68 untracked e69de29bb2d1
Change: 4634cb7a6ddffb5054989662b61f12af40a0cff6
Change base: 913c69a36676c83cf69cad70671142538bad0925
Change tree: 0f188a5c395d34e4044339cd655d8f7e2456c7b1
