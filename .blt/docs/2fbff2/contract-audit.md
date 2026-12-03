# Contract audit: B67

## Verdict

no findings

## Findings

None. Round 3: the contract now has the answers to round 1 (CA1-CA5) and
round 2 (CA1-CA2); each answer is in the contract text, not only in
`architecture.md`.

## Sources

- Contract: `blt show B67`; `.blt/docs/2fbff2/architecture.md`;
  `AGENTS.md`.
- Code read: `loop/bin/loop` (`LOOP_FILTER`, `own_agent`, `skill_file`,
  `agent_problems`, `launch`, `session_run`, `session_start`,
  `session_answer`, `session_probe`, `role_work`, `role_config`);
  `tests/cli.rs` (`loop_command`, `Supervised::new`, `install_skill`,
  `Supervised::command`); `loop/roles/config.md`, `loop/roles/supervised.md`,
  `loop/README.md` (loop file and role sessions), `README.md` (Antigravity
  and blt-loop parts), `loop/install.sh`, `loop/SKILL.md`.
- Every place in `loop/bin/loop` that names only `claude` and `codex`
  (grep) is named by the contract: the loop file error, `own_agent`, the
  skill check, `launch`, the `sid` for `claude`, the `call=` line, the
  `session answer` refusal, the probe refusal. The docs that name only
  `claude` and `codex` (`loop/README.md:105`, `:119`, `:127`;
  `loop/roles/config.md:42`) are in the Docs part and the `config.md` line.
- Real runs of `agy` 1.5.22 with `--output-format stream-json
  --dangerously-skip-permissions --add-dir DIR -p TEXT`, in a temporary
  directory outside the repository (the person allowed this mode in this
  session):
  - the first line is `{"event":"init","conversation_id":...}`, the last is
    `{"event":"result",...}`, exit 0;
  - `--conversation ID` resumes the same conversation (the same id, and it
    knew its earlier answer);
  - with `ANTIGRAVITY_AGENT=1` and `ANTIGRAVITY_CONVERSATION_ID` of another
    conversation in the environment (as in role sessions started by a
    supervisor in `agy`), `agy -p` made a new conversation and did not see
    the other one;
  - with a `HOME` where only `~/.gemini/config/skills/` had a test skill,
    `-p "/zeta-marker"` ran that skill. So the `agy` CLI reads that
    directory too, and the contract's skill check (either directory is
    enough) does not accept a place that `agy` does not read.

## Not verified

- The question and answer path and `dev` in the linked worktree in a real
  `work` run: the contract makes them part of the real run in the review.
- `agy` as the supervisor (`session wait` in the `agy` shell tool): out of
  the real run by decision 11; only the fake-agent tests cover that path.
- A run in a directory that is not in `trustedWorkspaces`: not checked
  here; the review names it.
