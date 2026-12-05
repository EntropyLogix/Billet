# Archive: B88

## Work

`blt-loop work ID` without `--profile` now takes the profile of the agent of its session. `"supervisor"."default"` is a string (as before) or an object that maps `claude`, `codex`, `agy` and `*` to profiles: own entry, else `*`, else a refusal that names the agent and a `Next:` step. `session one` uses the same rule; its `Next:` names only `blt-loop config`. With no known agent, `Next:` names the `*` entry. The `work` header prints `Profile: NAME (WHY)`, for example `(default for codex)` or `(--profile)`; a run with no `why=` line shows the loop file path. `config --show` marks `(default for AGENT, ...)`; the loop file check names unknown agents, unknown profiles, non-text values, `{}` and other types. Changed `loop/bin/loop`, `loop/README.md`, `loop/roles/supervisor.md` (tell the person the `Profile:` line first), `loop/roles/config.md`, the `work` help and `tests/cli.rs`. Accepted in round 02.

## Decisions

None. The person changed no contract point.

## Rejected points

- No loop file path in the `Profile:` header: point 3 gives the form `Profile: codex (default for codex)`; the path is in `config --show`.
- `{"claude": ""}` gives `not a text`, `""` gives `no profile named ""`: same rule as the profile fields; the check still names the problem.

## Commits

2212120 Choose the work profile by the agent that runs the supervisor

## Full documents

Full documents commit: c2d6280dba1058a580aef416422992bcb57b4df3
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/review/round-01/audit-2.md'
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/review/round-01/audit-lead.md'
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/review/round-01/decision.md'
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/review/round-01/handoff.md'
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/review/round-02/audit-2.md'
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/review/round-02/audit-lead.md'
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/review/round-02/decision.md'
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/review/round-02/handoff.md'
git show 'c2d6280dba1058a580aef416422992bcb57b4df3:.blt/docs/5256a1/sessions.jsonl'
