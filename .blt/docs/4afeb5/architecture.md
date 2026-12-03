# Architecture: B65

## Goal

A person can let an agent start a blt-loop role from words ("audit B55"),
in the current session (`here`) or in a new, clean session (`session`).
The person's loop file sets this with `"invoke"`. Without the key nothing
changes.

## Decisions

Decisions of the person (architect session, 2026-12-03):

1. **Commands.** `blt-loop invoke` (no arguments) prints the value and the
   rules for it. A new internal form
   `blt-loop session one ID ROLE [--extra [N]]` makes a run of one role and
   starts its session. `session wait`, `session answer` and
   `session stop` work on that run as on a `work` run. `invoke` does not
   take an ID or a role.
2. **Bad loop file.** When the loop file has a problem, `invoke` prints
   the value `off`, every problem, and
   `Next: the person runs blt-loop config`. `session one` refuses with the
   same problems.
3. **Question files.** The fix for old question files is in B65: a new
   session never gets the number of an existing `questions/NN-*.md` file
   (details below). This also fixes `work`.
4. **Archive forms.** `close ID...` and `audit ID...` (more than one ID),
   and `audit ID` and `close ID` of a closed issue (one ID; CA1, sixth
   contract audit), like `archive`, `work` and `config`, run in the
   current session with `here` and `session`, also when the person's
   words say "in a new session". `roles/invoke.md` says it in one line:
   before a new session for `audit` or `close`, the agent reads the
   status (`blt-loop status ID`); for a closed issue it runs the role
   here. `session one` keeps the refusals of `session start` for a
   closed issue (`ID is closed: an issue is audited while it is in
   review.`, `ID is closed: the closer works on an issue in review.`);
   there is no new refusal text.
5. **New run (CA1).** `session one` makes a new run as `work` does: it
   removes `$STATE/sessions` and writes a new run file. So a second
   `session one` of the same role and round, after the first one-role run
   ended (for example with exit code 1), starts. The state of old
   sessions is gone, as with `work` today; `sessions.jsonl` and the
   question files stay. The new run is made only after every check
   passed (decision 22). A failed extra auditor starts again too: see
   decision 23.
6. **Extra auditor number (CA3).** `session one ID audit --extra [N]`:
   N is optional, as in `blt-loop audit ID --extra [N]`. Without N it
   takes the lowest number from 2 for which the round has no
   `audit-N.md`, or for which the last session of `audit-N` in the round
   failed (decision 23). Then
   the checks of `session start` apply: a number that the default profile
   does not have is refused with
   `the run of ID has no extra auditor N: it has COUNT, numbered from 2.`
   `session start` keeps N required. On an issue that is not in review,
   `--extra`, with or without N, is refused with the text of
   `session start`: `ID is STATUS: an extra auditor works on an issue in
   review.` and `Next: NEXT-STEP` (CA2, fifth contract audit). The status
   check comes before the number is taken, so `--extra` never starts the
   contract auditor.

Decisions of the architect, from the issue and the code:

7. **Rule files.** `roles/invoke-off.md` holds the rules for `off`: the
   text that `SKILL.md` has today under "You loaded the skill yourself".
   `roles/invoke.md` holds the rules for `here` and `session`. Both values
   use it, because the person's words come before the value (CA3,
   sixth contract audit: the same words in the issue, here and in
   `roles/invoke.md`). The
   header line `Invoke:` names the value that applies without words.
   `SKILL.md` has no rules for each value.
8. **Loop file shape.** Top-level keys are `"invoke"` and `"supervisor"`.
   Both are optional; `{}` is valid. `"invoke"` is `"off"`, `"here"` or
   `"session"`; any other value, or a value that is not a text, is the
   problem `invoke: unknown value <json>; use "off", "here" or "session"`.
   A file without `"supervisor"` is, for `work` and `session one`, the
   same as no file for `work` (the agent of this session, default model
   and effort, one extra auditor). `session one` never runs without a
   file, because then the value is `off` (CA5). `work --profile NAME`
   with a file without `"supervisor"` refuses (CA2) with
   `--profile needs profiles in the loop file FILE; it has no "supervisor" key.`
   and `Next: the person runs blt-loop config`. Without the file the
   refusal stays as today.
