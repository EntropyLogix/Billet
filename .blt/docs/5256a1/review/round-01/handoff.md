# Handoff: B88, round 01

## Summary

`work` (and `session one`) without `--profile` now takes the profile mapped to the agent of the session. `"default"` is a string (as before) or an object with keys `claude`, `codex`, `agy`, `*`. The `Profile:` header line says why.

## Changes

- `loop/bin/loop`: `LOOP_FILTER` accepts the object and names unknown agents, unknown profiles, non-text values, an empty object and other types. New `DEFAULT_FILTER` and `choose_roles` pick the profile (`--profile`, else agent entry, else `*`, else refuse). `new_run` stores `why=`. The `work` header prints `Profile: NAME (WHY)`. `PROFILES_FILTER` (`config --show`) marks `(default for AGENT, ...)`. Help of `work` updated.
- `loop/roles/supervisor.md`: tell the person the `Profile:` line before the first session.
- `loop/roles/config.md`, `loop/README.md`: the map, the fallback, the header and `--show` text. `session one` uses the default profile of its agent.
- `tests/cli.rs`: new test `loop_work_takes_the_default_profile_of_the_agent`; one old assertion changed (`Profile: lone (--profile)`, was the loop file path); one supervisor prose rule added.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 object or string `default` | `loop_work_takes_the_default_profile_of_the_agent`: map file works; string case `Profile: c (default)`; invalid cases (unknown agent, no profile, not text, `{}`, number) |
| 2 agent entry | same test: codex gives `x (default for codex)`, claude gives `c (default for claude)` |
| 2 `*` fallback, no entry | same test: `{"claude","*"}` with codex gives `x (default for *)` |
| 2 agent unknown | same test: no env, `*` gives `x (default for *)`; without `*` refusal "an agent that blt-loop cannot tell" |
| 2 refusal names agent and `Next:` | same test: exact message with `the agent codex` and `Next: ... blt-loop config ... --profile NAME` |
| 2 string default unchanged | same test; old tests pass |
| 3 header | same test: `Profile: x (default for codex)`, `Profile: c (--profile)`; attached run keeps the reason; supervisor rule asserted in `loop_work_*` supervisor prose test |
| 4 `config --show` map, check | same test: `Profile c (default for claude, *), rounds: 3`; validation messages as above. `config.md` text (not tested): agent-to-profile step |
| 5 docs | README, supervisor.md, config.md, help edited; supervisor rule tested; README and config.md not tested |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: all pass (214 cli tests, 11 lib)

## Disputed

- The header no longer shows the loop file path (`Profile: lone (/path)`), because the contract gives `Profile: codex (default for codex)`. The path is in `config --show`.
- `session one` also takes the default profile of its agent (shared `choose_roles`); the contract names only `work`.
- An empty `default` object is refused (`supervisor.default: no entry`); the contract is silent.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b88
Branch: b88-choose-the-work-profile-by-the-agent-that-runs-the-supervisor
Fingerprint: HEAD d737c68607265551ea34715e620eb138a3b718dd diff cf5464178a57 untracked e69de29bb2d1
