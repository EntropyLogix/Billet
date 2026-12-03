# Contract audit: B65

## Verdict

no findings

## Findings

None.

## Sources

Eighth contract audit, after the architect's answer to CA1 of the seventh
audit (decision 23).

- Contract: `blt show B65` (Setting, `blt-loop invoke`, rules, `session one`,
  text of role sessions, question file numbers, Docs, Done when).
- `.blt/docs/4afeb5/architecture.md`, decisions 1-23, Approach, Affected
  code, Steps, Risks.
- `loop/bin/loop` on `main` (e861ca9), read:
  - `usage`: the internal forms heading and list that decisions 13 and 21
    change;
  - `LOOP_FILTER`, `ROLES_FILTER`, `loop_file`, `read_loop_file`,
    `own_agent`, `agent_problems`: the shape check that `invoke` reuses
    (decision 19) and the agent checks of `work` that `session one` reuses;
  - `role_config`: the current `Loop file:` line
    (`Loop file: FILE, profiles: ...; default: ...`), which decision 16
    replaces;
  - `role_work`: attach only on `run_state = running` with a roles file;
    the no-file path (own agent, one extra auditor `audit-2`); the removal
    of `$STATE/sessions` and the run file. Decisions 8, 10, 19 and 22 fit
    this code;
  - `need_run`, `session_start`: order of checks (status, `--extra` on an
    issue not in review, roles table, running session, `last_session`,
    `session_failed`, `already exists`, `repeat_allowed`, template, `dev`
    preparation). Decision 22 names each one and says which `session one`
    keeps or skips;
  - `session_failed` and `record_session`: an exit of digits only, not `0`,
    is a failure; `stopped` and `gone` are not. Decision 23 uses the same
    rule on `sessions.jsonl`, whose lines `record_session` writes with
    `role`, `round` and `exit`;
  - `new_session_dir`: numbers start at 01 again after `$STATE/sessions`
    is removed; decision 12 closes the clash with old
    `questions/NN-*.md`;
  - `session_report`, `session_wait`, `session_answer`, `session_stop`:
    the places where decisions 10 and 17 end a one-role run and change
    the stop line;
  - `role_session`: the two usage refusals that decision 21 changes;
  - `render`, `instructions`: `invoke` can print a rule file without an
    issue (empty `{{ID}}`), after an empty line and `--- instructions ---`
    (decision 20).
- `loop/roles/supervised.md`: the sentence "The supervisor of {{ID}}
  started this session. ..." is the one that decision 14 replaces; the
  rest of the file is true for `work` and `session one`.
- `loop/SKILL.md` frontmatter: the new `description` text of Approach is
  a valid YAML scalar for the test and still ends with ` Syntax: {hint}`.
- `tests/cli.rs`: `loop_shows_people_only_the_usage_forms` (heading, list
  of internal forms, the guard "Never start a role (" in `SKILL.md`, the
  spelling builder that does not yet take a nested `[--extra [N]]`, the
  check of `blt-loop ...` code spans in `loop/README.md`, `loop/SKILL.md`
  and `README.md`); the `config` test with
  `Loop file: {}, profiles: mixed, lone, other; default: mixed`. The
  contract names each of these changes.
- `loop/README.md`: the sections the Docs part names exist (`## The loop`,
  the loop file part with "Only `work` and `config` read it", the internal
  forms list, "Role sessions:", the Install paragraph "An agent may pick
  the skill on its own", `## Layout`). `README.md`: `### Optional: blt-loop`.
- Issues: B57 and B67 are closed and on `main` (4a918b3, 006c099); B71 is
  closed (8e05848), so the rebase risk with it in the architecture is
  gone.

## Not verified

- Whether an agent reads a request in words as the person meant it: this
  depends on the agent; the rules say to ask when it is not clear.
- Behavior on Windows paths (`%APPDATA%`) for the `Invoke:` line: not run.
