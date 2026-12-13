# Audit: B129, round 41 (2)

## Verdict

no findings

## Code state

The worktree at /config/workspace/Billet-b129 matches the handoff fingerprint
(HEAD fd0a9f0476ec2781a778c64b6adb77674b9d8c77, diff 09cee7c48499, untracked
7eda44c192ed). `git status --porcelain` shows no file under `tmp/`.

## Findings

None.

## Verified claims

### D1 fix (component-aware path boundary)

- `path_same_or_inside` (src/loop/receive/preflight.rs:24) is
  `path == base || path.strip_prefix(base).is_ok()`. It is used at
  src/loop/receive/preflight.rs:1287 in `setup_workspace`, in place of
  `rw_real == self.main || rw_real.starts_with(&self.main)`.
- It matches the v1.5.0 shell reference (loop/bin/loop at v1.5.0,
  `receive_workspace`): equality refuses, a path below the checkout refuses,
  and a sibling whose name only starts with the checkout name does not.
  `Path::strip_prefix` compares whole path components, so `/work/repo-state`
  is not below `/work/repo`.
- New coverage: unit test `path_same_or_inside_respects_component_boundaries`
  (preflight.rs:1420), recorded golden `receive/state-boundary` (4 calls:
  sibling prefix for `--audit-only` and `--no-audit`, inside checkout, and
  equality), and CLI test `loop_receive_state_dir_path_boundary`
  (tests/cli.rs:40672).
- Ran and passed: `cargo test --locked -q
  path_same_or_inside_respects_component_boundaries` (1 passed) and
  `cargo test --locked -q loop_receive_state_dir_path_boundary` (1 passed).
- The golden `receive/state-boundary` is `source: recorded`, `ported: true`.
  Its expected output shows the sibling case failing later at `gh pr
  checkout` (not at the boundary), and the inside and equality cases
  refusing with "is inside the checkout".
- Note: the old code was already component-aware. `Path::starts_with`
  compares whole components in Rust; I probed that
  `/work/repo-state`.starts_with(`/work/repo`) is false. So this round does
  not change behavior; it makes the check explicit and adds the missing
  tests. The handoff says the same.

### Mutants

- One behavior point is new or changed in this round: the state-directory
  path boundary. Mutant: replaced `path.strip_prefix(base).is_ok()` with a
  lexical byte prefix (`path_bytes(path).starts_with(&path_bytes(base))`).
  In a copy of the repository in /tmp/mut-check, both the unit test and the
  CLI test fail against the mutant (the CLI test prints "the state
  directory .../owner-state/... is inside the checkout .../owner"). The
  tests catch the mutant. No other new or changed behavior point needs a
  mutant this round.

### Gates and suite

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0 (no warnings).
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D
  warnings`: exit 0.
- `cargo test --locked -q`: 13 lib, 45 blt-loop, 488 cli, 31 golden, 0
  failed.
- `cargo +1.89 test --locked -q`: 45 blt-loop, 488 cli, 31 golden, 0
  failed.

### macOS renamed_file claim

- `loop_contribute_again_replays_two_receives_past_adds_and_deletes_of_the_renamed_file`
  is byte-identical between main and the branch (diff empty).
- The three macOS failures in the logs are git operations in the test's
  owner repository (git push or git commit of `moved.txt`), before
  `receive 7` starts in round 1 of the test. Two ran at code 118b0b4
  (round 38, before the Stage 12 receive port); one ran at fd0a9f0. This
  supports the handoff's claim that Stage 12 does not cause them; they look
  like macOS host or git flakiness.

## Not verified

- Runtime of the new boundary tests on Windows and macOS was not run here.
  The navigator's round 41 remote notes record billet-win green (75 cli, 20
  golden) and billet-mac 466 cli ok with 1 failed (the renamed_file
  git-setup issue above, not the boundary tests).
- The clean-PATH CLI run in the handoff was not re-run here; the full CLI
  suite passed with the normal PATH.
