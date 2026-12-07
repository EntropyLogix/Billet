# Audit: B114, round 03 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `ef57d5ea02bb6e67c23f8224878a974d43387122`,
diff `81a187f9e73f`, untracked `e69de29bb2d1`. The diff against the
branch base changes only `tests/cli.rs`. After the probes,
`git status --short --untracked-files=all` still lists only that file
in the issue worktree.

## Findings

None.

## Verified claims

- Round 02 D1: `loop_session_one_checks_the_loop_file_and_the_agents`
  passes under both `tmp/.../workspace-plain` and
  `tmp/.../workspace/bin/loop`. `tests/cli.rs:7722-7735` checks the exit
  code, empty stdout, expected text, and a `blt-loop: ` line prefix, not
  `bin/loop` anywhere in stderr. Lines 12459-12472 check the full
  refusal, including the skill path and `Next:` line.
- Registry isolation: `init_and_nested_discovery` passes under the
  worktree's `tmp/`. `tests/cli.rs:189-212` checks that `blt init` and
  child discovery work and that `blt init` in a child refuses to nest.
  In a direct probe with an outer registry, `blt init --no-hooks`
  refused to nest before the boundaries were added. With them,
  `blt ready` found no outer registry and found a local registry from
  a child once it was made.
- Round 01 D1: `loop_closer_refuses_a_registry_outside_the_repository`
  passes under `tmp/.../workspace:colon`. `tests/cli.rs:15166-15208`
  checks the full refusal and that it changes nothing. In the direct
  probe, Git 2.43.0 found the outer checkout before the boundaries
  were added. With them, `git rev-parse --show-toplevel` exited 128 on
  paths with a space or a colon. After `git init` inside the project,
  Git printed the new checkout path.
- Round 01 D2: After `init_and_nested_discovery` ran in a fresh
  `TMPDIR`, `find "$TMPDIR/billet-tests" -mindepth 1 -print -quit`
  printed nothing. `tests/cli.rs:27-57` makes a new run root, removes
  only that root on normal drop, and skips removal on panic.
  `tests/cli.rs:7684-7688` still keeps paths that tests ask to keep.
- With `CARGO_NET_OFFLINE=true`, `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets --quiet -- -D warnings`, and
  `git diff --check` pass. `cargo test --locked --quiet` passes with
  default `TMPDIR` and with a new `tmp/.../workspace/bin/loop`.
  `cargo +1.89 test --locked --quiet` passes with default `TMPDIR`.
  Each full run passes 13 unit and 290 CLI tests.
- B117: The built CLI test binary passes `loop_review_loop` in
  `tmp/.../workspace` and fails it in `tmp/.../workspace:colon`. At
  `tests/cli.rs:7726`, `Next:` names the script path, not `blt-loop`.
  A shell probe finds the shim through `PATH` without a colon in
  its path (exit 0) but not with a colon (exit 127). This is separate
  from the Git isolation check, which passes in both paths.
- No `Contract notes:` IDs were listed. No mutants: the changed
  assertion checks message text, and direct probes check isolation.
  No product code changed.

## Not verified

- Checks ran on Linux only. No full suite run with a colon in
  `TMPDIR`; the single failing test reproduces B117.
