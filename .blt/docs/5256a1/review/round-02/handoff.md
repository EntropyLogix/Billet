# Handoff: B88, round 02

## Summary

Fixes D1, D2 and D3 of round 01. The refusal for no default profile now names only steps that fix the command that was run, and names the `*` entry when blt-loop cannot tell the agent. A run with no `why=` line shows the loop file path (as before this change), not `default`. Round 01 work is kept.

## Changes

- `loop/bin/loop:2976-2991` (`choose_roles`): the `Next:` line of the "no default profile" refusal depends on the caller and the agent. A third argument `one` marks `session one` (`loop/bin/loop:3556`).
  - `work`, agent known: `Next: the person runs blt-loop config to map the agent to a profile, or runs blt-loop work ID --profile NAME` (as in round 01).
  - `work`, agent unknown: `Next: the person runs blt-loop config to add a "*" entry, or runs blt-loop work ID --profile NAME`.
  - `session one`, agent known: `Next: the person runs blt-loop config to map the agent to a profile or to add a "*" entry`.
  - `session one`, agent unknown: `Next: the person runs blt-loop config to add a "*" entry`.
- `loop/bin/loop:3890-3896` (`role_work`): the `Profile:` reason is `why=`, else `file=` (the loop file path), else no reason in brackets.
- `tests/cli.rs` (`loop_work_takes_the_default_profile_of_the_agent`): new assertions for D1, D2, D3.
- No doc change: README, roles and help do not give these `Next:` lines or the old-run case.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `session one` refusal has no `work` | `tests/cli.rs:11075-11083`: `CODEX_THREAD_ID=t1`, `"default": {"claude": "c"}`, `invoke: here`; asserts the message ends with the whole line `\nNext: the person runs blt-loop config to map the agent to a profile or to add a "*" entry\n`. Also `tests/cli.rs:11084-11088`: no agent, ends with `\nNext: the person runs blt-loop config to add a "*" entry\n` |
| D1 `work` refusal keeps `--profile NAME` | `tests/cli.rs:11057-11066` (unchanged exact message, agent codex) and `tests/cli.rs:11067-11074` (agent unknown) |
| D2 unknown agent names `*` | `tests/cli.rs:11067-11074`: `work` with no agent variables and `{"claude": "c"}`; `assert_eq!` on the whole message, `Next: the person runs blt-loop config to add a "*" entry, or runs blt-loop work {id} --profile NAME` |
| D3 no false reason | `tests/cli.rs:11028-11034`: deletes `why=` from the run file, attaches with `work`, asserts `Profile: x (<loop file path>)`; then deletes `file=` too and asserts `Profile: x`. No `(default)` in either |
| Round 01 items 1-5 | unchanged; same test and the full suite pass (see Checks run) |

## Contract notes

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0, no output.
- `cargo test -q`: all pass (11, 214 and doc tests; 0 failed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b88
Branch: b88-choose-the-work-profile-by-the-agent-that-runs-the-supervisor
Fingerprint: HEAD d737c68607265551ea34715e620eb138a3b718dd diff 38f53466b418 untracked e69de29bb2d1
Change: 3782c90e5257a8ba4c1aa0adb0fdfaa4645440a4