9. **Gate.** `session one` refuses when the value is `off` (or the file
   has a problem). With `here` or `session` it runs: the words "in a new
   session" choose it also when the value is `here`.
10. **Run kind.** The run file gets `kind=work` or `kind=one`. A run file
   without `kind` is `work` (runs started before this change).
   - `session one` refuses when a run of the issue is `running`, of
     either kind.
   - `work` does not attach to a running `kind=one` run; it refuses and
     names `session wait` and `session stop`. After the one-role run
     ended or stopped, `work` starts a new run, as today.
   - `session start` refuses during a `kind=one` run: the run starts no
     other role.
   - A `kind=one` run is `ended` when `session wait` reports its session
     ended (any exit code). A pending question keeps it `running`.
     `session stop` stops it, as today.
   - The run file of `kind=one` has `limit=1`, `base` = the current
     rounds, and the profile and file as `work` writes them.
11. **Roles of `session one`.** The same `ROLE` values and the same
    checks as `session start`: `designer`, `architect`, `dev`, `audit`
    (contract auditor or lead, by status), `audit --extra [N]`
    (decision 6), `close`. Agent, model and effort come from the default
    profile (`supervisor.default`); there is no `--profile`. An extra
    auditor number that the profile does not have is refused, as in
    `session start`.
12. **Question file numbers.** `new_session_dir` takes the first number
    NN for which both the session directory can be made and no file
    `$ROOT/$DOCS/questions/NN-*.md` exists. The question file of a new
    session is therefore always a new file.
13. **Usage (CA1, second contract audit).** `invoke` and
    `session one ID ROLE [--extra [N]]` are internal forms. They do not go
    into the `argument-hint` of `SKILL.md`. The heading of the internal
    forms becomes exactly `Internal forms, for agents, not for people:`.
    The internal forms, in this order:
    `archive --finish ID...`, `invoke`,
    `session start ID ROLE [--extra N]`,
    `session one ID ROLE [--extra [N]]`,
    `session wait ID [--timeout SECONDS]`,
    `session answer ID QUESTION-FILE`, `session stop ID`,
    `session probe AGENT MODEL EFFORT`.
14. **Text of role sessions (CA4).** `roles/supervised.md` is rendered
    into every session of `work` and of `session one`. Its first line
    changes to one that is true for both: "An agent started this session
    for {{ID}} with blt-loop. No person reads it or can type into it."
    `loop/README.md` changes in the same way: Layout ("added to every
    role session that blt-loop starts") and "Role sessions".
15. **Rule guards in the test (CA1, second contract audit).**
    `loop_shows_people_only_the_usage_forms` keeps a guard for each rule.
    It checks, with white space made single:
    - `roles/invoke-off.md` has "Never start a role (`designer`,
      `architect`, `dev`, `audit`, `close`, `archive`, `config`, `work`)
      yourself." (the sentence that moves out of `SKILL.md`);
    - `roles/invoke.md` has "Start only a role that the person clearly
      asked for, and only for the issue that the person named." and
      "Never start the next step of the loop yourself; that is
      `blt-loop work ID`.";
    - `SKILL.md` has "**You loaded the skill yourself.** Run
      `blt-loop invoke` first, and do what its output says." and does not
      have "Never start a role (".
    The spelling builder of the test also takes a nested optional part, so
    `session one ID ROLE`, `session one ID ROLE --extra` and
    `session one ID ROLE --extra N` are spellings of the new form.
