# Architecture: B226

The person chose D2, D4 and D6 (`questions/01-architect.md`: 1A, 2A, 3A).
The issue description has the exact outputs.

## Goal

The navigator chooses the agents of each issue in a cruise run, also while
the run goes on, with short names from the loop file. `work` takes the same
option at its start.

## Decisions

- **D1. Place of the names.** `supervisor.agents`, next to
  `supervisor.profiles`. A name stands for its entry: the result is the same
  as if the entry were written in its place. An entry can have a list in
  `agent`, as in a profile. A name cannot point to another name.
- **D2. Name rule.** The code has no rule for profile names: `blt-loop
  config --show` accepted a profile `a,b c`. An agent name is not empty and has no comma, `=`, white space or control
  character; `none` is not allowed. Profile names stay without a rule, so old
  files work.
- **D3. Where a name is valid.** Everywhere a profile takes a role entry:
  `designer`, `architect`, `dev`, `gate`, `closer`, `audit.lead`, each item of
  `audit.extra`, and inside a list of entries.
- **D4. `--role audit=A,B`.** One extra auditor, number 2, with A, then B on a usage limit. It replaces all extra auditors
  of the profile. The preparation note still says if extra auditors run.
- **D5. `--role` values.** Roles: `designer`, `architect`, `dev`, `gate`,
  `audit`, `lead`, `closer`. `lead` also sets the contract auditor, as in a
  profile. `gate=NAME` turns the gate on when the profile has none.
  `gate=none` turns it off; `none` is refused for other roles and in a list.
  Refused too: the same role two times, the same name two times in one list,
  an empty name.
- **D6. Change of a choice.** `--role` changes only the entries of the roles
  it names; all other entries of the issue stay as they are, also earlier
  `--role` choices.
  `--profile` starts again: that profile, plus the `--role` options of the
  same command. `--profile` with the default profile and no `--role` removes
  the choice.
- **D7. What an issue's profile gives.** Its role entries, `rounds` and
  `sessions`. Nothing is taken from another profile (the rule in
  `loop/roles/config.md`). `--rounds N` of the run comes first. `parallel`
  belongs to the run: `--parallel`, else the profile of the command that
  starts the run, else 1. A change of the profile of an issue in the run
  changes its entries and `sessions`, not its round limit.
  Both values have a place in each issue's state today: `limit` (also
  `audits`) and `sessions` in its `run` file (`engine::reset_issue_state`).
  The engine reads them there, for each issue, so they stay after a restart.
  The run's `settings` only keep the default for IDs added later.
  `sessions` keeps its meaning (`loop/README.md`): the most sessions of one
  agent at the same time in the whole project. The limit of an issue's
  profile is checked when a role of that issue starts; it is not a count of
  the issue's own sessions.
- **D8. Default profile of a run.** The default profile of the loop file for
  the agent that starts the run, also when the first command has `--profile`.
  If the file has no default for that agent, a start with `--profile` works;
  a later ID without `--profile` is refused.
- **D9. When the file is read.** Names and profiles become entries when the
  command runs. A later edit of the loop file does not change an issue in the
  run until a command names it with an option. An ID added with no
  `--profile` takes the default profile as it was when the run started.
- **D10. When a change applies.** A session that runs, or waits for the
  answer to its question, goes on with its agent. Every later start uses the
  new choice, also a second start of the same role after a failure or a
  usage limit. A stop stays a stop until its answer.
- **D11. Usage-limit marks follow the agent, not its place in the list.** An
  entry that hit a limit in this round is skipped also after a change, until
  the answer `again`. An entry is its agent, model and effort together. The
  name and `peak_hours` do not count. Two names with the same three values are
  one entry; another effort is another entry. The session `info` already has
  the three values, so the mark comes from them and not from `entry`.
- **D12. A role taken out of the choice** (gate off, fewer extra auditors)
  does not start, and gives no `failed` or `no agent left` stop. Its running
  session goes on, and a report it finishes counts as today.
- **D13. `work` on a run that exists** keeps its choice and says so, as it
  does today for `--profile` and `--rounds`.
- **D14. Installed agents.** A command checks only the agents it uses. An
  agent that only an unused name has does not block a run;
  `config --show` checks all.
- **D15. The `Changed:` line.** It tells what is true under the issue lock, in
  a fixed order: the start (a stop with no answer that is not a question, or
  not), then the sessions that run, then the sessions that wait for an answer.
  A question stop is not a "stop" here: its session goes on with its agent.
  While the engine prepares a start no session exists, so the line has no
  `running:` part, and the prepared start must not happen.

