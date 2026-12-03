# Handoff: B76, round 02

## Summary

Fix of D1 from round 01: `blt-loop config ""` is now refused with
`blt-loop: usage: blt-loop config [--show]`, exit 2. The rest of the work
of round 01 is not changed.

## Changes

- `loop/bin/loop:1051`, `role_config`: the argument check is now
  `case $#:${1-} in`, with `0:` (no argument) and `1:--show`. Every other
  argument list, also one empty argument, goes to the refusal. Before, it
  was `case $* in ''`, which took `config ""` as `config`.
- `tests/cli.rs:15393`: `&["config", ""]` added to the refusal list in
  `loop_config_show_prints_the_settings`, next to `config --show x` and
  `config --shows`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `config ""` refused, exit 2 | `tests/cli.rs:15393` with `s.refused` → `loop_checked_refused` (`tests/cli.rs:7521`: `status.code() == Some(2)`, stdout empty, stderr has `blt-loop: usage: blt-loop config [--show]`); command `./loop/bin/loop config ""` in the worktree: stderr `blt-loop: usage: blt-loop config [--show]`, `exit=2` |
| D1: other forms still work | `config` and `config --show` in `loop_config_show_prints_the_settings` (`tests/cli.rs:15376`, `tests/cli.rs:15381`) pass; `config x` (`tests/cli.rs:10574`) and `config --show x`, `config --shows` (`tests/cli.rs:15391`) still refused |
| Contract items of round 01 | not changed; evidence as in `.blt/docs/9baacd/review/round-01/handoff.md`; the same tests pass in this round |
| Gates | see Checks run |

## Contract notes

No `Contract notes:` in the header.

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0, no output.
- `cargo test -q`: exit 0; all test results ok (11, 198 and the empty
  suites), 0 failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b76
Branch: b76-let-blt-loop-config-show-the-current-settings
Fingerprint: HEAD e48756ffa858345bd7d1019de4c7344081dbf43f diff f3fdfbf25eca untracked e69de29bb2d1
Change: d7f93c942ed26c4add8076e180f23070597daa6b