16. **`config` header (CA2, second contract audit).** The `Loop file:` line of a
    valid file is exactly one of:
    - with `"supervisor"`:
      `Loop file: FILE, invoke: VALUE, profiles: A, B; default: X`
    - without `"supervisor"`: `Loop file: FILE, invoke: VALUE, profiles: none`
    VALUE is `off`, `here` or `session`, or `off (not set)` when the key is
    not there. FILE is the absolute path, as today. The lines for no file
    and for a file with problems do not change. The jq of the profiles runs
    only when `"supervisor"` is there. The existing `config` test that
    checks the old line (`Loop file: FILE, profiles: mixed, lone, other;
    default: mixed`) changes to the new form
    (`Loop file: FILE, invoke: off (not set), profiles: mixed, lone, other; default: mixed`).
17. **Refusal texts (CA3, second contract audit).** `blt-loop:` starts each first line,
    as for every refusal; exit 2.
    - `session one`, value `off` (no file, no key, or `"off"`):
      `session one needs "invoke" set to "here" or "session" in the loop file FILE; the value is off.`
      and `Next: the person runs blt-loop config`.
    - `session one`, file with problems: the lines of `work`:
      `the loop file FILE is not valid:`, the problems, and
      `Next: the person runs blt-loop config, or corrects the file by hand`.
    - `session one`, a run of the issue is `running` (either kind):
      `ID has a running run; session one starts no second run.` and
      `Next: wait for it with blt-loop session wait ID, or stop it with blt-loop session stop ID`.
    - `work`, a `kind=one` run is `running`:
      `ID has a running run of one role; work does not take it over.` and
      the same `Next:` line.
    - `session start`, a `kind=one` run is `running`:
      `ID has a run of one role, not a supervisor run; session start starts no role in it.`
      and the same `Next:` line. With no running run, `need_run` stays as
      today.
    - `session stop` of a `kind=one` run ends with
      `The run of ID is stopped.`; for a `work` run the line stays as
      today.
18. **`invoke` arguments and `jq` (CA4, second contract audit).** `invoke` with any
    argument refuses with `usage: blt-loop invoke` (exit 2), as `flow`
    does. Without `jq` it refuses with `jq is required but not installed`
    (exit 2). It needs no `blt`, `git` or registry. Exit 0 is for the
    outputs of "Approach": a value line, with or without problems.
19. **Agents (CA5, second contract audit).** `invoke` checks only the shape of the file
    (`LOOP_FILTER`); it checks no agent, because `here` starts none.
    `session one` checks agents as `work` does, with the same lines:
    - with `"supervisor"`: the agents of the default profile with
      `agent_problems`; problems give the `the loop file FILE is not
      valid:` lines of decision 17;
    - without `"supervisor"`: the own agent, as `work` without a file.
      For `work` and `session one`, the first lines of the own-agent
      refusals name the file in place of "there is no loop file":
      `the loop file FILE has no "supervisor" key, and blt-loop cannot tell which agent runs this session.`
      (the `Next:` line as today), and
      `the agent of this session cannot run the roles:` with the
      problems and `Next: install what is missing, then run blt-loop work ID again`
      (for `session one`: `Next: install what is missing, then ask for the role again`).
      Without the file, the texts of `work` stay as today.
20. **`Invoke:` line (CA2, third contract audit).** The first line of
    `blt-loop invoke` is exactly one of these. FILE is the absolute path
    of the loop file (`loop_file`), as in `config`; it never starts with
    `~`.
    - no file: `Invoke: off (no loop file at FILE)`
    - file without the key: `Invoke: off (no "invoke" key in FILE)`
    - `"off"`: `Invoke: off (loop file FILE)`
    - `"here"`: `Invoke: here (loop file FILE)`
    - `"session"`: `Invoke: session (loop file FILE)`
    - file with problems: `Invoke: off (the loop file FILE is not valid:)`,
      then each problem on its own line as `  - PROBLEM` (the lines of
      `config`), then `Next: the person runs blt-loop config`.
    After it come an empty line, `--- instructions ---` and the rule file,
    as `instructions` prints them for the other roles.