## Approach

Each issue already has its own role table (`roles` in its state directory),
and the engine reads it before each role start. So a choice is a different
table for this issue. The engine needs no new idea of "override".

1. One function resolves a profile (or the saved default table) plus the
   `--role` options to a table, with all problems found before any write.
   `work`, cruise start, cruise add and cruise change use it.
2. The issue state also keeps what the person chose (profile name, role and
   names), for the `Issues:` table and for D6. A reset of the issue state
   removes it, so the choice ends when the issue leaves the run.
3. A change is written under the issue lock that the engine holds when it
   decides. The command reads under the same lock if a session runs or a stop
   waits, so its "from when" line is true.
4. With more IDs: check all, take the locks in one order (as
   `navigate cruise stop` does), check the state again, then write.

## Affected code

- `src/loop/config.rs`: check `agents`; names in entries; `profile_table`;
  `config --show`.
- `src/loop/session.rs`: `choose_roles`, `new_run`.
- `src/loop/cruise.rs`: options, start, add, change, table, refusals.
- `src/loop/work.rs`: option, header, text for a run that exists.
- `src/loop/engine.rs`: issue state, usage marks.
- `src/loop/engine/driver.rs`: `start_named_role`, `process_completed`,
  `start_due_extras`, the gate and the extra auditors in `decide_and_act`.
- `src/loop/receive/audit.rs`: `audit_profile` reads the profile by itself and
  does not use `profile_table`. It must resolve names, else a profile with a
  name breaks `receive`.
- Usage and texts: `src/loop/text.rs`, `src/loop/help.rs`,
  `loop/README.md`, `loop/SKILL.md`, `loop/roles/config.md`,
  `loop/roles/navigator.md`.

## Steps

1. Loop file: `agents`, names in profiles, checks, `config --show`,
   `receive`.
2. Resolve function and `work --role`.
3. Engine: choice in the issue state, usage marks by agent (D11), roles
   taken out (D12), check of the choice before launch. `limit` and `sessions`
   of each issue come from its own profile (D7).
4. Cruise: `--role` and `--profile` at start and for added IDs, header,
   `Issues:` table, refusals.
5. Cruise: change of an ID in the run (D6, D10, D15); `sessions` changes,
   `limit` and `audits` do not (D7).
6. Usage and texts.

## Answers to the contract audit

- **CA1**: accepted in part. The place exists: the `run` file of each issue
  (D7). The contract now says what `sessions` limits, and that the round limit
  stays after a restart. Steps 3 and 5 name it.
- **CA2**: accepted. D11 and point 11 say what an entry is; a test is added.
- **CA3**: accepted. D15 and point 12 give the order and the line for the
  prepare window.
- **CA4**: accepted. Point 4 gives the paths.
- **CA5**: accepted for the usage text (point 17). `cruise stop` has its own
  parser and refuses every option today (`stop_command` in `cruise.rs`); the
  contract says that this stays.
- **CA6**: accepted. Points 12 and 15 say it.

## Risks and open questions

No open questions.

- **Launch window.** `start_named_role` picks the entry, frees the issue lock
  while it prepares the worktree, then takes it again. A change in this window
  would start the old agent after the command said "next role". After it has
  the lock again, the engine must see that the choice changed, start nothing,
  and decide again.
- **Marks by index.** `used-ROLE-ROUND-INDEX` and `entry` in the session
  `info` are places in the list. After a change, the old session would mark a
  wrong entry. D11 removes this. A run of the old version can have marks by
  index in its state: they must not stop it.
- **Empty lists.** For a role not in the table, `process_completed` gives
  `no agent left` and `start_named_role` gives `failed`. D12 needs both
  changed. The loop over pending extra auditors can also use an old list.
- **Old wait marks.** `waiting-agent-*` and `waiting-peak` of a changed role
  must go, else the table shows an agent that is no longer chosen.
- **Kill between two writes.** The role table and the stored choice must not
  differ after a kill: the table shown to the person must be true. Write them
  in one replace, or make one of them the source of the other.
- **Ended run.** A command with IDs on an ended run first prints and removes
  that run. The options must be checked before this, else a refusal changes
  something.
- **Run started by the old version.** Its settings have no new keys; it must
  go on with the table it has.
