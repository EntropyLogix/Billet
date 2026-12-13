# Handoff: B129, round 41

## Summary

Fixed D1 from `round-40/decision.md` by extracting a component-aware `path_same_or_inside` check in `src/loop/receive/preflight.rs` with unit, recorded golden (`receive/state-boundary`), and CLI (`loop_receive_state_dir_path_boundary`) coverage, and checked the macOS `renamed_file` contribute test failures from the `2026-12-13 07:10:16 UTC` navigator note (not caused by Stage 12).

## Changes

- `src/loop/receive/preflight.rs`: added `path_same_or_inside(path: &Path, base: &Path) -> bool` (`path == base || path.strip_prefix(base).is_ok()`), replaced `rw_real == self.main || rw_real.starts_with(&self.main)` in `Receive::setup_workspace`, and added unit test `path_same_or_inside_respects_component_boundaries`.
- `tests/golden/loop/receive/state-boundary/{recipe,expected}.json`: recorded golden from `v1.5.0` (`ported: true`) covering sibling prefix (`work/repo-state`, both `--audit-only` and `--no-audit`), inside checkout (`work/repo/state`, `--audit-only`), and exact equality (`work/eq/blt-loop/receive`, `--audit-only`).
- `tests/cli.rs`: added `loop_receive_state_dir_path_boundary` covering sibling prefix (`--audit-only` and `--no-audit`), inside checkout, and exact equality.
- Uncommitted Stage 12 changes from round 40 remain in the worktree (`loop/bin/loop`, `src/loop/json.rs`, `src/loop/receive.rs`, `src/loop/receive/{audit,candidate,exec,preflight,take}.rs`, `tests/cli.rs`, `tests/loop_golden*`, `tests/golden/loop/receive/`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 component-aware check, sibling prefix, inside checkout, equality | `src/loop/receive/preflight.rs:24`, `src/loop/receive/preflight.rs:1287`, `src/loop/receive/preflight.rs:1420`; `tests/golden/loop/receive/state-boundary/recipe.json`; `tests/cli.rs:40672` (`loop_receive_state_dir_path_boundary`) |
| Stage 12 goldens (including `receive/state-boundary`) | `cargo test --locked -q`: `31 passed`, `0 failed` |
| Full CLI suite (normal and clean `PATH`) | `cargo test --locked -q`: `488 passed`; clean-`PATH` `cargo test --locked -q --test cli`: `488 passed`, `0 failed` |
| README, Windows Clippy, and Rust 1.89 gates | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, `cargo +1.89 test --locked -q`: all exited `0` |
| macOS `renamed_file` check (`2026-12-13 07:10:16 UTC` note) | Remote logs `tmp/remote/billet-mac-20261212-230118.log`, `230713.log`, `20261213-031142.log`, `031302.log`, `061752.log`; `tests/cli.rs:30364-30534` vs `main:tests/cli.rs:29120-29305` |

## Contract notes

- `rw_real` and `self.main` are `PathBuf`, so `std::path::Path::starts_with` was already component-based; replacing it with `path_same_or_inside` (`path == base || path.strip_prefix(base).is_ok()`) makes the boundary explicit and adds unit, recorded golden, and CLI coverage for sibling-prefix (`/work/repo-state`), inside-checkout (`/work/repo/state`), and equality (`rw_real == self.main`).
- Mutant checks on `path_same_or_inside` in temporary worktree `tmp/mut-check` (only `usage/no-args` and `receive/state-boundary` kept in `tmp/mut-check/tests/golden/loop/` so `loop_goldens` tested `receive/state-boundary`; `tmp/mut-check` removed afterward and `git status -s` clean of `tmp/`):
  1. Lexical prefix (`path == base || path_bytes(path).starts_with(&path_bytes(base))`): failed `path_same_or_inside_respects_component_boundaries` (`101`), `receive/state-boundary` call 0 (`101`), and `loop_receive_state_dir_path_boundary` (`101`).
  2. Equality only (`path == base`): failed `path_same_or_inside_respects_component_boundaries` (`101`), `receive/state-boundary` call 2 (`101`), and `loop_receive_state_dir_path_boundary` (`101`).
  3. Strict descendant only (`path.strip_prefix(base).is_ok_and(|rest| !rest.as_os_str().is_empty())`): failed `path_same_or_inside_respects_component_boundaries` (`101`), `receive/state-boundary` call 3 (`101`), and `loop_receive_state_dir_path_boundary` (`101`).
- macOS `renamed_file` failures (`tests/cli.rs:9859`, `30364-30534`) are not caused by Stage 12:
  1. Two of the three failures (`tmp/remote/billet-mac-20261212-230118.log` and `230713.log`) happened in round 38 at `118b0b4` plus Stage 11 (`--audit-only` only), before Stage 12 existed. `contribute_replays_two_receives_in_order` runs `receive 7` without `--audit-only`, so round 38 ran the `v1.5.0` shell script (`fd0a9f0:loop/bin/loop:11436-11449`).
  2. The same round 38 code passed on `billet-mac` both alone (`tmp/remote/billet-mac-20261213-031142.log`) and in a full run (`tmp/remote/billet-mac-20261213-031302.log`).
  3. `contribute_replays_two_receives_in_order` is unchanged from `main:tests/cli.rs:29120-29305`. All three failures (`230118`, `230713`, `061752`) happened in `round == 1` inside `f.owner` before round 1's `receive 7` started: `230713` failed in `f.commit_all(&f.owner, ...)` right after `git add -A` (`error: invalid object 100644 ... for 'moved.txt'`), and `230118` and `061752` failed in `f.owner_push()` (`git push`: `fatal: unable to read ...` / `error: Could not read ...`).
  4. Stage 12 `receive` waits synchronously for every child (`src/loop/receive/exec.rs:182-229`) in its own process group (`process_group(0)`), and no test changes process env/cwd or deletes paths outside its own `TestDir`. This points to `billet-mac` host/Git flakiness (as with `TooManyOpenFiles` in `074814` and `B160` on `main`), not a Stage 12 regression.

## Checks run

All checks below ran and passed after the final code edit and after removing `tmp/mut-check`:
- `cargo fmt --check`: exited `0`.
- `cargo clippy --locked --all-targets -- -D warnings`: exited `0`.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exited `0`.
- `cargo test --locked -q`: `lib` `13 passed`, `blt` `0 passed`, `blt-loop` `45 passed`, `tests/cli.rs` `488 passed`, `tests/loop_golden.rs` `31 passed`, `0 failed`.
- Clean-`PATH` `cargo test --locked -q --test cli` (verified `! command -v blt` and `! command -v blt-loop`): `488 passed`, `0 failed`.
- `cargo +1.89 test --locked -q`: `lib` `13 passed`, `blt` `0 passed`, `blt-loop` `45 passed`, `tests/cli.rs` `488 passed`, `tests/loop_golden.rs` `31 passed`, `0 failed`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD fd0a9f0476ec2781a778c64b6adb77674b9d8c77 diff 09cee7c48499 untracked 7eda44c192ed