21. **What "nothing changes" means (CA1, third contract audit).** Without
    `"invoke"`, the behavior of `work`, `config` and the roles does not
    change, except for these texts, and the tests that check them change
    with them:
    - the `Loop file:` line of `config` (decision 16);
    - the usage text: the heading and the list of internal forms
      (decision 13), and the guards of
      `loop_shows_people_only_the_usage_forms` (decision 15);
    - the text of `SKILL.md` (decision 15) and the first line of
      `roles/supervised.md` (decision 14);
    - the `flow` text: the new line in `## The loop` of `loop/README.md`
      (CA1, fifth contract audit);
    - the instructions of `config` (`roles/config.md`), which explain
      `"invoke"` (CA1, fifth contract audit);
    - the two usage refusals of `role_session` (CA2, sixth contract
      audit), which name the new form `one`:
      `usage: blt-loop session start|one|wait|answer|stop|probe ...` and
      `unknown session form "X"; use start, one, wait, answer, stop, or probe`.
      No existing test checks them; a new test checks the second one.
    All other existing tests pass unchanged. The `flow` test compares the
    output with the README section, and the `config` test checks only the
    start of the instructions; so these two tests do not change.

Decision of the person (architect session, 2026-12-03, after the fourth
contract audit):

22. **Checks before the run (CA1, fourth contract audit).** `session one`
    does every check before it makes the new run. A refused
    `session one` changes nothing: it does not remove `$STATE/sessions`,
    does not write or change the run file or the roles file, and starts
    no session. The order:
    1. usage, `load`, the gate (decision 9), the file and the agents
       (decision 19), no running run (decision 17);
    2. the checks of the role, as in `session start`: `contract_gate`,
       the status checks of `dev`, `audit` and `close` (also the refusal
       of `--extra` on an issue not in review, before the number is
       taken; decision 6), `unknown role`,
       the extra auditor number (decision 6) against the roles table of
       the default profile (or the own-agent table without
       `"supervisor"`: one extra auditor, number 2), not against
       `$ROLES_FILE`, and `audit-N.md already exists`, skipped when the
       last session of `audit-N` in the round failed (decision 23);
    3. for `dev`: the preparation (`blt-loop dev ID`); a failure refuses
       with the text of `session start`;
    4. then: write the roles file, remove `$STATE/sessions`, write the run
       file (`kind=one`), write the `audit-N.md` template, make the
       session directory, start the session.
    Not for `session one`: the round limit check of `dev` (its run has
    `limit=1`, `base` = the current rounds), and the checks of
    `session start` that look at the sessions of the run in
    `$STATE/sessions` ("is already running" and "a session of KEY in
    round R of ID already exists"): the new run has no sessions. When a
    step of 4 fails (for example `mkdir`, `mktemp`, or no `setsid` and no
    `perl`), `session one` sets the run `state=ended` before it exits, so
    the run does not block `work` or the next `session one`.

Decision of the person (architect session, 2026-12-03, after the
seventh contract audit):

23. **A failed extra auditor (CA1, seventh contract audit).** `session
    one` cannot see a failed session in `$STATE/sessions`, because it
    removes it (decision 5). So it reads a failure from
    `$ROOT/$DOCS/sessions.jsonl`: the session of `audit-N` in round R
    failed when the last line of the file with `"role": "audit-N"` and
    `"round": "R"` has an `exit` of digits only, not `0` (the same rule
    as `session_failed`; `stopped` and an empty value are not a
    failure). Lines of `work` runs and of `session one` runs count the
    same. Lines that are not JSON are skipped. Then:
    - `session one ID audit --extra N`: when the session of `audit-N`
      failed, the check `audit-N.md already exists` is skipped, as in
      `session_start` after B57. The existing `audit-N.md` stays (no new
      template), and the auditor continues it
      (`audit ID --extra N`). When it did not fail (or there is no line,
      for example a report made by hand), the refusal of `session start`
      stays: `REPORT already exists; blt-loop does not start a second
      auditor N.`
    - `session one ID audit --extra`: takes the lowest number from 2 for
      which the round has no `audit-N.md`, or for which the session of
      `audit-N` failed. So after a failed auditor 2, it takes 2 again.
      Then the number is checked against the default profile.
    `session start` does not change: it keeps reading `$STATE/sessions`
    (B57).

## Approach

### `blt-loop invoke`

Needs no issue and no registry (only `jq`; decision 18). It reads the
loop file with `read_loop_file` (shape only, decision 19) and prints the
`Invoke:` line of decision 20 (with the problems and the `Next:` line
for a file with problems). Then `--- instructions ---` and
`roles/invoke-off.md` (value `off`) or `roles/invoke.md` (`here`,
`session`). It exits 0 for these outputs; with arguments or without `jq`
it refuses (decision 18).

### `roles/invoke-off.md`

The current rule: run only `status ID` or `flow`, show the result, give
the person the command of its `Next:` line, start no role. It adds: to
let an agent start roles from words, the person sets `"invoke"` with
`blt-loop config`.

### `roles/invoke.md`

Basic English, short. Content:

- Which value applies: the header. The person's words come before the
  value: "here" or "in this session" means here; "in a new session"
  means a new session.
- Start only a role the person clearly asked for, only for the issue the
  person named. If not clear (which role, which issue, which place), ask.
  Never start the next step of the loop yourself; that is `work`.
- `status` and `flow`: run them as asked.
- `work`, `config`, `archive`, `close ID...` and `audit ID...` (more than
  one ID), and `audit` and `close` of a closed issue: always here. Before
  a new session for `audit` or `close`, read the status with
  `blt-loop status ID` (decision 4).
- Here: run `blt-loop ROLE ID` with the role's exact form and do what its
  output says, the same as when the person types the command.
- New session: run `blt-loop session one ID ROLE [--extra [N]]`; for an
  extra auditor give N only when the person named it. Then run
  `blt-loop session wait ID` until it reports the end. A question: give
  the full question to the person, pass the answer word for word with
  `blt-loop session answer ID FILE`. The end: show
  `blt-loop status ID` and its `Next:` line, and start nothing more. Any
  end other than exit code 0: show the log lines and stop.
- What a new session is good for (one line): an audit in a new session
  sees only the contract and the code, with the model of the profile.

### `SKILL.md`

- "You loaded the skill yourself": run `blt-loop invoke` first and do what
  its output says (exact sentence: decision 15). Remove the old rule text
  from here (it moves to `invoke-off.md`).
- "The two exceptions": also name the agent that `invoke` lets start a
  role.
- Frontmatter `description`: "A role starts only when the person calls
  blt-loop by name, or asks in words when the person's loop file lets the
  agent do it." Keep it a valid YAML plain scalar (test at
  `tests/cli.rs` near the `SKILL.md` checks).

