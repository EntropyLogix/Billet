# Audit: B88, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B88` printed `Code: matches the handoff (HEAD d737c68607265551ea34715e620eb138a3b718dd diff cf5464178a57 untracked e69de29bb2d1)`. I read `git diff` in `/config/workspace/Billet-b88` (all changes not committed, no new files).

## Findings

### lead-1 (P3) The refusal for an agent that blt-loop cannot tell says to map that agent

- Where: `loop/bin/loop:2976-2980` (`choose_roles`).
- Problem: with no agent (`own_agent` prints nothing) and no `*` entry, the `Next:` step says "map the agent to a profile". There is no agent to map: only a `*` entry (or, for `work`, `--profile NAME`) fixes it. The contract (point 2) wants a `Next:` step for the refusal.
- Reproduce: probe project, loop file `"default": {"claude": "c"}`, profiles `c` and `x`, no `CLAUDECODE`, `CODEX_THREAD_ID`, `ANTIGRAVITY_AGENT`; run `blt-loop work B1`. Output:
  `blt-loop: the loop file .../loop.json has no default profile for an agent that blt-loop cannot tell: "supervisor.default" has no entry for it and no "*" entry.`
  `Next: the person runs blt-loop config to map the agent to a profile, or runs blt-loop work B1 --profile NAME`, exit 2.
- Expected: when blt-loop cannot tell the agent, `Next:` names the `*` entry (with `blt-loop config`), not mapping the agent; `work` may keep `--profile NAME`. A test asserts the whole `Next:` line of this case.

### lead-2 (P3) A run with no `why=` line shows the reason `default`

- Where: `loop/bin/loop:3880` (`role_work`).
- Problem: a run file made before this change has no `why=`. When `work` attaches to it, the header prints `(default)`, also when that run was started with `--profile`. The supervisor gives this line to the person (`loop/roles/supervisor.md:18-19`), so the person gets a wrong reason.
- Reproduce: probe project, loop file `{"claude": "c", "codex": "x"}`; `CODEX_THREAD_ID=t1 blt-loop work B1 --profile c` (header `Profile: c (--profile)`); delete the `why=` line from the run file (as a run of the old version has); `CLAUDECODE=1 blt-loop work B1` prints `Run:   attached ...` and `Profile: c (default)`.
- Expected: with no `why=` in the run file, the header gives no reason it does not know (for example the loop file path, as before this change). A test asserts it.

## Verdicts on other reports

| Finding | Verdict | Reason |
| --- | --- | --- |
| 2-1 (P3) `session one` refusal gives a `Next:` step for `work` | accepted | reproduced: `CODEX_THREAD_ID=t1 blt-loop session one B1 dev` with `{"claude": "c"}` prints `Next: ... or runs blt-loop work B1 --profile NAME`, exit 2. `session one` has no `--profile`, and the second argument of `choose_roles` is not used for this refusal. |

## Verified claims

Gates (run by me in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0, no output; `cargo test --locked -q`: 11 lib and 214 cli tests pass.

- 1, `default` as object or string: `LOOP_FILTER` (`loop/bin/loop:2826-2840`); test `loop_work_takes_the_default_profile_of_the_agent` asserts the unknown agent, unknown profile, not a text, `{}` and `3` messages. Read.
- 2, agent entry, `*`, refusal, string: `DEFAULT_FILTER` (`loop/bin/loop:2848-2853`), `choose_roles` (`loop/bin/loop:2969-2984`). Mutants, run in a copy against the new test only: L1 (string branch of `DEFAULT_FILTER` dropped): caught; L2 (`*` used only when the agent is known): caught. Auditor 2 reports 10 more mutants caught; I did not run them again.
- 2, `session one` with a map entry (not verified by auditor 2): probe, `{"claude": "c", "codex": "x"}`, `CODEX_THREAD_ID=t1 blt-loop session one B1 dev` printed `Started: 01-dev (codex, m, high)`: it takes the codex profile `x`.
- 3, header: `Profile: c (--profile)` and `Profile: x (default for codex)` seen in the probe and asserted in the test; attached run keeps its reason (test). Supervisor rule `loop/roles/supervisor.md:18-19`, asserted at `tests/cli.rs:10877`. Gap: lead-2.
- 4, `config --show`: probe printed `Profile c (default for claude), rounds: 3` and `Profile x (default for codex), rounds: 3`, `Problems: none`. Asserted in the test for `(default for claude, *)`.
- 5, documents: read the diff of `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/config.md` and the `work` help (`loop/bin/loop:47-48`). They match the code and are short Basic English. No mutants: text.
- Contract notes: the contract has no `Contract notes:` IDs; the handoff says `None.`

## Not verified

- An agent `agy` with a map: no test or probe sets `ANTIGRAVITY_AGENT=1`. `own_agent` is unchanged (`loop/bin/loop:3028-3036`) and `DEFAULT_FILTER` uses its output the same way as for `codex`, so a probe with `ANTIGRAVITY_AGENT=1` and an `agy` entry would confirm it.
