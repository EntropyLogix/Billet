# Decision: B88, round 01

## Verdict

changes needed

## Changes

### D1 (P3) The `session one` refusal names only steps that fix `session one`

- Change: when `session one` has no default profile for its agent, its `Next:` step names `blt-loop config` (map the agent, or add a `*` entry), and not `work ... --profile NAME`. The refusal of `work` keeps `--profile NAME`.
- Where: `loop/bin/loop:2979-2980` (`choose_roles`), called from `loop/bin/loop:3546` (`session_one`); `tests/cli.rs`.
- Done when: `CODEX_THREAD_ID=t1 blt-loop session one ID dev` with `"default": {"claude": "c"}` refuses with a `Next:` line that has no `work`; a test asserts the whole `Next:` line. Source: 2-1.

### D2 (P3) The refusal for an agent that blt-loop cannot tell names the `*` entry

- Change: when blt-loop cannot tell the agent and there is no `*` entry, `Next:` says to add a `*` entry with `blt-loop config` (for `work`, also `--profile NAME`), not to map the agent.
- Where: `loop/bin/loop:2976-2980`; `tests/cli.rs` (`loop_work_takes_the_default_profile_of_the_agent`).
- Done when: `blt-loop work ID` with no agent variables and `{"claude": "c"}` prints a `Next:` line that names `*`; a test asserts the whole line. Source: lead-1.

### D3 (P3) No false reason for a run with no `why=`

- Change: when the run file has no `why=` line, the `work` header gives no reason it does not know (for example the loop file path, as before this change), not `default`.
- Where: `loop/bin/loop:3880` (`role_work`); `tests/cli.rs`.
- Done when: a test makes a run, deletes its `why=` line, attaches with `work`, and asserts the `Profile:` line has no `(default)`. Source: lead-2.

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff "Disputed": header has no loop file path | kept: contract point 3 gives the header form `Profile: codex (default for codex)`; the path is in `config --show`. |
| Handoff "Disputed": `session one` takes the default profile of its agent | kept: with point 1, `"default"` can be an object, so `session one` must pick one entry; the agent's entry, then `*`, is the same rule as `work`. Probe confirmed it. No contract change. |
| Handoff "Disputed": `{}` is refused | kept: an empty map gives no profile to any agent; the check names it, as point 4 asks. No contract change. |

## Decided by the person

Nothing. No contract point changed; the person did not see this session.

## Sources

- `.blt/docs/5256a1/review/round-01/handoff.md`
- `.blt/docs/5256a1/review/round-01/audit-2.md` (finished)
- `.blt/docs/5256a1/review/round-01/audit-lead.md`