### `config`

- `LOOP_FILTER`: the new shape (decision 8).
- `role_config` header: the `Loop file:` line of decision 16. Problems
  are listed as today.
- `roles/config.md`: explain `"invoke"` and its three values in short;
  step 1 shows it, and the configurator asks about it like the rest.
  Writing keeps the same confirmation of the whole file.

### `work`

- Reads the file as today. No `supervisor` key: the path of "no file"
  (own agent); with `--profile`, the refusal of decision 8. Factor the
  code that writes `roles` and `run` (with the removal of
  `$STATE/sessions`) into one function used by `work` and `session one`,
  with the kind as an argument.
- Attach only to a running `kind=work` run (decision 10); refuse during a
  `kind=one` run with the text of decision 17.
- Own-agent refusal texts without `"supervisor"`: decision 19.

### `session one`

The order of decision 22: all checks first, then the new run
(`kind=one`, decision 5), then the session. Split `session_start` into
parts used by both forms, kept small for rebases:
- the checks of the role (gate, status, key, call, round), with the
  roles table as an argument: `$ROLES_FILE` for `session start`, the
  table of the default profile for `session one`;
- the start of a session (template of `audit-N.md`, session directory,
  `info`, `supervised`, `detach`, output lines).
`session start` keeps its order and texts (`need_run`, run checks,
limit, sessions). `need_run` (for `session start`) refuses a
`kind=one` run. The code that writes the roles table and the run file
(decision 10) is the function shared with `work`; `session one` calls
it only after the checks. Failures in the start part set a `kind=one`
run `state=ended` (decision 22). Output: the same lines as
`session start` (`Started:`, `Question file:`, `Log:`,
`Next: blt-loop session wait ID`).

A small function reads the failure of `audit-N` in a round from
`sessions.jsonl` with `jq` (decision 23); the checks of the role and the
choice of N without `--extra N` use it only for `session one`.

`session_report`: when the run is `kind=one` and the session ended
without a pending question, set the run `state=ended`.
`session_stop`: the end line of decision 17 for a `kind=one` run. All
refusal texts: decision 17.

## Affected code

- `loop/bin/loop`: `usage`, `LOOP_FILTER`, `read_loop_file` (also get
  the invoke value), new `role_invoke`, `role_config`, `role_work`,
  `need_run`, `session_start` (split), new `session_one`,
  `session_report`, `new_session_dir`, `role_session` (also its usage
  refusals, decision 21), the `case` at the end (`invoke`).
- `loop/roles/invoke-off.md`, `loop/roles/invoke.md` (new),
  `loop/roles/config.md`, `loop/roles/supervised.md` (decision 14).
- `loop/SKILL.md`.
- `loop/README.md`: a new section about `"invoke"` (each value, an
  example of words for each, how the words come before the value, why a new
  session is better for audits: independent eyes, only the contract, the
  model from the profile); the loop file part ("Only `work` and `config`
  read it" changes); the internal forms list; the paragraph "An agent may
  pick the skill on its own" in Install; `roles/` in Layout (also the
  `supervised.md` line); "Role sessions" (decision 14).
- `README.md`: the blt-loop part ("Optional: blt-loop") names the setting
  and links to the new section.
- The `flow` text is the `## The loop` section of `loop/README.md`; add
  one line there on starting a role from words.
- `tests/cli.rs`: new tests (see the contract), and
  `loop_shows_people_only_the_usage_forms` for the new forms, the heading,
  the rule guards and the nested optional part (decisions 13 and 15).

## Steps

1. **`off` and `here`.** `LOOP_FILTER` and its problems, `work` with a
   file without `supervisor` (also `--profile`), `config` header and `config.md`, the
   `invoke` command, `invoke-off.md`, `invoke.md` (also its new-session
   part), `SKILL.md`, usage. Tests for steps 1.
2. **`session`.** Run kind, `session one`, the split of `session_start`,
   the order of decision 22 (checks before the run), the end of a
   one-role run, the refusals of `work` and `session start`,
   a second `session one` after an ended one, `--extra` without N,
   a failed extra auditor from `sessions.jsonl` (decision 23),
   `supervised.md`, the question file numbers. Tests for step 2.
3. **Docs.** `loop/README.md`, `README.md`, the `flow` text. The gates.

## Risks and open questions

- **Overlap with other issues.** B57 (restart a failed session,
  `last_session`, `session_failed`) and B67 (Antigravity, `launch` and
  the agent list) are on `main` (4a918b3, 006c099); B65 builds on them.
  B71 changes the preparation note; the one that lands later rebases on
  the other. Keep the `session_start` split small so a rebase stays
  simple.
- **Agent reading words.** Whether an agent takes "audit B55" as a
  request is up to the agent. The rules say to ask when not clear; the
  `off` default keeps today's behavior.
- **A session left behind.** If the person's session ends while a
  one-role session runs, the session goes on; its run stays `running` and
  blocks `work` and `session one` until `session wait` or `session stop`.
  The refusals name both commands.
- **Pending question without an answer.** Same as above: the run stays
  `running`; `session stop` ends it.
- **Old runs.** Run files from before this change have no `kind`; they
  are `work` runs.
- **`dev` preparation before the run.** The preparation of `dev` claims
  the issue and makes its worktree before the run is made (decision 22).
  If the start after it fails, the claim and the worktree stay, as when
  `session start` fails today; the run is `ended`.
