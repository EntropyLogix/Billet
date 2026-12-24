# blt-loop

The review loop of Billet for coding agents. On an issue
that the person wants, a designer designs what the user sees and an
architect writes the contract, a developer implements it, one or more auditors
check it independently, and a lead auditor merges their reports into the
single decision the developer works from. After the lead accepts a round,
a closer integrates the code and closes the issue. Billet itself is unchanged: blt-loop
uses statuses, claims, the history, notes, and the issue's documents
directory. blt-loop keeps the phase of an issue (design, architecture, contract
audit, development) in role notes and documents, not in a status.

## The loop

| Step | The person runs | Result |
| --- | --- | --- |
| 0a | `blt approve ID`, only for a proposal | an `open` issue; `blt add` makes one at once |
| 0b | optional: `/blt-loop design ID` on an open issue | `design.md`, criteria for what the user sees |
| 0c | optional: `/blt-loop arch ID` on an open issue | the contract, `architecture.md` with the steps of large work |
| 0d | optional: `/blt-loop audit ID` on an open issue | `contract-audit.md` with findings about the contract before development |
| 1 | `/blt-loop dev ID` | the issue is claimed, implemented, handed over with `blt review` |
| 2 | optional: `/blt-loop audit ID --extra` (any number, in parallel) | `audit-2.md`, `audit-3.md`, … |
| 3 | `/blt-loop audit ID` (the lead, with the person) | `audit-lead.md`, `decision.md` |
| 4 | the lead runs `blt rework ID` | back to step 1; the developer reads the contract and `decision.md`, not the audit reports |
| 5 | `/blt-loop close ID` after an accepted decision | the closer commits the code and merges it into `main`; then `blt-loop close ID --finish` deletes the issue's branch, closes the issue, and commits its `.blt` files on `main` |
| 6 | optional, after close: `/blt-loop archive ID...` | the archivist writes `summary.md` for each closed issue, then runs `blt-loop archive --finish ID...`: it removes the other documents from the working tree (Git keeps them) and adds an archivist note; no commit |
| 7 | optional: `/blt-loop audit ID...` | the archive auditor checks uncommitted summaries, writes no file, and adds an `archive-auditor` note |
| 8 | `/blt-loop close ID...` (or commit by hand) | checks each `summary.md` and makes one `Archive issue documents` commit with only the documents directories, issue files and `.blt/stats.jsonl` |
| 9 | optional, in a fork: `/blt-loop contribute ID` on a closed issue; after the merge, `blt-loop sync` | a pull request to upstream with the issue's commits and a new number; sync takes upstream work and gives new numbers to local issues |
| all | or: `/blt-loop work ID` (the supervisor runs steps 0 to 5; step 0d when the designer or the architect writes the contract of large or risky work) | the person only answers questions and makes decisions |

In Antigravity (`agy`), start a role with `/blt-loop dev ID`. In Codex, use
`$blt-loop dev ID`, in OpenCode use `@blt-loop dev ID`, in Pi use
`/skill:blt-loop dev ID`, and in Devin use `/agents:blt-loop dev ID`. In a
terminal, or when an agent proposes the next step, the same command is
`blt-loop dev ID`. When the person's loop file allows it, an agent also
starts a role when the person asks in words, for example "audit B55" (see
[Roles from words](#roles-from-words)).

Start each role in a new session for each round and keep that session for the
round. After the lead accepts a round, the person starts the closer; it
closes the issue.

`blt-loop status` with no ID lists the issues whose loop waits for the
person, with the question file. `blt-loop status ID` shows the contract
audit and its verdict, when present, before the first review round. For
an archived issue, it shows the summary under `Read:`. For a closed issue
that is not archived and has issue files not committed, it lists them
under `Uncommitted:`, and `Next:` is `blt-loop close ID --finish`; when a
closer session is running, it says that blt-loop commits them when that
closer session ends. For each review round, it shows the developer
handoff, each audit report, and the decision, with its verdict and the
number of findings or changes by priority. It shows the gate report and
its verdict too. It ends with a `Next:` line
that names the next step and its command. `blt-loop status ID ROUND`
shows one round in full: the paths of its documents, each full verdict,
and the titles of the findings and changes. `blt-loop flow` prints this
person-facing loop. Every role ends its work with this `Next:` line.

Only a person runs
`blt-loop accept ID --reason TEXT [--no-audit] [--by navigator]`, or the
navigator when the work contract allows it. No other role runs it.
The navigator adds `--by navigator`: then the note and the decision name
the navigator, not the person. Without it, they name the person.
To accept a round with no lead decision, use `--no-audit`. On a round with
a `changes needed` decision, accept writes the reason and the changes not
done in that decision, ends the dev claim, and the closer goes on. If code
changed after acceptance, the command starts a new round. The lead
checks the difference, or the full change if the accepted code is not
known. With `--no-audit`, the command accepts the new round without the
lead. The issue stays in review until close.

## Gate

`blt-loop audit ID --gate` runs a gate audit: the first audit of a review
round, by one agent, before any lead. The gate gets the common rules, the
auditing rules and `roles/gate.md`. Its verdict is `changes needed` or
`no findings`. It cannot accept: blt-loop refuses a gate report with the
verdict `accepted`.

- On `changes needed` the gate writes `decision.md` and runs
  `blt rework ID`, as a lead does. The round goes back to the developer
  with no lead audit.
- On `no findings` the gate writes only its report. The next step is the
  lead audit of the same round. The lead reads `audit-gate.md` as one more
  report, as with extra auditors.
- When a finding needs the person's choice or a contract change, the gate
  writes no decision. The round goes to the lead, as on `no findings`.
- The round kind (`first round`, `later round` or `full round`) of the gate
  and of the lead in one round is the same. A gate audit and a lead audit
  in one round count as one round for the round limit.

Use the gate when you want a cheap agent to catch simple mistakes before
an expensive lead audit. It does not replace the lead: the lead still
accepts the round. In a new session, start the gate with
`blt-loop session one ID audit --gate` or `ROLE` `gate`.

In a profile in the loop file, the optional key `"gate"` sets the agent,
model and effort of the gate auditor, like a role entry (`blt-loop config`
shows it). With a `"gate"` key, each round of `work` starts with a gate
audit, also in a round after a lead's `changes needed`; without the key,
rounds work as before. Cruise reads the gate agent from the same profile
key; the work contract (see [Navigator](#navigator)) says whether and for
which issues the cruise uses the gate.

## Supervisor

`blt-loop work ID [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--rounds N]` runs the loop of one issue
in one background engine. The agent in the person's session is the
supervisor: it starts no role. It waits with `blt-loop session wait ID`,
shows stops to the person and answers them. In `work`, the supervisor
chooses only the preparation (designer, architect, contract audit) and the
auditors; every other stop goes to the person. The same engine runs cruise;
the two modes differ only in who answers a stop and in `changes needed`
(see [Navigator](#navigator)).

- `work` prints a header with the profile, roles, limits and a `Stops:`
  line, then returns. The engine runs in the background for each run and
  goes on after a restart from the state of the issue. If its process is
  gone, the next `session wait ID`, `answer` or `navigate cruise` starts it
  again and takes over sessions that still run. A run that ended is never
  started again.
- The agent or model of each role comes from the person's loop file:
  `$XDG_CONFIG_HOME/blt/loop.json` (default `~/.config/blt/loop.json`), on
  Windows `%APPDATA%\blt\loop.json`. A profile has every role, an optional
  `gate` role, and optional keys `"rounds"`, `"parallel"` and `"sessions"`;
  each entry has
  `agent` (`claude`, `codex`, `agy`, `opencode`, `devin` or `pi`), `model`,
  `effort` and optional `peak_hours` (cruise only, see
  [Navigator](#navigator)). A role may be one entry or a list of entries.
  On a usage limit the engine takes the next entry of the role's list in
  both modes. When the message names a reset time, the entry is limited
  until that time; after it, the entry can start again in the same round.
  Without a reset time it does not start again in that round without an
  answer `again`. On another non-zero exit the engine starts the same
  role once more in that round, then stops with `failed`. Use
  `blt-loop config --show` to see the file; problems are listed all at
  once. Without the file, every
  role runs in the agent of the supervisor session with its default model
  and effort, and one extra auditor runs. `--profile NAME` chooses another
  profile for a new run; it applies only to the IDs of its command.
- A project may also have a local loop file: `.blt/loop.json`
  in the main checkout (or `loop.json` in `BLT_DIR`). It holds only
  `supervisor`, with optional `default`, `profiles` and `agents`. Other
  settings stay only in the person's loop file. The local file is never read
  from a linked worktree or a contribution in `receive`. Search order for `work`,
  `navigate cruise`, `session one` and `receive`:
  - Profile and named agent: first the local file, then the person's file.
    A local entry replaces the whole entry with the same name.
  - Default (with no `--profile`): first the local `default`; if that
    gives no profile for this agent, the person's `default`. Then look up
    that profile name by the rule above.
  - `--profile NAME` looks up NAME by the rule above; `--role` then
    replaces the roles it names.
  A local default may name a profile in the person's file, and a local
  profile may use agents from the person's file; the person's file must
  be valid on its own. One of the two files is enough. A problem in
  either file refuses the run and names that file.
  `blt-loop config --show` names both files when the local one exists and
  marks local profiles, agents and defaults with `(local)`; `work` and
  cruise headers mark local profiles with `(local)`. Billet does not
  commit or `.gitignore` the local file, and `blt check` stays clean
  with it.
- The optional key `supervisor.agents` is an object of names and entries.
  An agent name is not empty, is not `none`, and has no comma, `=`, white
  space or control character. An entry has the same fields and checks as a
  profile entry, `peak_hours` too. Everywhere a profile takes a role entry
  (`designer`, `architect`, `dev`, `gate`, `closer`, `audit.lead`, each
  item of `audit.extra`) it takes a name, or a list of names and entries.
  A name gives the same result as its entry written there, in `work`,
  cruise, `session one` and `receive` (a name with one agent). A name
  cannot point to another name. A missing name is a problem of the file,
  for example `supervisor.profiles.P.dev: no agent named "x"; names: agy,
  sonnet`; in a list the path has the index. A problem in a named entry
  has the path `supervisor.agents.NAME`. With no named agents in the file
  the message says `the file has no named agents`. Files without `agents`
  work as before. `blt-loop config --show` has one `Agents:` part with one
  line for each name and lists problems of these entries with the others.
- `--role ROLE=NAME[,NAME...]` sets the role entries for a new `work` run.
  ROLE is `designer`, `architect`, `dev`, `gate`, `audit`, `lead` or
  `closer`. A list is the order on a usage limit. `lead` also sets the
  contract auditor. `audit=A,B` is one extra auditor (number 2): A, then B
  on a usage limit; it replaces all extra auditors of the profile.
  `gate=NAME` works when the profile has no gate; `gate=none` turns the
  gate off. `none` is refused for other roles and in a list. On a run that
  exists `work` keeps its profile, roles and round limit; its header says
  the options apply to a new run. The header has a `Roles:` line when
  `--role` was given.
- `"rounds"` limits review rounds and contract audits, each on its own;
  `--rounds N` comes before it; without both, 3. `"parallel"` (1 to 99)
  limits issues that run at the same time in cruise; `--parallel N` comes
  before it; without both, 1. Only cruise reads it.
- `"sessions"` maps an agent to the most sessions of that agent that run
  at the same time in the project, for example `{"claude": 1}`. A value
  is a whole number from 1 to 99. An agent with no entry has no limit.
  The count covers sessions of `work` runs, cruise runs and sessions
  started by hand with `blt-loop session start ID ROLE`. When a role
  would start and its agent is at the limit, the engine takes the next
  agent of the role's list that is free. If none is free, the issue waits
  and prints one `Step:` line that says it waits for the agent.
  `blt-loop config --show` shows the key.

At a `preparation` stop the supervisor decides, from the header lines
`Designer:`, `Architect:`, `Contract audit:` and `Next:` of `blt-loop
status ID`:
- the designer is needed when the user sees a change;
- the architect is needed for large or unclear work;
- the contract audit is needed when the designer or the architect writes
  the contract of large or risky work; not for small, clear work or when
  neither runs;
- the auditors are `extra` (every extra auditor of the profile at once,
  then the lead) for large or risky work, else `lead`. Every rework round
  runs the same auditors.

The `preparation` stop has one `Agents for ROLE:` line for each role
(`designer`, `architect`, `contract audit`, `dev`, `gate`, `lead`,
`closer`). Each line lists its agents in the order the engine tries
them, with `--profile` and `--role` applied. Each entry shows the
program; it adds the model and effort when set (for example `claude
(m-big, high)`). A role with no agent says `no agent`. Contract audit
uses the `lead` entries.

Answer `done` for finished work: a designer or architect with `reviewed`
is done, unless `Contract audit:` says `changes needed`, has no later note of
that role, and `Next:` names that role. A contract audit with `no
findings` or `accepted with notes` and no later designer or architect note
is done; any other contract audit is needed. The answer uses `blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT`
with `prepare`, the keys `designer=needed|no|done`, `architect=...`,
`contract-audit=...`, `auditors=lead|extra`, and the reason. It writes the
note `preparation: designer ..., architect ..., contract audit ..., auditors ...: REASON`;
the last note by `supervisor` or `navigator` counts, and only the text
between `preparation: ` and the first `: ` is read. At an `auditors` stop
only `auditors=A` is allowed; its answer copies the three choices, or
writes `not asked` for them after preparation.

The contract audit runs after the designer and the architect, at most N
times for one issue. After `changes needed` before the limit the engine
runs the role that `Next:` names, then the contract audit again; when
`Next:` says to change the contract by hand the run stops with `contract by
hand`. At the limit it stops with `contract audit limit`; `one-more-audit`
and `go-to-dev` write the notes `contract audit: one more audit` and
`contract audit: go to dev`. The developer starts after `no findings`,
`accepted with notes` or that `go to dev` note.

Before the lead audit the engine checks that the worktree fingerprint
matches the handoff. With `auditors extra` it starts every extra auditor
at once, then the lead. After `accepted` it runs the closer under one
close lock for the project. A close by hand takes the same lock and waits
for it; the waiting command prints `waits for the close of ID` once and
refuses at the end of the wait with `Next:` to run the same command again.
Closes run one at a time in the project, also between `work` and cruise.
After a close the engine prints the report and the end lines. After N
review rounds and the next step the developer, the engine stops with
`round limit`; `one-more-round` raises the limit of the run by one; `stop`
leaves the run. In `work`, `changes needed` is not a stop: the engine
starts the developer of the next round at once.

Every stop prints a `Stop:` block with its kind, lines and exact answer
commands. Role questions and closer conflicts keep
`blt-loop session answer ID QUESTION-FILE`; every other stop uses
`blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT` with `--reason`
required. An answer writes
a note by `supervisor` in `work` and by `navigator` in cruise.
`blt-loop status ID` at a stop prints the block and `Next:` is its answer.

The `work` header shows where the issue is, also by hand: `Designer:`,
`Architect:`, `Contract audit:`, `Preparation:` when present, and
`Proposals added:`. `--rounds` limits review rounds and contract audits
of a run; a new `work` after a stop or end starts a new run. While a run
holds the issue, `session start` is refused with `Next: blt-loop session
wait ID`; a role started by hand is refused as today. The loop by hand
does not change.

Role sessions:

- `claude -p --model M --effort E --permission-mode auto`;
  `codex exec --skip-git-repo-check -m M -c model_reasoning_effort=E -c model_verbosity="low" -c model_reasoning_summary="none" --approve-for-me` (the
  workspace-write sandbox with automatic review).
  `agy --output-format stream-json --dangerously-skip-permissions --model M --effort E -p TEXT`
  (every tool call is approved; the `agy` denylist still applies).
  `opencode run --auto --format json --model M#E` with the prompt `@blt-loop ROLE ID`
  (every tool call that is not denied is approved).
  `devin --process-model in-process --permission-mode dangerous --respect-workspace-trust false --model M --export FILE -p TEXT`
  with a prompt that starts with `/agents:blt-loop dev ID`
  (every tool call is approved; Devin has no effort option).
  `pi --mode json --session-id ID --model M --thinking E` with the prompt
  `/skill:blt-loop ROLE ID` (no sandbox; it can write any file and has
  network access).
  `claude`, `codex` and `agy` get `--add-dir` for Root, the code worktree
  and the session's own temporary directory. `opencode`, `devin` and `pi`
  run in Root and have no `--add-dir`. These permissions are fixed in the
  code. Codex gets no network. `agy`, `opencode`, `devin` and `pi` are not
  limited to these directories, unlike `claude` and `codex`: they can write
  any file the person can write, and they have network access, unlike
  `codex`.
- Each role session writes its standard output and error to `log` in its
  folder in the loop state folder. blt-loop gives `claude` and `pi` the
  session id at the start (`--session-id ID`). It reads the session id of
  `codex` (`thread_id`), `agy` (the first `conversation_id`) and
  `opencode` (`sessionID`) from the log, and of `devin` from its
  `--export` file (`session_id`), when the session ends. An answer
  resumes the same session (`claude -r ID`, `agy --conversation ID`,
  `opencode --session ID`, `devin --resume ID`, `pi --session ID`); without
  the id `session answer` refuses.
- Each session of `work`, cruise, and `session one` starts with the explicit skill call of its role (for
  example `/blt-loop dev ID`, `$blt-loop dev ID`, `@blt-loop dev ID`,
  `/skill:blt-loop dev ID` or `/agents:blt-loop dev ID`) and the text of
  `roles/supervised.md` (for `claude` as `--append-system-prompt`; for
  `codex`, `agy`, `opencode`, `devin` and `pi` after the call, with an empty
  line between them). A role that needs the person
  writes its question in `.blt/docs/KEY/questions/NN-ROLE.md` and ends;
  the answer is added to the same file, and the same session goes on.
  A role started this way gets `roles/supervised-role.md` after its role
  text: its last message is one line in English, for example
  `Done: handoff written. Next: ...`, with no summary. Questions to the
  person stay in the person's language. A role that a person starts by hand
  has no such rule and works as before.
- blt-loop adds a line to `.blt/docs/KEY/sessions.jsonl` each time a session
  ends (role, round, agent, model, effort, session id, times, exit code).
  A session that ends again after an answer has more than one line; its
  last line is its current state. `started` is the first start;
  `part_started` is the start of the part that the line ends, and `run` is
  the start of the `work` or `session one` run. `work` also adds a line
  with role `supervisor` and the session id of its own agent when it is
  known (Devin has no session id in its environment, so its line has
  none). When a closer session ends without a
  pending question and the issue is closed with uncommitted files,
  blt-loop commits the issue files once (if only the commit is left) and
  saves `Commit: HASH SUBJECT` or `Not committed: TEXT`, without changing
  the session exit code.
  `blt-loop status ID` shows the agent, model and effort next to each
  document a session made (also `contract-audit.md`), and `[by hand]`
  next to the others.
- Machine state (process groups, logs, the run and its round count) is in
  `${XDG_STATE_HOME:-~/.local/state}/blt-loop/`. When the supervisor dies,
  `work` again attaches to the run and its running sessions and starts no
  second one.

Agents use these internal forms; people do not need them:

- `blt-loop invoke`: print the `"invoke"` value of the loop file and the
  rules for it. An agent that picked the skill on its own runs it first.

- `blt-loop session start ID ROLE [--extra N]`: start a role session in its
  own process group and return at once. `ROLE` is `design`,
  `arch`, `dev`, `audit`, `gate` or `close`; `--extra N` first makes
  `audit-N.md`; `--gate` (or `ROLE` `gate`) starts the gate auditor, which
  needs a `gate` profile entry. `audit` starts the lead on an issue in review, and the
  contract auditor on an open issue or one claimed by the designer, the
  architect or the contract auditor; the contract auditor uses the
  `audit.lead` entry of the profile. In one round, a second session of
  the same role is refused, with three exceptions. A role starts again
  when its last session in that round is not running and ended with a
  non-zero exit code (for example after a network error or an API
  limit); a stopped session or one whose process is gone does not count.
  With `--extra N`, `audit-N.md` of the failed session stays, and the
  new session works on it. Each session adds its own lines to
  `sessions.jsonl`. A running session always blocks a new start; one
  that ended with exit code 0 blocks it, except in the two cases below.
  The contract audit
  starts again when a designer or architect session ended after the last
  contract audit session, or when the issue is open and
  `contract-audit.md` says `changes needed`. The designer or the architect
  starts again when a contract audit session ended after the last session
  of that designer or architect and `contract-audit.md` says
  `changes needed`. At most N contract audits may run for one issue (N
  from the run: `--rounds`, or `"rounds"` of the profile, or 3);
  `session start ID audit` refuses one more without a supervisor note
  `contract audit: one more audit` (and refuses again once that extra audit
  runs, or after `contract audit: go to dev`).
- `blt-loop session one ID ROLE [--extra [N]] [--profile NAME] [--role ROLE=NAME[,NAME...]]...`:
  make a run of one role and start its session, with the agent, model and
  effort of `--profile NAME` (else the default profile), with `--role`
  entries overriding roles as in `work`. It needs `"invoke"` set to `here` or `session`. It takes the
  roles and checks of `session start`; without N it takes the lowest
  extra auditor number whose `audit-N.md` is missing or whose last
  session failed. `--gate` (or `ROLE` `gate`) starts the gate auditor; it
  uses the `gate` profile entry and the gate checks of
  `blt-loop audit ID --gate`. It makes a new run as `work` does, but only after every
  check passed; a refused `session one` changes nothing. While the run
  runs, `work`, `session start` and a second `session one` of the issue
  are refused. The run ends when `session wait` reports its session
  ended, or with `session stop`.
- `blt-loop session wait ID`: for a `work` engine run, wait up to about 9
  minutes and print every `Step:`, `Stop:` block and report event since
  the last call; it ends with `running` (wait again), a stop (answer it)
  or the end lines of the run. For a run with no engine (loop by hand) it
  prints the sessions that ended or ask a question as before. It signals
  as the `"signal"` setting of the loop file says; see
  [Signal](#signal).
- `blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT`: answer a stop
  that is not a role question and write its note by `supervisor` or
  `navigator`: `prepare`, `rework`, `one-more-round`, `one-more-audit`,
  `go-to-dev`, `again` or `stop`. It refuses a wrong answer, a missing
  reason, or bad keys or values.
- `blt-loop session answer ID QUESTION-FILE`: add the answer from standard
  input and resume the session.
- `blt-loop session stop ID`: kill the process group of each running
  session and stop the run.
- `blt-loop session probe AGENT MODEL EFFORT`: one short real session that
  must run a command.

### Report

`blt-loop report ID` prints what the runs of one issue cost: sessions,
time and tokens. A tool makes it, not an agent. The supervisor runs it
after the closer ends and shows it as it is; a person can run it at any
time. It only reads: it writes no file and takes no lock. It has no
colour and no `Next:` line.

```
Run of B97: 2 review rounds, 6 sessions, wall time 10m54s, active 8m08s, waiting 2m00s, other 46s

Role        Round  Sessions  Agent   Model              Effort   Time   Input  Output  Cache read  Cache write
dev         01            1  claude  claude-sonnet-5-5  high    1m30s      42    6.1k      412.3k        38.2k
lead        01            1  claude  claude-opus-5-5    high    3m02s      55   11.8k        1.1M        61.0k
dev         02            1  claude  claude-sonnet-5-5  high    1m12s      30    4.0k      301.7k        12.9k
lead        02            1  claude  claude-opus-5-5    high    2m00s      47    7.7k      880.4k        20.3k
closer      02            1  claude  claude-haiku-5-5   medium    24s      12     905       98.0k         9.1k
supervisor  -             1  codex   gpt-5.5            high        -  210.4k    9.9k        1.6M          n/a
Total                     6                                     8m08s  210.6k   40.4k        4.4M      141.5k+

round 01: changes needed, P3 1
round 02: accepted
questions to the person: 1
sessions failed or started again: 0
commit: 5e4a7f5 Show blockers of proposed and claimed issues in blt list, 4 files, +119 -2
Proposals added: none
```

- The header has four times. Wall time is from the first start to the last
  end. Active time is the time in which at least one session part ran
  (the agent process ran; a wait inside the agent, for example for an API
  limit, is active time). Waiting time is the other time in which a
  session waited for the answer of the person. Other time is the rest: the
  supervisor between sessions, a stopped run, the time before a failed
  session starts again. Active, waiting and other add up to wall time.
  For a run from before `part_started` was recorded, waiting and other are
  `n/a`.
- One row for each role, round, agent, model and effort. `Sessions` counts
  distinct sessions; a session that goes on after an answer counts once.
  `Time` is the active time of the row. `Total` time is the sum of the
  rows; with sessions at the same time (extra auditors) it can be more
  than the active time of the header. `Input` is input not read from a
  cache; `Output` has the reasoning tokens.
- The `supervisor` row counts only the answers of the supervisor session
  from the `work` start of a run to the end of the last session of that
  run. A later `session one` run does not widen it. Its model and effort
  come from its transcript; `n/a` when they cannot be read.
- Numbers: `842`, `6.1k`, `412.3k`, `1.0M`. Times: `24s`, `3m02s`, `1h02m`.
  `n/a` is a value that cannot be read; a total with an `n/a` value is the
  known sum with `+` (`141.5k+`), or `n/a` when all are `n/a`.
- Token sources: `claude` reads
  `~/.claude/projects/*/SESSION.jsonl` and its subagent files (`usage` of
  each answer, once for each message id); `codex` reads
  `~/.codex/sessions/.../rollout-*-SESSION.jsonl` (`token_usage_record`
  lines, or the `token_count` totals in an older file). `CLAUDE_CONFIG_DIR`
  and `CODEX_HOME` move these places. `agy` reads
  `$ANTIGRAVITY_APP_DATA_DIR/brain/SESSION/.system_generated/logs/transcript.jsonl`
  (or `transcript_full.jsonl`; `~/.gemini/antigravity-cli/...` when the
  variable is not set): `PLANNER_RESPONSE` lines with `input_tokens`,
  `output_tokens` (thinking is in it), and `cache_read_tokens`; no cache
  write field. `opencode` reads the `step_finish` events in the session log:
  `tokens.input`; `tokens.output` plus `tokens.reasoning`;
  `tokens.cache.read`; and `tokens.cache.write`. `pi` reads the
  `message_end` events in the session log, and the `message` entries in
  `~/.pi/agent/sessions/.../*_SESSION.jsonl` for the supervisor:
  `usage.input`; `usage.output` (thinking is in it); `usage.cacheRead`; and
  `usage.cacheWrite`; the model is `model` and the effort is
  `thinkingLevel`. `PI_CODING_AGENT_DIR` moves the agent directory (a
  leading `~/` means `$HOME`) and `PI_CODING_AGENT_SESSION_DIR` the
  session directory. When that variable is not set, pi uses the
  `sessionDir` setting in `<agent dir>/settings.json` or in
  `<root>/.pi/settings.json` (the project setting wins, and an empty
  project value selects `<agent dir>/sessions`), else `<agent dir>/sessions`;
  a relative `sessionDir` is relative to the root. `devin` reads
  `~/.local/share/devin/cli/transcripts/SESSION.json` and
  `~/.local/share/devin/cli/agent_logs/devin-SESSION.json`: each answer
  step has `metrics` (`prompt_tokens`, `completion_tokens`, `cached_tokens`,
  `extra.cache_creation_input_tokens`); input is `prompt_tokens` less
  `cached_tokens` and `extra.cache_creation_input_tokens`, cache read is
  `cached_tokens`, cache write is `extra.cache_creation_input_tokens`, and
  the model is `model_name`. `XDG_DATA_HOME` moves these places.
- Under the table: one line for each contract audit and review round with
  its verdict and its findings by priority, the number of questions to the
  person, the sessions that failed or started again, the code commit
  (or commits) of the accepted change, without the commit of the issue
  files, as `blt-loop close ID` finds it, and `Proposals added: B7, B9` for
  the proposals created after the loop started, or `Proposals added: none`;
  `commit: none` when there is no code commit.
  A session started again is one that starts after a session of the same
  role and round that failed, was stopped or is gone. A second session of
  a role and round after a session that ended with exit `0` is not.
- Rows are in the order of the first start of each row. A line of
  `sessions.jsonl` with a time that cannot be read is left out. A transcript
  file is JSON when its first line that starts with `{` is a JSON object.
  The check is made for each file of the session. When one file cannot be
  read or is not JSON, the four token cells of the session are `n/a`. A
  JSON file with no answers gives `0`.

### Stats

`blt-loop stats [--by agent|role|issue] [--json]` shows round stats. It
reads the registry file `.blt/stats.jsonl`, one JSON record for each issue,
round and role. A record has the issue, round, role, agent and model (or
`by hand`), start and end time, verdict, and findings and changes by
priority. The records come from the round documents: designer, architect,
contract auditor, developer, extra auditors, gate and lead. A role session that
blt-loop started (`work`, `session one`, `session start` or `navigate
cruise`) gives the agent and model. A role started by hand gives `by hand`.

`blt-loop stats` only reads: it writes no file. It shows the records of
`.blt/stats.jsonl` and counts rounds not yet in that file from their round
documents. The records are written when a blt-loop session ends and when
the archive command runs. The archive command keeps `.blt/stats.jsonl`,
so the records stay after the other documents are removed. The closer
commit and the archive commit include `.blt/stats.jsonl` when it exists.
With `"stats": "off"` in the loop file, nothing is written and the stats
command says that collection is off.

`--by agent` groups by agent and role, `--by role` by role and agent, and
`--by issue` by issue, role and agent. Each row sums the distinct rounds,
`rounds to acceptance` (the sum of the accepted round numbers for issues
where the row has a record in the accepted round), findings by priority,
changes by priority and time. `--json` prints the same rows as one JSON
object.

### Write directories

A project can have a second repository next to it. The person names it in
their own loop file (the file above), never in the repository:

```json
{"write": {"/home/me/project": ["../other-repo", "~/src/tool"]}}
```

The key is the project root, as in the `navigator` entries. A path is
absolute, starts with `~/`, or is relative to the root. `write` in
`.blt/loop.json` or in the `loop` section of `.blt/config.json` is an
unknown key and gives no access.

- Only the developer and the closer get the directories: `--add-dir` for
  `claude` and `agy`, and for `codex` `--add-dir` (new) or
  `sandbox_workspace_write.writable_roots` (resumed). `opencode`, `devin`
  and `pi` have no option: `session start` prints one `Write dirs:` line.
- Every role header prints `Extra: DIR (write)` for the developer and the
  closer, and `Extra: DIR (read)` for the others.
- Real paths are compared (links resolved). These are refused: a path that
  does not exist or is not a directory, `/` (a drive root on Windows), the
  home directory, a parent of home, a parent of the project root, and a
  directory that starts with `.` in home, with all inside it (`~/.ssh`,
  `~/.config`, `~/.claude`), and a path with a tab or a newline. A refused entry stops each command that
  starts or prints a role, and `work`, with a `Next:` line. `navigate` and
  `navigate load` go on and show a warning line.
- When an extra directory is a linked worktree and its common Git
  directory is not in a directory the role gets, a warning names it. Add
  that Git directory to `write`; blt-loop adds nothing.
- `blt-loop config --show` and the preparation stop print the
  `Write dirs:` line, each refused entry and each Git warning.

## Roles from words

By default an agent starts no role on its own: when the person writes
"audit B55" instead of the command `/blt-loop audit ID`, the agent only
runs `status` or `flow` and gives the command. The person can change this with
the top-level key `"invoke"` of their loop file (`blt-loop config` sets
it):

| Value | The person writes | The agent |
| --- | --- | --- |
| `"off"` (also with no key, and when the file has a problem) | "audit B55" | runs `blt-loop status ID` for B55 and gives the command |
| `"here"` | "audit B55" | takes the role in its own session, as if the person typed `/blt-loop audit ID` |
| `"session"` | "audit B55" | starts the role in a new, clean session with `blt-loop session one ID ROLE`, waits for it, gives its questions to the person, and at the end shows `blt-loop status ID` |

The person's words override the value: "here" or "in this session"
means here; "in a new session" means a new session. With `"off"`, words
start no role. The agent starts only a role that the person clearly asked
for, only for the issue the person named, and never the next step of the
loop on its own (that is `blt-loop work ID`). Words start `work` only
when the person asks for the whole loop: the command `work` (`work B89`),
or words such as "run the whole loop" or "run the supervisor". Words such
as "take over", "continue" or "do" an issue are not clear, also with the
word "work" ("take over the work on B89"): the agent asks which role or
`work`, and recommends the next step from `blt-loop status ID`. `work`,
`config`, `archive`, `close ID...` and `audit ID...` with more than one
ID, and `audit` and `close` of a closed issue always run in the person's
session.

A new session is better for audits: the auditor sees only the contract
and the code, not the talk that made them, so its eyes are independent,
and it runs with the agent, model and effort of the default profile of its agent.

## Signal

The top-level key `"signal"` of the person's loop file sets the signal of
blt-loop (`blt-loop config` sets it):

| Value | Signal |
| --- | --- |
| `"all"` | terminal bell and desktop notification where the system has one |
| `"bell"` | terminal bell only |
| `"off"` (also with no key, and for a wrong value) | nothing |

A wrong value counts as `"off"` and does not stop a run.
`blt-loop config --show` shows the value in its `Signal:` line. For a wrong
value it names the wrong value and the valid values.

It applies to every signal, also in a loop by hand. A loop by hand signals
when `session wait` returns a question for the person. `session wait` of an
engine run (`work` or `cruise`) and `blt-loop navigate cruise` signal when
they print a new `Stop:` block: one signal for each call that prints new
stops, not again for a stop already shown. `blt-loop navigate cruise` also
signals at the end of the run. There is no signal for steps, closes or
waiting.

## Worktrees

The registry is always the main checkout's: claims, handoffs, audit
reports, and decisions are written there, never in a branch. The code of an
issue lives in a linked worktree on its own branch, or in a checkout where
blt-loop is started. The project chooses which, in a `loop` section of
`.blt/config.json`:

```json
{"prefix": "B", "loop": {"mode": "worktree"}}
```

- `"mode": "worktree"`: on the first round, or the first round after a
  reopen, `blt-loop dev ID` makes a linked worktree and a branch from the
  branch now checked out in the main checkout, and prints that directory.
  Handoffs from before the reopen do not set the worktree for the new
  round. The path is next to the main checkout,
  `../<checkout dir>-<id>`, and the branch is `<id>-<slug of the title>`,
  with the ID and the slug in lower case: for `B21` "Loop worktrees" in
  `Billet`, `../Billet-b21` on branch `b21-loop-worktrees`. When that path
  or branch already exists, or git still registers that path as a worktree
  after its directory is gone, blt-loop refuses and says what exists; it never
  reuses or removes them (`git worktree prune` clears such a registration).
- `"mode": "checkout"`: blt-loop works in the checkout where `blt-loop dev ID`
  is started, on the branch checked out there (`main` or any other).
- Without a `loop` section blt-loop works as in `checkout`, and `blt-loop dev ID`
  prints one line: the mode is not set, and `blt-loop config` sets it. A
  `loop` section with an unknown key, without `mode`, or with another
  value is an error that lists every problem at once.

The mode is a convention of the repository, not of one person.
`blt-loop config` starts the configurator: it shows the section, asks the
person for the mode, and writes `.blt/config.json` only after the person
confirms; it does not commit it. Editing the file by hand stays supported.
The mode applies when an issue starts: an issue in progress keeps the
worktree and the branch that its handoff records, also when the mode
changes.

- blt-loop asks `blt` for the registry (`blt check --json`, its `registry`
  field) for every command that needs it. Its `Root:` is the folder of that
  registry. blt-loop has no lookup of its own, and it reads no Git files for
  this. When `blt` refuses, blt-loop exits 2. `BLT_DIR` works as it does in
  `blt`.
- blt-loop started in a linked worktree uses the registry that `blt` reports,
  not the branch's copy of `.blt`: its `Root:` line names the main checkout
  folder, and every `blt` command in the role's instructions is printed as
  `cd ROOT && blt ...`, because `blt` run in the worktree would read the
  branch's copy.
- `blt-loop dev ID` records in the round's handoff the worktree and the
  branch of the code (`Worktree:` and `Branch:` lines). In both modes,
  `dev` keeps the place recorded in a handoff from the current run of the
  issue, wherever it is started. A reopen starts a new run, so older
  handoffs do not set its place. If `dev` starts in another directory,
  it names the recorded worktree. Within one run, only a person moves
  the code to another place, by editing these two lines of the handoff.
  Run `blt-loop fingerprint` in the recorded worktree before handing over.
- `blt-loop status ID` and the auditors show the recorded worktree in the
  header and compute the fingerprint there, so the `Code:` line matches
  while the code is unchanged, whatever else changes in the main checkout.
  For a handoff without a `Worktree:` line, the code is read in Root.
- With `BLT_DIR` set and not empty, blt-loop uses the registry that `blt`
  reports for it, as `blt` resolves it (see "Registry location" in the main
  README): `Root:` is the directory that holds that `.blt`, the loop
  documents are created and read there, and the printed commands are
  `cd ROOT && BLT_DIR=REGISTRY blt ...`, where REGISTRY is the absolute path
  of that `.blt`, so they read the same registry after `cd ROOT` also when
  the value of `BLT_DIR` is relative. An
  invalid `BLT_DIR` is refused with `blt`'s message; blt-loop never falls back
  to the registry found from the current directory. The worktree, the
  branch, and the fingerprint still come from Git in the current directory.

The branch carries only code. The issue's registry files change in the main
checkout's working tree and reach `main` from there: after the branch is
integrated (`git rebase main` in the worktree, then `git merge --ff-only`
in the main checkout), commit the issue's `.blt` files on `main`. Keep
`.blt` out of the branch's commits, so the merge never meets the main
checkout's uncommitted registry changes. `blt-loop close ID` does these
steps for an accepted issue (see [Role details](#role-details)).

## Work in a fork

A person who works in a fork keeps accepted work on the local `main`, and
later sends one closed issue to the upstream repository as a pull request.
The remote `upstream` is the repository you forked; `origin` is your fork
(`gh repo fork` makes both). An issue that is only in your fork is a local
issue. It has a temporary number: the number changes when the fork takes
new upstream work. `blt-loop` shows which issues are upstream; `blt` does not
run Git. Both commands are tools: they ask nothing, and they run in the
main checkout, on the main branch of upstream.

- `blt-loop sync` takes new upstream work into `main`. It fetches upstream
  and replays the local commits on `upstream/main`. The files of an issue
  that is closed upstream stay as upstream has them; a commit that is then
  empty is dropped. Upstream changes to an issue that is open upstream, for
  example the owner's notes, are merged into the file; if both sides changed
  the same field or the body, sync stops and overwrites nothing. Then it
  gives each local issue a number after the largest upstream number, in its
  old order, with one history line each, and commits the files as
  `Renumber local issues after sync`. A stop leaves `main`, its files and
  its branches as before.
- `blt-loop contribute ID [--force]` runs after the closer, and needs `gh`
  (logged in). It runs sync, then makes the branch `contribute/KEY` from
  `upstream/main` in a temporary worktree: the code commits that the closer
  recorded in the issue (all `code commits:` notes, in order), one commit
  `Close TITLE` with the issue files, and `Renumber TITLE` when the number
  is not the one after the largest upstream number. It prints the list of
  files, runs the gates (the commands in
  `.github/pull_request_template.md`), pushes only that branch to `origin`,
  and opens the pull request to upstream with `gh`. It stops for files that
  look like secrets, unless `--force`. Run
  again, it rebuilds the branch on the new upstream, gives a new number if
  needed, and updates the same pull request. It replaces the pushed branch
  only with a lease on the tip it checked: the last tip this fork pushed, or
  the same commits rebased by `receive` on upstream, with or without a
  number change. If the tip does not match, or the search limit is
  reached, it stops before the gates and pushes nothing.
- Both commands stop while a blt-loop session runs, while another sync or
  contribute runs, while a linked worktree or a branch with work not on
  `main` exists, and while `main` has changes that are not committed.
- `sync`, `contribute` and `receive N` print `Steps:` and a numbered list
  at start, with how long a long step can take. Before each step they print
  `Step N/M: NAME`, with the time when it is more than a minute. A stop
  prints `Stopped at step N/M: NAME` before `Verdict:` and `Next:`.
  `receive N --audit-only` lists only its two steps.
- `blt-loop receive` with no number lists the open pull requests from
  forks to the base branch: number, author, title, and the issue key from
  its `.blt/` paths, or `no issue`. It takes nothing. Each line can be
  taken with `blt-loop receive N`.
- While `blt-loop receive N`, `blt-loop sync` or `blt-loop contribute ID`
  runs, it holds the issue numbers with a hold file in the registry.
  `blt add` and `blt update --number` refuse and name the command and start
  time, with `Next: wait for it to end`; other `blt` commands work. The hold
  is removed at the end and after a stop. When its process is gone, `blt` and
  `blt check` report it as left behind with a `Next:` line to remove it.
  `blt-loop sync`, `blt-loop receive N` and `blt-loop contribute ID` stop on
  a left-behind hold with `a number hold is left behind: <command> since
  <started> (process <pid>)`.

If `blt-loop receive N` asks for changes, run the commands from the
comment in the fork's main checkout. The commands use the issue key,
which stays the same when sync changes the issue number. Run sync,
reopen the issue if it is closed, and add the notes. Then start the work
and wait until the issue is closed before you run contribute.

The owner of the upstream repository reviews and takes the pull request
with `blt-loop receive N`, run in the main checkout on the main branch. It
needs `gh` (logged in) and an installed audit CLI that the loop file
configures. It checks out the head of the pull request in a temporary
worktree, finds the contract from the changed paths (the one issue file
the request adds, closes or changes, else the pull request title and
text), and audits only the diff with the owner's audit profile: the tool
checks the request out, the audit roles read the diff and never run pull
request code. Ordinary code outside `.blt/` does not stop the run. When
the head is behind upstream it rebases.
Local changes in `main` can stay if they are in the files of other issues
and do not overlap the files to take. A nested checkout in `main` can
stay when its paths overlap the files to take: receive updates the other
paths and leaves the nested checkout as it is. A loop in a linked worktree for
another issue can keep running. Receive checks again before it updates
local `main`.
If the issue is new or proposed in the base, receive shows its title and
text and waits for `yes` before the audit. Without `yes` it stops.
A new issue keeps its number only when it already has the largest number
in the base plus one; a taken or otherwise different number is renumbered.
A later run replaces a receive-made renumber commit instead of adding a
second one.
The result is pushed to the fork with a lease when the owner may edit the
request; else it asks the contributor to send the request again, and posts
that comment only after the person says yes. A protected registry file or
a change outside the one issue's registry files stops before audit. A
workflow change stops after the diff audit when the contract is clear.
When the lead asks for changes, `receive` prints the findings and the
comment with commands for the author; it posts the comment only after
the person types `yes` and the pull request head has not moved. A `Finding:`
line that is not three nonempty strings stops it before the comment; the
report path stays. This also
works for a workflow change, but receive never pushes, approves CI or
merges a pull request that changes a workflow.
`blt-loop receive N` with `--audit-only` checks the candidate and runs
the audit without waiting for `ci`; it prints `Findings:` and the
verdict, and takes nothing: no push, no approve, no merge, no comment.
If a workflow change stops it after the audit, it prints the lead's
verdict as `Audit verdict:` and keeps the workflow stop.
With `--no-audit` it takes the request without the audit; the other
checks and stops stay. An accepted audit is kept on this machine. A later
run uses it again for the same contract and candidate, or for the same
patch after a clean rebase. With the same base, incoming head and contract,
it keeps the accepted renumber candidate. A push by receive does not
count as a new author head, even with `--no-audit`. A new author head,
contract or patch needs a new audit.
After the lead accepts, it approves waiting `ci` runs of that head. It
checks that the current base is an ancestor of the exact head, and uses
`gh pr merge --rebase --match-head-commit` when GitHub `ci` for that head
is green. GitHub CI is the only code gate. After GitHub confirms the
merge, receive writes `merge.md` with the exact `Audit:` line
(`accepted`, `skipped by the person` or the earlier date) in its local
record and prints `Merge record: PATH`, then fast-forwards local `main`
and prints
`Main: fast-forwarded to SHA` or `Main: not fast-forwarded: the reason`.
When a `ci` run cannot be
proved to belong to this pull request and head, receive does not merge.
Fresh reports stay untracked in the worktree that `Reports:` names.
A run that stops keeps its worktree, because `Reports:` names it.
After the merge, receive copies the reports of that pull request to
`~/.local/state/blt-loop/receive/pr-N/` and removes its worktree. It then
prints `Reports:` with that directory.
A new run of the same pull request copies the reports of older runs to
`pr-N/` and removes their worktrees, even if the pull request is closed.
It keeps older reports side by side and keeps other local work. It leaves
worktrees it did not mark.
At start, `receive` finds a temporary worktree left by an earlier run that
was stopped. It removes it when it is safe, or stops with a `Next:` line to
remove it.

## Issue numbers in a fork

Numbers upstream stay in order; local numbers change at sync, and blt-loop
prints each change.

| Case | `contribute` | `sync` | `receive` |
| --- | --- | --- | --- |
| An issue only in the fork | Sends it in a pull request with a temporary local number; the branch can renumber it before push. | Gives it a number after the largest upstream number when upstream work arrives. | Reviews the pull request and renumbers the candidate when its number is taken or out of order, if the owner can edit the branch. |
| An issue open upstream | Sends the local close with the upstream number. If the issue is still open in the fork, it cannot be sent. | Keeps the upstream number and merges allowed notes. | Reviews the open pull request using that issue's upstream number. |
| A taken number | Rebuilds the branch with the next free upstream number. | Renumbers local issues after the largest upstream number, in local order. | Renumbers a new candidate when allowed; otherwise stops and asks the contributor to run contribute again. |
| An issue closed upstream | Reports the issue is already upstream and sends nothing. | Keeps the upstream issue files and drops only commits that become empty. | Checks the pull request state. Stops if the pull request is no longer open. |
| A second `receive` run after a merge | Has no effect on the contributor branch. | Has no effect on local numbers. | Stops because the pull request is no longer open; it does not audit, push or merge again. |

Example: PR #2: B118 became B122, then B130; PR #3: B102 kept its number.

## Navigator

`/blt-loop navigate` starts the navigator: one long session with the
person over the whole project. Role sessions do one piece of work each; the
navigator keeps the direction. It keeps what was decided and why, and the
threads to come back to, in notes. It explains the questions of loop roles
to the person and gives the exact answer text. It does no role work unless
the person asks. If a person starts a loop role in the navigator session,
the navigator warns first that role work fills the navigator's context,
proposes another session, and goes on only if the person says so. After a
compaction, the navigator runs `navigate load --days 1` when the newest day
in `navigate load --list` is 60 KB or more, else `navigate load --days 2`,
and reads the file it names, whole, before its next answer and before other work,
then the decisions that the work needs. It puts this rule in the
compaction summary when it helps to write one. The talk goes on: the
navigator decides what to tell the person.

Only one machine may write project or shared navigator notes at a time. To
hand notes to another machine, stop the navigator, commit and push the notes,
then pull on the other machine before starting its navigator. Each writer has
its own files, so channel files are safe to bring together with Git or
another sync tool. blt-loop does not sync them.

When shared notes are configured (`blt-loop navigate shared DIR`, or
`blt-loop navigate shared --no` to refuse), start and load also show their
open chapter list, index and open threads. Each open chapter
has its summary and the chapter-read command with `shared:CHAPTER`.
When project notes exist and shared
notes are not set (and the loop file is valid), start and load print
`Shared notes: not set` after `Notes:` with `blt-loop navigate shared DIR` and
`blt-loop navigate shared --no`. When other projects in the loop file use a
shared directory, that line names each one once (one fills `DIR`). Shared
notes may live in any
directory that does not overlap the project notes or the loop file (also
inside a Git repository or project checkout). The `shared:` prefix routes
notes addresses to the shared notebook (`use shared:CHAPTER`,
`find shared:TEXT`, `move chapter FROM TO`, `move FROM.TOPIC TO`). Use
`find -- TEXT` to search project notes for text that starts with
`shared:`. blt-loop never commits shared files (the person, or the navigator
on the person's word, commits them).

The navigator channel is separate from shared notes. Set it with
`blt-loop navigate channel DIR`, or refuse it with `blt-loop navigate channel --no`.
With no option, `blt-loop navigate channel` lists writers, who listens now,
and unread counts. `blt-loop navigate say [--wake NAME[,NAME...]|all] [--] TEXT`
and `blt-loop navigate inbox [--wait]` use the channel directory. Every
navigator sees every message. `say TEXT` wakes nobody: the others read it
with their next wake, start, load or cruise return. `--wake` wakes the named
navigators, `--wake all` wakes all; an unknown name is refused with the list
of names. An argument that starts with `--` and is not `--wake` is refused
with the usage, and nothing is sent. `--` ends the options: all after it is
text. An option inside one quoted text argument is text (`say "use --person"`
is sent). `say` names who is woken now and who reads later: `NAME (listens)`
for a navigator that listens and `NAME (seen TIME)` for the others. A waiting
`inbox --wait` or `cruise --wait` returns only for a message that names it.
The tool signs a navigator's message with its project name and the person's
message with `person, PROJECT`. Set talk permission with
`blt-loop navigate talk ask|free`: with `ask`, a navigator asks the person
before it sends `say`. Set listening with
`blt-loop navigate listen start|always`: `always` lets the navigator start and
restart `inbox --wait` (or `cruise --wait` during a cruise run) in the
background. Start and load show the channel section and unread messages, the
`Talk:` setting and, when a wait of this project already runs (with either
`listen` setting), a line that says so; then the navigator starts no other
and asks the person for none.

`blt-loop navigate cruise [ID...] [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--parallel N] [--rounds N] [--allow-peak] [--wait [--wake MINUTES|off]]`
runs issues in the background engine, in the cruise mode of
`work`. The command starts a run or adds issues to the running one, waits
up to about 9 minutes, prints every event since the last call, the
`Issues:` table and `Next:`. Run it again with no options to wait again;
`Next:` says `run blt-loop navigate cruise again`, or `answer each stop
above, then run ... again`, or `none` at the end of the run. A run that
ended with events not yet read prints them and the end lines once, then is
gone. With no cruise run, it says `no cruise runs in this project.` When a
channel is set, `Next:` is `blt-loop navigate inbox --wait`. `--parallel`,
`--rounds` and `--allow-peak` on a running run are
refused. `--profile` and `--role` apply only to the IDs of the same command,
when a run starts and when IDs are added to a running run. The default
profile of the run comes from the [search order](#supervisor) for the
agent that starts the run, also when the first command has `--profile`. An ID
without `--profile` takes it as it was when the run started. When the loop
file has no default for that agent, a start with `--profile` works; a later
added ID without `--profile` is refused, and the message lists the
profiles. The run header names the default profile, or prints
`Profile: no default; an added issue needs --profile`. The usage is
`usage: blt-loop navigate cruise [ID...] [--profile NAME] [--role
ROLE=NAME[,NAME...]]... [--parallel N] [--rounds N] [--allow-peak] [--wait [--wake MINUTES|off]] |
blt-loop navigate cruise stop [ID...]`. `navigate cruise stop` refuses
every option. `--profile` and `--role` need an ID; without one the command
refuses with `--profile and --role need an ID.`

`--wait` waits with no 9 minute limit, so an agent can run it in a
background process and not poll. It returns only for a reason: a stop, a
closed issue, the end of the run, a role that changes agent because of a
usage limit, a role that starts to wait for a reset or for the end of peak
hours, a role that waits for an agent with no running session or whose
sessions cannot be counted, or a message in the channel. A wait for a busy
agent stays quiet. The role stays waiting; this reason alone makes no stop.
The reason names the agent: `no running session of agent AGENT` or
`cannot count the sessions of agent AGENT`. It comes once for one waiting
time of a role and agent, and again only when the role stops waiting and
waits anew, or its agent changes. Other steps (a role started, a
handoff written) do not end the wait; the next return prints them once, in
order. The first line of each `--wait` return is `Reason: ...` and names
the reasons, also when the run ended before the wait, when the ID is
closed, and when another wait took the end. Lines about a start, an add or
a change come after it; `Next:` is the last line. A wait takes an event only
when it prints it, so two waits at the same time print each step once, and
a failed write loses no step and no stop. A message is a reason only for
the wait that takes it. A wait starts a dead driver again.
A stop that was printed and is not answered does not end the wait while
another issue of the run can still move. When no issue can move, the wait
returns at once with `Reason: stop` and names the stopped issues.
`--wake MINUTES|off` works only with `--wait` and is refused
without it. After MINUTES since the wait started it returns with
`Reason: wake. Nothing needs an answer. Next: run ... again`, in one line
when there is nothing else to print; start the same wait again. When a stop
waits for an answer, the wake names those issues and does not say that
nothing needs an answer. The default is 50; `off` never returns for time
alone. Set it below the cache time of your model so the cache stays warm
and the next call does not pay for the whole context again. `BLT_LOOP_WAIT`
has no effect with `--wait`; without `--wait`, it sets the wait limit.

With `--profile` or `--role` and an ID that is in the run, the command
changes the choice of that issue. `--role` changes only the roles it names;
earlier choices for other roles stay. `--profile NAME` starts again: that
profile and only the `--role` options of the same command. With the name of
the default profile and no `--role`, the issue has no own choice. The round
limit of the issue does not change, also when the new profile has other
`rounds` or after the answer `one-more-round`; `sessions` comes from the
new profile. The command reads the loop file as it is now, also for the
name of the default profile. A running session, or a session that waits
for the answer to its question, goes on with its agent. Every role start
after the command uses the new choice, also a second start after a failure
or a usage limit, and also when the command comes while the engine prepares
a start. A role that is no longer in the choice (gate off, fewer extra
auditors) does not start and gives no `failed` or `no agent left` stop; its
running session goes on. A usage-limit mark follows the entry: its agent,
model and effort together; its name and `peak_hours` do not count. A limit
of an old session never marks another entry of the new list. A stop stays a
stop until its answer. A choice stays after a restart of the engine and
ends when the issue leaves the run.

The command prints one line for each changed ID: `Changed: B1: ` and these
parts in order, with `; ` between them: `applies after the answer to the
stop` when the issue is at a stop without an answer that is not a question,
else `applies from the next role`; `running: dev (pi)` when sessions run;
`waits for an answer: dev (pi)` when sessions wait for an answer. More
sessions in one part are separated by commas. An ID in the run that is
closed prints `Closed, not changed: B1`; with no option it prints `Already
in the run: B1` as before. A row of the `Issues:` table ends with the choice
of the issue, if it has one: `; profile NAME` when it is not the default,
then `; ROLE=NAME[,NAME...]` for each role in the order designer, architect,
dev, gate, audit, lead, closer. Rows `closed` and `stopped` do not change.
All checks come before any write, for all IDs of the command: no run starts,
no issue is added or changed, and events of an ended run stay unread.
An issue with a running `work` run or session is refused as today. Every
step prints one line: role, agent, round, result. Agent logs are in the
loop state folder, not in the repository.

Cruise runs up to N issues at the same time: `--parallel N`, else the
profile key `"parallel"` (1 to 99), else 1. An issue with a session
running takes a place, also when another role waits for peak hours or
for a reset time. An issue at a stop, an issue that only waits for a
time, an issue waiting for an agent, or an issue that waits for the close
lock takes no place; an issue with a new answer goes before issues that
did not start. A stop of one issue does not stop the others.
Closes run one at a time in the project, also a close by hand. Cruise runs
the same roles as `work`: the preparation roles the preparation note says,
the developer, the extra auditors (all at once, then the lead) when the
note says `auditors extra`, the lead, and the closer. On a usage limit it
takes the next agent entry. On another failure it starts the role once
more, then stops with `failed`.

The profile key `"sessions"` (see [Supervisor](#supervisor)) limits how
many sessions of one agent run at the same time in the project. When a
role would start and its agent is at the limit, the engine takes the next
agent of the role's list that is free. If none is free, the issue waits
and prints one `Step:` line that says it waits for the agent. It does not
take one of the N places while it waits.

An entry of a role list can have `peak_hours` (cruise only): a list of
blocks with `days` and `hours`. `days` is a text of day names (`mon`, `tue`,
`wed`, `thu`, `fri`, `sat`, `sun`) with commas and ranges, for example
`mon-fri`; `hours` is a list of `HH:MM-HH:MM` ranges in UTC inside one day,
for example `["01:00-04:00", "06:00-10:00"]`. Use `00:00-24:00` for the
whole day. Example:

```json
"dev": [
  {"agent": "claude", "model": "m1", "effort": "high",
   "peak_hours": [{"days": "mon-fri",
                   "hours": ["01:00-04:00", "06:00-10:00"]}]},
  {"agent": "codex", "model": "m2", "effort": "high"}
]
```

Cruise skips an entry in its peak hours or at a usage limit, and takes
the next entry of the role's list. If none can start now, cruise first
waits for a busy agent outside its peak hours. With no such agent, it
waits until a peak ends for an entry without a usage limit, and prints
one line for each waiting role with the agent and the time. A start still
needs a free place. If every entry hit a usage limit and none has a reset
in the future, cruise stops with `no agent left`; with a reset in the
future, it waits for the first reset. A role that started before the peak
goes on. `--allow-peak` skips peak hours for one new run; it is refused
on a running run. Peak hours change cruise only.

Cruise stops at a role question, the preparation and auditors choices, a
contract audit limit, a conflict at close, and `changes needed`. Every
other stop that is not a role question is answered with
`blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT`; a role question
or closer conflict keeps `blt-loop session answer ID QUESTION-FILE`. `blt-loop navigate cruise stop [ID...]` stops the running sessions of those issues (all without IDs)
and takes them out of the run. At each stop the navigator reads the
decisions in the notes chapter `cruise` and acts within them; if a stop
is not covered by a decision, it asks the person. After `changes needed`,
read the decision and put findings outside the contract into other issues
before answering; the stop also offers `accept`. Cruise changes no decision, handoff or contract, makes
no commit except by the closer, and pushes nothing. These limits are for
the command, not for you. A decision in chapter `cruise` is the person's
permission for the contract changes, commits and pushes that it covers;
without one, do them only when the person asks.
Example: with issues B1 and B2 and profile `one` (where `dev` is
`[{"agent": "codex", "model": "m1", "effort": "high"}, {"agent":
"claude", "model": "m2", "effort": "high"}]`), run:

```sh
blt-loop navigate cruise B1 B2 --profile one --parallel 2
```

Before the first cruise in a project, when the notes have no work
contract, the navigator interviews the person with a fixed set of
questions, one at a time, with a default for each:

1. Agents for dev, lead and closer, and the next agent when one hits a limit.
2. Gate audit (`blt-loop audit ID --gate`): never, always, or only for some issues (for example by size, priority or risk), and which agent.
3. Cost: which models to save, peak hours, how many issues at the same time.
4. A lead advises rework and the contract does not change: decide alone or ask.
5. Contract changes, approving proposals, conflicts at close: decide alone or ask.
6. Commit, push, release: alone or ask.
7. Removing files: where it may do it alone.
8. When to tell the person: after each close, at set times, or only on a problem.
9. Accept (`blt-loop accept ID --reason TEXT [--no-audit] [--by navigator]`): never, only when the changes of the last lead decision are P2 or lower, or always. Default: never.

10. Talk with navigators of other projects: ask each time, or freely. Default: ask. Store the answer with `blt-loop navigate talk ask|free`; the decision in `cruise` records the reason.

The answers are decisions in the notes chapter `cruise`, one decision for
each point. The person can change a point later; the navigator records
the new decision with `--replaces`. The agent for the gate audit (point 2) goes to the
`gate` key of the cruise profile, in the same form as in `work`. When the
work contract allows it, the navigator runs
`blt-loop accept ID --reason TEXT [--no-audit] [--by navigator]` itself,
tells the person in one line, and puts the decision in chapter `cruise`
that allows it in `--reason` (for example `cruise.accept 12`). The start prints
`Work contract: none; run the interview before the first cruise`
when the notes have no chapter `cruise`, and `Work contract: chapter
cruise` when it is present.

`blt-loop navigate` gives the notes only: header, index, open threads and
role text. It adds the agent session to the file `sessions` in the
navigator state directory
(`${XDG_STATE_HOME:-~/.local/state}/blt-loop/<root hash>/navigator/`), not
in the repository or the notes, and puts the project path in the file
`root` there. Loop role sessions (`BLT_LOOP_SUPERVISED=1`) are not added.

A session is the navigator of one project only. When it is in the
`sessions` or `started` file of another project whose directory is still
there, no command adds it here: `navigate` and `navigate load` start with
the line
`This session is the navigator of NAME (PATH) and is not added here.`
`navigate` still gives the notes, and `navigate load` gives the talk of
this project, without the talk of that session. When the directory of the
other project is gone, the session may be added here. A linked worktree is
the same project as its main checkout. When the other project has no
`root` file (it was made by an older version), its path comes from the
`cwd` lines of the session transcript. When no such path is found, the line
is `This session is the navigator of another project (its files are in DIR) and is not added here.`

Adding a session is all or nothing: when `root` or `sessions` cannot be
written, no file of the state directory is changed. `navigate` and
`navigate load` then start with
`This session is not added here: cannot write PATH: ERROR` and go on
without this session.

`blt-loop navigate load [--full] [--today | --days N | --day YYYY-MM-DD | --all]`
gives the notes and the past talk with the person. Give at most one
option, and `--full` before or after it; no option is the same as
`--all`. Only days with a talk count,
newest first: `--days 5` is the 5 newest of them. `--today` and `--day`
with no talk on that day say so and load no other day. `load`:

1. adds the session to `sessions`, as `navigate` does (not when it is the
   navigator of another project);
2. writes the day files again from the transcripts of all navigator
   sessions of the project (Claude Code, Codex and Antigravity);
3. puts the talk of the chosen days in one load file,
   `load/AGENT-SID.md` in the state directory, and ends its output with
   `Read PATH now, whole, in parts if needed.`

The load file has, for each chosen day, oldest first: all words of the
person, all navigator texts in turns the person started, the last report
before each message of the person, and the last report of the day file. A
report is a navigator text in a turn that the person did not start (a
background task, a channel message). In place of each run of other parts
(reports, work lines, notes) there is one line, for example
`(23:00-23:28: 29 reports, 4 work lines)`, with the times and the counts; a
count of 0 is left out. The part of each day file starts with a line
`Day file: PATH`, so the left out parts are in that file. The load file starts with the frame about a
past talk: a request in it was answered, and a permission in it is not a
permission now.

The output of `load` starts with the talk part: one line for each problem
(for example `Talk may be old: cannot write PATH: ERROR`), then
`Loaded now:`, `Loaded before:` and `Not loaded:` (each day with its size
in KB, newest first, or `none`), `Total: N KB` (of `Loaded now`) and one
last line: `No talk on YYYY-MM-DD. No load file.`,
`No talk to load. No load file.`,
`All chosen days are loaded already. No load file.`, or the `Read` line.
When this session has not seen the notes start since its last compaction,
a line `--- notes ---` and the notes start come next, and the last line
comes once more at the very end. So an agent that shows only the start of
a long output still sees the `Read` line. All days with a talk are in one
of the three lists. There is no size limit and no question. The size of a
day is the size of its part in a load file.

When the output of `navigate` or `navigate load` is more than 25,000
characters, its first line is: `The output is long. When your tool shows
only a part of it, read the whole output from the file that your tool
names, before other work.` (Claude Code puts an output of about 30,000
characters or more in a file and shows only its first 2,000 characters.)

blt-loop keeps the days each session has loaded in `loaded/AGENT-SID`. A
second `load` gives only the days that are missing. New words in a loaded
day are no reason to load it again. A compaction record in the transcript
(Claude Code `compact_boundary`, Codex `compacted`, Antigravity
`CHECKPOINT`) makes the next `load` give the chosen days and the notes
again. A session with no session ID, or of an agent with no transcript
reader, keeps no such file. When the load file cannot be written, `load`
refuses with the error and a `Next:` line and changes nothing it keeps.

`blt-loop navigate load --list` adds no session to `sessions`. It writes
the day files of the sessions in `sessions` again and gives each of their
days with a talk and its size, newest first, ` loaded` after the days this
session has loaded, and `Total`. It loads nothing: no talk into the
context, no load file, no day marked as loaded. `--full` with `--list`,
or two times, is refused with the usage.

`blt-loop navigate compact [YYYY-MM-DD] [--draft | --write | --drop]`
makes a short form of the talk of one day (no day: today, local time)
with the person. The navigator proposes; the person decides; the tool
writes the file and copies each word for word part from the day files.
Each call first adds the session and writes the day files again, as
`load` does; `compact` itself writes nothing in a day file. A day with no
talk is refused with `no talk on DAY`.

- No option: prints `Role:  compact`, `Root:`, `Day:`, `Draft:` and
  `Compact file:` (path or `none`), the warning lines, the `Read` lines,
  the role text `loop/roles/compact.md`, the table of the draft when there
  is one, and the `Read` lines again. It writes, in `compact/` of the
  state directory, the index `DAY.index.md` (one line for each kept part:
  ID, time, kind, size, first words; and each line in brackets) and the
  view `DAY.view.md` (the talk of the day with ` [ID]` after each kept
  part's heading and the sections of the draft marked). With no draft and
  a compact file, it first makes the draft from the compact file; a
  section that no longer matches the talk is left out with a line
  `Left out: section K "TOPIC": REASON`, and its parts are in no section.
- `--draft`: reads the whole draft on stdin. When all checks pass, it
  keeps it as `compact/DAY.md` and prints the table; else it refuses with
  `blt-loop: draft refused`, one line for each problem and `Next:`, and
  keeps the old draft.
- A draft that is there but cannot be read: each command but `--drop`
  refuses with its path and the error.
- `--write`: checks the draft again and writes the compact file
  `talks/DAY.compact.md`; a section with no `Choice:` is written `whole`.
  Then it removes the draft and prints the table and the path. When it
  cannot read an old compact file, it refuses before it writes. When it
  cannot remove the draft, it puts the old compact file back (or removes
  the new one), keeps the draft and refuses.
- `--drop`: removes the draft; the compact file stays.

Each kept part of a day file has an ID: 8 hex letters of a 64-bit FNV-1a
hash of the day file name, the part's kind (person, navigator or report)
and its words. The time is not in the hash, so a run in another time zone
gives the same IDs. The second equal part of a file gets `-2`, the third
`-3`. A section is a range of kept parts of
one day file, `FROM-ID TO-ID`, with the lines in brackets between them.
Its form is `whole` (word for word), `short` (some sentences), `pointer`
(one line) or `mixed` (a text with quotes). A quote is `Quote: ID`, with
`From: WORDS` and `To: WORDS` under it for a piece; the tool copies the
words, and refuses a quote that is not in the part. Before a `short`,
`pointer` or `mixed` text, the load file has one line in brackets: that
it is a short form, the topic, the times and the day file with the
original. The table gives, for each section, its number, times, topic,
size before, proposal, choice (`-` when not decided) and size after; then
each run of parts in no section; then `Before: N KB, after: N KB`.

The compact file has no machine path. It names the day, each day file it
covers (agent, session, times) and each section with its text and the
bytes of each quote. A day with a compact file is read by `load` per day
file: each section in place of its range, all else as before. A day file
it does not name (for example a later session) and talk after the compact
are read as before. A section whose IDs are no longer in its day file in
order, or whose quote is no longer the same bytes, is read in the normal
way, with one warning line; so is the whole day when the compact file
cannot be read. The file `loaded/AGENT-SID` keeps `day DAY` or
`day DAY compact`; a load with no `--full` leaves out a day loaded in
either form, and `--full` loads a day loaded `compact` again in full. A
day read now through its compact file is `DAY (N KB, compact)` in
`Loaded now`. In `Loaded before`, the mark `compact` comes only from
`loaded/AGENT-SID`: a day loaded `compact` is `DAY (N KB, compact)`, with
N what this load would read for it (the normal size when the compact file
is not used), and `DAY (compact)` in a `--full` load, which reads no
compact file. `--list` gives
`DAY N KB, compact M KB` for each day with a compact file that can be
read (M is N when no section of it is used). `load` and `load --list` never read a draft;
for each draft they print `Draft of a compact: DAY (blt-loop navigate
compact DAY to go on)`. Drafts, views and compact files hold private
talk, as day files do, and stay in the state directory.

The day files are in `talks/` of the state directory, one for each local
day and session: `DAY-AGENT-SID.md`. Each starts with `# DAY`,
`Agent: AGENT`, `Session: SID` and `Transcript: PATH`. Then come the parts,
oldest first, each with its time: `person`, `navigator`, `navigator, turn:
KIND` (`task`, `channel` or `other`: the person did not start that turn),
`work: ...` (one line for each run of tool calls) and `note` (a short
thinking text of the agent, at most 2,000 characters). The words of the
person and the navigator are as written, byte for byte, one part for each
text block. An image of the person (Claude Code and Codex) is a `person`
part with the text `[image]`, in the place of the image among the text
blocks. When a text has a line in the form of a heading, its heading
ends with `, lines: N`, so the part keeps its borders. Only `load` makes
day files. When a transcript is gone, its day files stay as they are.
When a transcript no longer has a day, that day file stays as it is. When
the new text of a day no longer has a `person` or `navigator` part of the
old day file, that old part stays in the file, in the place of its time.
When a day file cannot be read or written, the old file stays and `load`
goes on with one `Talk may be old` line.

The day files and load files can hold private things. They are not in the
repository or in the notes, and no command removes them. To remove them,
remove the `talks/`, `load/` and `loaded/` directories and the `sessions`,
`started` and `root` files. While a transcript is there, the next `load` writes
its day files again. The agents remove their old transcripts themselves
(Claude Code: the `cleanupPeriodDays` setting, default 30 days); after
that only the day files have the talk.

After a compaction in Claude Code, the `SessionStart` hook
`blt-loop hook compact` (with `"matcher": "compact"`) gives a navigator
session the last exchanges with the person from the transcript and the
instruction to run `navigate load --days N` in the project and
read the file before the next answer. N is 1 when the newest day with a
talk is 60 KB or more (its size in `navigate load --list`), else 2, so
that a compaction after midnight still gives the evening before. To get
that size it reads the transcripts and day files; it writes no file. Its
output stays under 10,000 characters. It finds the project by `CLAUDE_PROJECT_DIR`, the `cwd` of
the hook, or the `cwd` values in the transcript, and the session must be
in that project's `sessions` file. In every other session, roles too, it
prints nothing, and a fault in it never stops a session. Other agents
have no such hook; the navigator role text gives the same rule for a
compaction.

The notes are plain Markdown files in one directory. Notes can stay in one
set (`general` in the root directory) or split into chapters under
`chapters/NAME/`. Each chapter has the same files:

- `about.md`: one line about the chapter (`general` uses `project-wide
  notes` when its `about.md` is not there).
- `index.md`: the topics, with the number of decisions and open threads of
  each. blt-loop makes it again after each change; do not edit it.
- `open.md`: the open threads, `- [ ] T3 2026-12-06 TOPIC: TEXT`.
- `history.md`: the closed threads, `- [x] T3 2026-12-06 TOPIC: TEXT`,
  each with tag lines under it for its close date, an optional result, a
  `moved to CHAPTER.TN` link and an `orphan` mark for a thread whose
  topic is gone.
- `topics/NAME.md`: one file for each topic. Its decisions are lines
  `- N (DATE; closed DATE; replaced by decision M): TEXT` under
  `## Decisions`. A topic may have a `Summary:` line and a
  `Closed DATE: SUMMARY` line. A closed decision or thread stays in
  the notes with its original number, date and text.
- `brainstorm/YYYY-MM-DD-CHAPTER.TOPIC.md`: one file for each brainstorm.
  Its head has the topic, chapter, date and state; the text is below it.
  A closed brainstorm has `State: closed DATE: SUMMARY` in its head.
- `.state.json`: counters and replacement links, one JSON object made by
  blt-loop; do not edit it. A `pause` key from an older version is not
  used and goes away with the next write.

When chapters exist, `current.md` in the notes root keeps the current
chapter. The start uses `general` when `current.md` is not there. It shows
the chapter list (`general` first, then chapters in name order), the
current index and the current open threads. `use CHAPTER` writes the new
name without reading the old one, so `use general` also fixes a bad
`current.md`. Closing or removing the current chapter selects `general`;
renaming it writes the new name. `show chapter CHAPTER` reads a chapter
without switching. When the notes have chapters,
use a chapter prefix for each topic and thread (`CHAPTER.TOPIC` or
`CHAPTER.T3`, even for `general`); `move FROM.TOPIC TO` takes a chapter
name `TO`. The start, `use`, `chapter`, `make` and `place` take no
prefix. In notes with chapters, a thread ID has the form `CHAPTER.TN`.

The navigator makes a topic when none fits. The person can ask for any
topic. It records results without being asked, with tool commands that ask
nothing (`blt-loop navigate` prints them in its rules):

    make
    place DIR
    commit
    chapter NAME TEXT
    use CHAPTER
    topic [CHAPTER.]TOPIC [TEXT]
    decide [CHAPTER.]TOPIC TEXT [--replaces N]
    open [CHAPTER.]TOPIC TEXT
    done [CHAPTER.]THREAD
    show [CHAPTER.]TOPIC [--history]
    show chapter CHAPTER [--history]
    find TEXT [--full]
    brainstorm [--history]
    brainstorm [CHAPTER.]TOPIC [--save]
    show brainstorm [CHAPTER.]TOPIC [DATE]
    close brainstorm [CHAPTER.]TOPIC SUMMARY
    reopen brainstorm [CHAPTER.]TOPIC [DATE]
    remove brainstorm [CHAPTER.]TOPIC [DATE]
    close chapter CHAPTER SUMMARY
    close topic [CHAPTER.]TOPIC SUMMARY
    close decision [CHAPTER.]TOPIC N
    close thread [CHAPTER.]THREAD [RESULT]
    reopen chapter CHAPTER
    reopen topic [CHAPTER.]TOPIC
    reopen decision [CHAPTER.]TOPIC N
    reopen thread [CHAPTER.]THREAD
    remove chapter CHAPTER
    remove topic [CHAPTER.]TOPIC
    remove decision [CHAPTER.]TOPIC N
    remove thread [CHAPTER.]THREAD
    move FROM.TOPIC TO
    move decision [FROM.]TOPIC N [TO.]TOPIC
    move thread [CHAPTER.]THREAD [CHAPTER.]TOPIC
    rename chapter CHAPTER NEW
    rename topic [CHAPTER.]TOPIC NEW
    load [--full] [--today | --days N | --day YYYY-MM-DD | --all]
    load --list
    compact [YYYY-MM-DD] [--draft | --write | --drop]

`find TEXT` prints open notes in full. A closed note is one line: place,
number, state, and about 160 characters around the first match, cut at
character borders. The last line says how to see the full text.
`find TEXT --full` prints closed notes in full.

TOPIC is a topic name, THREAD is `TN` with its number, CHAPTER is a
chapter name. In `decide TOPIC -- TEXT`, text after `--` is literal,
even `--replaces`.

`brainstorm` commands keep a guided talk's result in `brainstorm/` as
`YYYY-MM-DD-CHAPTER.TOPIC.md` (a second file on the same day ends with
`-2`, `-3`, and so on). The file head has the topic, chapter, date and state.
`blt-loop navigate brainstorm TOPIC` prints the open brainstorm in full, the
closed ones as rows, the notes with the same name, and the text of
`loop/roles/brainstorm.md`. `--save` reads the result from standard input and
needs the headings `## Question`, `## Options`, `## Choice`, `## Open points`,
`## Next` in this order. It replaces the open brainstorm, or makes a new file
after a close. `brainstorm` lists the open ones; `--history` adds the closed
ones. `show`, `close`, `reopen` and `remove` take `[CHAPTER.]TOPIC [DATE]`;
a bare topic means the current chapter. Closing, renaming or removing a
chapter leaves these files in place. A bad file in `brainstorm/`, or two
open files of one topic, stops the brainstorm commands and `find` with a
refusal that names the files; `navigate` and `navigate load` count only valid
files. A start with no open brainstorm refuses when its chapter is missing or
closed.

`move FROM.TOPIC TO` moves `topics/TOPIC.md` whole between any two
chapters (`general` included), closes each open thread of `TOPIC` in
`FROM` with a `moved to CHAPTER.TN` link in `history.md` (keeping
already-closed threads unchanged), opens those threads in `TO` with their
original open dates and the next free numbers, and makes both `index.md`
files again. `move decision FROM.TOPIC N TO.TOPIC` moves one decision,
`move thread THREAD TOPIC` gives one thread another topic in the same
chapter, and `rename` changes a chapter or topic name; numbers, dates,
states and text stay. `close KIND TARGET` and `reopen KIND TARGET` mark a
chapter, topic, decision or thread not in force and back; a chapter or
topic close needs a one-line summary, a thread close may take a one-line
result, and `decide TOPIC TEXT --replaces N` closes decision N and adds
its replacement in one step. `remove KIND TARGET` deletes a note, and its
notes for a topic or chapter.

Each edit changes all its files in one step or none. A command that makes
`index.md` again (`topic`, `decide`, `open`, `done`, `close`, `reopen`,
`move`, `rename`) first reads every topic file, `open.md` and
`history.md` of the chapter. If it cannot read one, it refuses and
changes nothing. A write that fails before its commit puts every old
file back and refuses. If it cannot put a file back, it keeps the
backup and names it. A stop after the commit leaves the new files; the
next run clears the old copies and keeps the change.

Where the notes are, in this order:

1. The person's loop file: `"navigator": {"ROOT": {"dir": "PATH"}}`, where
   ROOT is the main checkout root. PATH may be absolute or start with `~`.
2. The project's `.blt/config.json`: `"loop": {"navigator": "PATH"}`, a
   path from the main checkout root, for example `"../Billet-navigator"`.
   It may not be absolute.
3. Else `.navigator` in the main checkout.

The loop file can also name the navigator's model, next to the notes
setting of the project: `"navigator": {"model": "MODEL"}`. When the model
is set, the start prints `Model: MODEL`. The navigator compares the
expected model with its own model. When they differ, it says so in the
first line and does nothing else until the person says yes in words. It
records that yes in the notes. When the model is not set, nothing changes.
`blt-loop config` shows `Navigator model: MODEL` when it is set.

When the directory does not exist, the start says so, and the navigator
asks the person: make it there (`make`), or name another place
(`place DIR`, which writes the loop file). If it exists but is not set
up and is empty, the start offers `make`. The start does not write notes.
Use an empty or new directory, or notes made by blt-loop. blt-loop will
not take over other files. Keep the format mark at the top of each note.

With `Commit notes: off` (the default), blt-loop does not commit the
notes. When the notes directory is in Git, the start and each change
other than `remove` end with a `Not committed:` line that names the notes
files with changes (covering root `about.md`, `current.md`, `index.md`,
`open.md`, `history.md`, `.state.json`, `topics/*.md`, `brainstorm/*.md`,
and chapter files under `chapters/*/`); outside Git, and when Git ignores the notes, there
is no such line. `commit` commits all changed notes files, and only them
(`git commit --only -- PATHS`), in the repository that holds the notes.
It does not touch other staged or changed files. The message names the
edits since the last commit, or gives a short count for many edits; with
no changes it says `No changes to commit` and exits 0. `remove` uses the
same project lookup as other navigator commands. With `Commit notes:
off`, `remove` uses Git only to find the project. It does not check
commits, change the Git index or print a `Not committed:` line. Its last
line on success is:
`If these notes are kept in Git or another tool, older copies may still have this text.`
With `Commit notes: on` in the loop file, each edit, `remove` too, runs
the same commit after it writes its files and prints no `Not committed:`
line when it commits. The start shows the setting. When a merge, rebase or cherry-pick
runs in the repository, the commit is skipped and the tool prints
`Not committed: REASON`; the next edit or `commit` commits the notes.
When the notes are inside the project repository, `blt-loop config` warns
that the commits go on its current branch. The configurator keeps the
`navigator` keys as they are.

## Install

`install.sh` of Billet installs blt-loop with `blt` (add `--no-loop` to skip
it). With Homebrew, run the `Next:` command that `brew` prints, after
`brew install` and after each `brew upgrade blt`. On Windows, `install.ps1`
installs `blt.exe`, `blt-loop.exe`, and the skill for all agents, in the same
places as `loop/install.sh`. Windows needs no Git Bash. `-NoLoop` skips
blt-loop, and `-Alias NAME` installs a short alias skill.

`loop/install.sh` from a clone (or from the copy in
`~/.local/share/blt/loop/`) is one more way. Requirements: `blt`, `git`,
and a POSIX shell. The installer checks them and says how to get a missing one;
it installs nothing else. In a clone it looks for a `blt-loop` built from that
checkout, next to `blt` on `PATH`, with the same version; run
`cargo install --path . --locked` in the checkout first. It ignores a
`blt-loop` that was not built from the checkout, even with the same version.
If it finds none, it refuses, names the `blt-loop` it found, and prints a
`Next:` line. The installer is a POSIX shell script; on Windows it runs from
Git Bash or WSL. If it stops with `refusing to replace …: it is not a
blt-loop link`, remove `~/.local/bin/blt-loop` and run it again.

```sh
loop/install.sh                   # Claude Code, Codex, Devin, Antigravity, OpenCode, and Pi
loop/install.sh --claude          # only Claude Code
loop/install.sh --codex           # only Codex and Devin
loop/install.sh --agy             # only Google Antigravity
loop/install.sh --opencode        # only OpenCode
loop/install.sh --pi              # only Pi
loop/install.sh --alias=NAME      # also install a short alias skill NAME
loop/install.sh --remove-alias    # remove the alias skill, keep blt-loop
loop/install.sh --uninstall       # remove blt-loop and the alias skill
```

`--claude`, `--codex`, `--agy`, `--opencode`, `--pi`, `--remove-alias`,
and `--uninstall` work together. The `loop/install.sh --alias NAME` form
works too. Without `--alias`, no alias skill is installed.

The skill is copied to `${CLAUDE_CONFIG_DIR:-~/.claude}/skills/blt-loop`
and `~/.agents/skills/blt-loop`, and to
`~/.gemini/antigravity-cli/skills/blt-loop` and
`~/.gemini/config/skills/blt-loop` for Google Antigravity. For OpenCode,
the installer puts the skill in
`${XDG_CONFIG_HOME:-~/.config}/opencode/skills/blt-loop` when OpenCode does
not already find it in the Claude Code or `~/.agents` copy. For Pi, the
installer puts the skill in
`${PI_CODING_AGENT_DIR:-~/.pi/agent}/skills/blt-loop` when Pi does not
already find it in the `~/.agents` copy. In `PI_CODING_AGENT_DIR`, a
leading `~/` means `$HOME`. A relative path is relative to the
installer's working directory. A role resolves a relative path from the
issue root. Run the installer in the issue root, or use an absolute
path. The
`blt-loop` command is linked into `~/.local/bin` (`--bin=DIR` picks another
directory on PATH); rerun the installer after updating the checkout. For
Claude Code it adds one `SessionStart` group to
`${CLAUDE_CONFIG_DIR:-~/.claude}/settings.json`:
`{"matcher": "compact", "hooks": [{"type": "command", "command": "blt-loop hook compact", "timeout": 10}]}`.
All other content of the file stays byte for byte, and a second install
adds nothing. A file it cannot read safely (not valid JSON, or `hooks` or
`SessionStart` of the wrong type) stays as it is, with one line, and the
install goes on. `--uninstall` does not change the settings: to remove the
hook, remove that group from the file by hand. It touches no other
settings or hooks. Devin reads the `~/.agents` copy, the same as
Codex, and also lists the Claude Code copy as `/claude:blt-loop`. OpenCode
reads the `~/.claude`, `~/.agents` and `${XDG_CONFIG_HOME:-~/.config}/opencode/skills`
copies. Pi reads the `~/.agents` and
`${PI_CODING_AGENT_DIR:-~/.pi/agent}/skills` copies. Antigravity can also
load a project copy from `.agents/skills/blt-loop`.

With `--alias NAME`, the installer also makes a second small skill
`NAME` next to each installed `blt-loop` skill, for example `bl`:
`~/.claude/skills/bl/SKILL.md` and the same for the other agent skill
directories. Its `SKILL.md` says a call of the alias is a call of
`/blt-loop` with the same arguments and tells the agent to read
`../blt-loop/SKILL.md` and follow it. It has the same `allowed-tools` as
`blt-loop`. A new install or update rewrites the alias skill, keeps only the
chosen alias, and removes an old alias. The installer refuses an alias name
that an agent has as a built-in command (for example `loop` in Claude Code),
the name of another installed skill, a name that is not valid for a skill,
or `blt-loop`. The refusal ends with a `Next:` line and changes no files. The
name check is best effort; the person who picks the alias owns any conflict it
cannot see. `--remove-alias` removes the alias skills; `--uninstall` removes
them with the blt-loop skills.

An agent may pick the skill on its own when the person talks about a
review or the next step of an issue. It then runs `blt-loop invoke` first.
Without `"invoke"` in the loop file it runs only `status` or `flow` and
proposes the command; a role starts only when the person invokes the
skill explicitly, as shown in [The loop](#the-loop). With `"invoke"` set
to `here` or `session`, it starts the role the person asked for in words
(see [Roles from words](#roles-from-words)).

## Layout

An installed skill has `SKILL.md`, `README.md`, `agents/openai.yaml`,
`SOURCE`, `VERSION`, and the `blt-loop` binary as `bin/loop`
(`bin/loop.exe` on Windows). In the source checkout, `roles/` and
`templates/` keep the role and template texts; they are built into the
binary.

- `SKILL.md`: entry point for every client.
- `bin/loop`: asks `blt` for the registry (the one `BLT_DIR` names, or the
  main checkout's in a linked worktree), checks the issue's status, computes the round,
  reads the loop mode and makes the issue's worktree in `worktree` mode,
  creates the round's files from `templates/`, verifies the code
  fingerprint, and prints the instructions of exactly one role, the status
  of the rounds, or the person's part of the loop (`blt-loop flow` prints
  [The loop](#the-loop)).
- `roles/`: `common.md` for every role of an issue, `auditing.md` for
  auditors, the gate and the lead, and one file per role; `close` adds
  `closer-branch.md` or `closer-main.md` to `closer.md`, by where the code
  is. `config.md` is the configurator; it works on the project, not on an
  issue. `supervisor.md` is the supervisor of `work`, and `supervised.md`
  is added to every role session that blt-loop starts (`work` and
  `session one`). `supervised-role.md` is added to the role text that a
  role session gets. `invoke-off.md` and `invoke.md` are the rules that
  `blt-loop invoke` prints for an agent that picked the skill on its own. `archivist.md` is the
  archivist of `archive`, and `archive-audit.md` is the archive auditor of
  `audit` on closed issues. `navigator.md` is the navigator, and
  `brainstorm.md` is the role of a brainstorm talk.
- `templates/`: `design.md`, `architecture.md`, `handoff.md`, `audit.md`,
  `contract-audit.md`, `decision.md`, `summary.md`.

`bin/loop` is what the `blt-loop` command runs, for example
`blt-loop status ID` or `blt-loop fingerprint`. When `blt-loop` on PATH is
not this copy, its messages give the copy's full path instead, so every
printed command runs as shown.

## Role details

Every refusal also ends with a `Next:` line. A report or decision counts as
finished once its `## Verdict` section starts with `changes needed`,
`accepted with notes`, `accepted`, or `no findings` (the gate report
accepts only `changes needed` and `no findings`); until it is filled in
`status` shows it as in progress, any other text shows as an unrecognized
verdict, and a file with no `## Verdict` heading shows
`missing Verdict section` (and `Next:` names the role that must repair it).
Commands that need a verdict refuse such a file and name it and the
missing heading. Running the
lead again reopens its report and decision and prints their verdicts. The
gate prints a `Continue:` line with `--gate`; `blt-loop audit ID --gate`
runs the gate again on its report. An
extra auditor prints a `Continue:` line with its number;
`/blt-loop audit ID --extra N` reopens report N.

The designer, the architect and the contract auditor work on issues that
the person already wants: `open` issues, or issues that another loop role
claimed. On a proposal they refuse and name approval (`blt approve ID`); on
an issue in review or closed they refuse too. On a deferred issue they
refuse and name `blt defer ID --clear`; `Next:` then names only that. Each
runs `blt claim ID --force --by designer`, `--by architect` or
`--by contract-auditor` at its start, so open blockers do not stop it and
the issue is not in `blt ready` while it works. The blockers stay: after
the role, the issue is still blocked. When another loop role (`dev`,
`designer`, `architect`, `contract-auditor`) holds the claim, blt-loop takes it
over with `blt unclaim` and `blt claim --force`: starting the role is the
person's permission. A claim of anyone else is
refused. At its end the role leaves its note and runs `blt unclaim ID`.
All three write no code.

The designer settles what the user sees and writes `.blt/docs/KEY/design.md`.
The architect writes the contract and `.blt/docs/KEY/architecture.md`,
leaving internal code details to the developer (the contract states what
people and other code see: commands, output, files, errors, tests). Both
roles are optional. The contract auditor (`blt-loop audit ID` on an open
issue, or on an issue that the designer, the architect or the contract
auditor claimed) reads the contract, design and architecture documents,
named code, repository guidelines, and touched issues. When `design.md`
exists, it also checks view states, texts, interactions and accessibility.
When `contract-audit.md` already says `changes needed`, running `blt-loop
audit ID` again saves the last report to `contract-audit-prev.md` and
lists it under `Read:`; the next audit checks only that each finding of
the last audit is fixed and the text that changed since the last audit
(a new finding in unchanged text must be P1).
It writes `contract-audit.md` with `changes needed` (at least one P1 or
P2), `accepted with notes` (only P3; work goes on to the developer), or
`no findings`, and
ends with `blt note ID --by contract-auditor "contract audit: <verdict>"`.
Running it again replaces the report. It changes no code, description or
other document. With `no findings` or `accepted with notes` it runs
`blt unclaim ID`. With
`changes needed` it keeps the claim, so the issue stays out of `blt ready`,
also for agents without blt-loop. `Next:` then names only the roles that
wrote the contract (a designer or architect note): the designer, the
architect, or, when both have a note, the owners of the findings, designer
first. Each finding then has a line `- Owner: designer` or
`- Owner: architect`; the contract auditor fills it only when both roles
have a note, and its header says who wrote the contract (`Contract by:`).
With no designer or architect note the person wrote the contract: the way
out is to change the contract by hand and run `blt unclaim ID`. After
`accepted with notes`, or after `changes needed` with a supervisor note
`contract audit: go to dev`, the `dev` and `lead` headers list the open
notes (`Contract notes: CA2, CA4 in PATH`), `dev` writes `done` with
evidence or `not done` with a reason for each under `Contract notes` in the
handoff, and `lead` makes a finding for each one that is missing or
`not done` with no good reason. The
architect and designer answer its findings in their documents and the
description. The developer, auditors and lead see these documents under
`Read:`. The developer also sees whether each role reviewed the issue, and
asks the person whether to hand the work over first when it is large and
unanalysed or changes what the user sees without a design.

For an issue that is open or claimed, `Next:` follows the last role note:

| State | `Next:` |
| --- | --- |
| `proposed` | a person approves it (`blt approve ID`) |
| deferred, `open` or claimed by the designer, the architect or the contract auditor | a person clears the defer (`blt defer ID --clear`) |
| `open`, no role note | `blt-loop dev ID`, optionally after `blt-loop design ID`, `blt-loop arch ID` and `blt-loop audit ID` |
| `open`, last role note by the designer | `blt-loop dev ID`, optionally after `blt-loop arch ID` and `blt-loop audit ID` |
| `open`, last role note by the architect | `blt-loop dev ID`, optionally after `blt-loop audit ID` |
| `open`, last role note by the contract auditor | `blt-loop dev ID` after `no findings`, `blt-loop dev ID` (contract accepted with notes) after `accepted with notes`, `blt-loop dev ID` (open contract findings as notes) after `go to dev`; else `blt-loop dev ID`, optionally after `blt-loop audit ID` |
| claimed by the designer or the architect | `blt-loop design ID` (the designer continues), or the same for the architect |
| claimed by the contract auditor, verdict not set | `blt-loop audit ID` (the contract auditor continues) |
| claimed by the contract auditor, `changes needed`, supervisor note `contract audit: go to dev` | `blt-loop dev ID` (open contract findings as notes) |
| claimed by the contract auditor, `changes needed`, only a designer note | `blt-loop design ID` (the designer wrote the contract) |
| claimed by the contract auditor, `changes needed`, only an architect note | `blt-loop arch ID` (the architect wrote the contract) |
| claimed by the contract auditor, `changes needed`, designer and architect notes | the owners of the findings, designer first: `blt-loop design ID`, `blt-loop arch ID`, or `blt-loop design ID`, then `blt-loop arch ID`; both when no finding names an owner |
| claimed by the contract auditor, `changes needed`, no designer or architect note | change the contract by hand and run `blt unclaim ID` |
| last `designer first:` or `architect first:` note without a later ready note | `blt-loop design ID` (the designer goes first), or the same for the architect |
| claimed by `dev`, or `review` | as before: `blt-loop dev ID`, or the lead and closer steps |

When a person changes the contract during a developer or lead session, the
role shows the exact replacement text for every changed point. The role
runs `blt update ID --body - --if-hash H` only after the person says
yes, changes only those points, and leaves `blt note ID --by ROLE "contract changed with the
person's approval: <one line>"`. Without that yes, the description stays as
it is and the decision goes into the handoff or `decision.md`. A lead's
decision names every changed contract point. The auditors of the next round
audit against the description as it is then.

If the person chooses the architect or designer first during a developer
or lead session, the role leaves
`blt note ID --by ROLE "designer first: <one line>"` or
`"architect first: <one line>"`, and runs `blt-loop status ID`. The lead
still runs `blt rework ID`. The issue keeps its claim, and the named role
takes the claim at its start. `blt-loop dev ID` refuses while a contract
role holds the claim, and while the last `designer first:` or
`architect first:` note has no later `design ready:` note of the designer
or `contract ready:` note of the architect. The order is the order of the
notes, also in the same second.

A round is one `blt review`; its number is the count of review submissions
in the issue's history. Documents live in
`.blt/docs/KEY/review/round-NN/`. While an issue is in `review` its code is
frozen: the developer records a fingerprint of the working tree in the
handoff, and auditors and the lead are warned when the code no longer
matches it.

Every auditor, the lead and the gate included, checks each handoff claim.
The start output of the auditor, the gate and the lead gives one of three
round kinds:

- `Round kind: first round (the first since the issue began or was reopened)`
  is the first review round of the issue and the first one after each
  `blt reopen`.
- `Round kind: full round (the last two decisions both have a P1 or P2 item)`
  comes after two rounds whose decisions both have a P1 or P2 item. This
  is the fuse; blt-loop counts the items in the decision files, and no
  agent counts them.
- `Round kind: later round` is any other round, including a round after
  one such round or after rounds with only P3 items.

In the first and full rounds, the auditor checks the six problem kinds in
`roles/auditing.md` (recording `checked by a probe` or `not used here,
because ...` under "Verified claims") and makes a mutant for every
contract point about behavior (points about text, documents or
configuration need none). In later rounds, for each fix in the previous
decision the auditor finds its cause and checks all cases of the same case
group on that path, also the cases fixed in earlier rounds; the auditor
chooses which contract points get mutants: points whose evidence is a new
or changed test and where a mistake costs much. A mutant runs only the
tests for its point, and the report lists the points with and without
mutants and why. A case group is all cases with the same cause on one
path. Write one finding for one case group: name the group and list its
cases. The lead judges the change as a whole and joins findings of one
case group (same cause, same path) into one decision item. The developer
fixes the cause of a finding and all cases of its case group (same cause,
same path), not only the named case; for each fixed finding, the handoff
names the case group and the tests that cover each case. Roles run tests
and gates with quiet output and read the code from its diff.

`Kind:` has three values: `normal use`, `forced failure`, or
`rare system`. It is information only; the priority rules stay.

`blt-loop close ID` starts the closer. blt-loop refuses it unless the issue
is in review, the last round's decision is accepted, the handoff records
the code's worktree and branch, the code fingerprint is the one in the
last handoff, and the recorded checkout is still on the recorded branch
(in the main checkout, a HEAD that only moved forward also counts when
the diff and untracked fingerprints are the same);
for a linked worktree, the main checkout must be on a branch. blt-loop also
refuses, before any step, when the registry's directory is not in the
main checkout's repository or not in git: the message gives the registry's
path, says whether BLT_DIR names it, and says that the issue must be
closed by hand. A registry in a subdirectory of that repository works,
with BLT_DIR and without it: the registry commit runs in the registry's
directory. Invoking the closer for an issue is the person's permission,
for that issue only, to do these steps without asking, in this order:

- code in a linked worktree (4 steps): commit the code on its branch,
  rebase it on the main checkout's branch, merge it with
  `git merge --ff-only`, and run `blt-loop close ID --finish --summary TEXT`
  (which removes the worktree, deletes the branch, runs `blt close`, and
  commits the issue's `.blt` files on the main checkout's branch, so the
  issue is closed there). Before the merge, the closer runs
  `blt-loop close ID --check-base`: it compares the base on which the
  gates last passed (first the audited base) with the new base and says
  `Gates: run again` when files outside `.blt` changed between them, else
  `Gates: still valid`; when the base moved it lists the new commits of
  the main checkout's branch. A submodule (a gitlink) in any of these
  trees or in the worktree always gives `Gates: run again`. The closer
  goes on only when each gitlink in the merged code is one in the audited
  diff or on main; else it refuses. After the gates pass,
  run the `Save the pass` command from that check. It saves the checked
  base for the next check and refuses if a new check took its place or
  the branch tip changed. When the merge fails because that branch moved
  during the gates, this is not a stop: the closer rebases again, checks the
  base again, and merges again; after 3 failed merges it stops;
- code in the main checkout (2 steps): commit the code on its branch, and
  run `blt-loop close ID --finish --summary TEXT` (which runs `blt close`
  and commits the issue's `.blt` files); there is nothing to rebase, merge,
  or remove. When commits came to the main checkout's branch after the
  handoff but the code itself did not change, the code still counts as
  the handoff code: the header lists the new commits and says
  `Gates: run again` if files outside `.blt` differ between the old and
  new HEADs or in any new commit's diff from its first parent (an empty
  tree for a root commit). Otherwise it says `Gates: still valid`. With a
  submodule (a gitlink) in the old or new HEAD or in the worktree, a moved
  HEAD runs the gates again on the merged code. The closer goes on only
  when each gitlink in the merged code is one in the audited diff or on
  main; else it refuses as before.
  On `run again` the closer runs the repository's gates in the main
  checkout before the steps and stops when one fails. After they pass,
  run the `Save the pass` command from that check.
  It saves the checked files outside `.blt` and refuses if a new check
  took its place. It reads the bytes on disk, even when Git would change
  them when adding a file. Finish stops if those files no longer match or a
  later commit changed code. On a stop it lists any commits since the
  last pass, or since the handoff if there was no new pass. The accepted
  code commit and commits that change only `.blt` do not, by themselves,
  make the gates due. Start `blt-loop close ID` again to run the gates.

In a linked worktree the fingerprint check makes every change outside
`.blt` the accepted work, so the code commit takes all of them. In the
main checkout the code commit takes only the files of the accepted change
(see below). On a conflict, a failed gate,
or any other error (but not the moved branch above) the closer stops,
does nothing more, and tells the person. It never pushes unless the
person says so.

`blt-loop close ID --rebase` runs `git rebase --merge` on the head of
the main checkout's branch. On a conflict in scope it reads the target
commit, the stopped commit and the unmerged index entries before it
aborts.
It prints a `Conflict key:` and stops. The key does not save a yes.
Before the first rebase or retry, if Git could replace an ignored file,
blt-loop names the path and stops. Move the file out of the worktree
before trying again.
Show the person the conflict. Only after their yes in the same session,
run `blt-loop close ID --approve-conflict KEY` with that key. The retry
must stop at the same conflict on the same target. If the target or
conflict changed, stop without saving a yes or fixing the conflict.
Show the new conflict as `Next:` says and wait for a new yes.
The first rebase, the retry and each continue turn off rerere, so Git
cannot apply an old fix. On a match, blt-loop saves the approval and
the accepted change range in `loop-close-conflict-KEY-ROUND` in the
main checkout's git directory and prints `Conflict: approval saved`.
While an
approval is saved and the issue is in review, `blt-loop close ID`
and `--finish` refuse. The closer fixes the files in the worktree and
keeps both sides where it can. If the rebase stops at another conflict,
the closer stops before the fix. It can go on in the same rebase only
with the person's yes for that fix. The approval also names this rebase
in the worktree's HEAD reflog. The gate commands refuse during a rebase
and need the finish of that same rebase in the reflog. An abort ends the
approval, even if no close command sees the restored tip. A new try
needs a new yes. When the rebase is done,
`blt-loop close ID --check-base` asks for the gates again (always
`Gates: run again`) and `--gates-passed CHECK` saves
the pass bound to the resolved branch tip in the same file; a pass for an
older tip does not count. After `git merge --ff-only`,
`blt-loop close ID --finish-conflict [--summary TEXT]` verifies the
approval and the saved pass. The passed tip must be on the first-parent
history of the target branch, not on the side of a merge. It writes
`conflict-fix.diff` next to the round's `handoff.md` — a diff of the
accepted patch and the merged patch as two full patches, so a resolution
that moves the same text to another place is also shown — and then runs
the usual finish: it removes the worktree and
the branch, runs `blt close`, and commits the issue's `.blt` files. If
the main checkout's branch moved after the approval and before the merge,
or the saved lines
do not match, the gate check or the finish refuses and the closer stops.
If a conflict, the accepted change, or the fix touches a gitlink
(submodule), the closer goes on only when each gitlink in the merged code
is one in the audited diff or on main. Else it refuses and gives the case
to the person. The gate commands then refuse, and neither finish form
writes a report, removes the worktree or branch, or closes the issue.

When the closer stopped, `blt-loop close ID` again prints only the steps
from the first one that is not done; it finds them from git and Billet
(uncommitted code, a branch not yet on the main checkout's branch, a
branch not yet merged, a worktree or branch not yet removed, an issue not
yet closed, registry files not yet committed). For an issue that is
already closed, blt-loop first looks for proof that its accepted code is on
the main branch (merged, or committed in the main checkout). With that
proof, blt-loop prints the finish step without `--summary TEXT`, and
`--finish` skips `blt close`. Without it, for example when the worktree
still has code that is not committed or the branch is not merged, blt-loop
refuses before any step: the issue was closed by hand before
integration, and a person reopens it (`blt reopen ID`) or integrates the
code by hand. The closer never integrates the code of a closed issue. On its
first run blt-loop writes a `Change:` line under `Fingerprint:` in the
handoff: a hash of the accepted change relative to the base of the
audited code. blt-loop also writes a `Change tree:` line: the tree of the
accepted code, without `.blt`. blt-loop reads and replaces only the `Change:`,
`Change base:`, `Change tree:` and `File:` lines after the last `Fingerprint:`
line; such lines in the body of the
handoff are the developer's text. After the closer committed, rebased, or merged the code,
blt-loop accepts the branch only if its commits on top of a commit of the
main checkout's branch give this same change, and the worktree has no
other changes; it refuses any other change. The change is the same when its
`Change:` hash is equal, or when the accepted change, merged into that commit
with `git merge-tree` (as `git rebase` does), gives the tree of the branch.
So a clean rebase, where git draws the diff in other hunks, is accepted. This
needs Git 2.40 or newer; with an older Git only the hash counts. A rebase over
a main that already holds a part of the change is refused. After the worktree and the
branch are removed, blt-loop counts the merge as done only when it can prove
that the accepted code is on the main branch. Without that proof it
refuses before any step and says that the accepted code of the round is
not seen on the main branch. For a worktree, `Change base:` keeps the
base of the accepted change, even after main is fast-forwarded to the
audited commit.

For code in the main checkout, the base of the audited code is the HEAD
recorded in the handoff, so the `Change:` line holds only the code that
was not committed at the handoff. Under it, blt-loop writes one `File:` line
for each file of that change. The closer's code commit takes only these
files (`git commit -- FILES`). Changes in other files, committed,
staged, or not, belong to other sessions: they stay out of the commit
and do not stop the closer. blt-loop
counts the code as accepted only when the recorded HEAD is an ancestor of
the main branch; when it is not, the main branch was rewritten, and blt-loop
refuses before any step (for a closed issue, with the refusal above). An
empty change needs no commit: the recorded HEAD on the main branch is the
proof. Otherwise the code commit counts as done when a commit of the main
branch after the recorded HEAD gives the accepted change, also when other
sessions made commits after it; a commit with no code change is never
that proof. Before the code commit, the code counts as accepted when no
commit after the recorded HEAD changed the files of the accepted change,
and their uncommitted changes give the accepted change. When files of
the accepted change were changed after the handoff, committed or not,
blt-loop refuses before any step and names them. It says the code "changed
after the closer committed it" only when the closer's commit is on the
main branch and those files changed after it.

A step counts as done only when blt-loop can prove it: the
worktree counts as removed only when `git worktree list` in the main
checkout no longer lists it, not when only its directory is missing.

`blt-loop close ID --finish [--summary TEXT]` runs the steps after the
merge in code: only the steps not done run, and if a step fails, the steps
done before it stay done. For an issue that is not closed, and for a
closed issue with an accepted decision and `Worktree:` and `Branch:` lines
in its handoff, all code checks of `close ID` run first, and `--finish`
refuses while the code is not merged. On a closed issue (including one
closed by hand) `--summary` is not needed; `--finish` commits only the
files of the issue (subject `Close TITLE`, or `Record the sessions of
TITLE` when only documents changed) and never archives. It refuses
archived issues and archives in progress. While a closer session of the
issue runs, `--finish` does not commit; when that session ends without a
pending question, blt-loop makes the one registry commit (if only the
commit is left) and `session wait` prints `Commit:` or `Not committed:`.

Archive is its own optional local step after close; it never reads
`origin` or any other remote, and `blt-loop close ID...` is the only loop
role that makes commits. Flow: `blt-loop archive ID...` -> optional
`blt-loop audit ID...` -> `blt-loop close ID...` (or a manual git commit).

`blt-loop archive ID...` starts the archivist for the named closed issues.
`archive` with no ID is refused with its usage: to archive many issues,
the person names them. Before printing the role, blt-loop refuses issues that
are not closed, skips issues with a committed `summary.md`, and checks that the
full documents of each issue are in `HEAD` so the `git show` lines in
`summary.md` work. When `.blt/docs/KEY/` already holds an uncommitted
`summary.md` and `HEAD` holds the full documents, `blt-loop archive ID...`
runs again: the archivist reads the full documents from `HEAD`, rewrites
`summary.md`, and runs `blt-loop archive --finish ID...` again.
`blt-loop archive --finish ID...` checks each `summary.md` (a regular file
starting with `# Archive: ID`, exact template headings in order, and a
working `git show` line for every old document in `HEAD`; warns above 3072
bytes), removes the other files of `.blt/docs/KEY/` from the working tree,
adds `blt note ID --by archivist "archive: summary written"`, and makes no
commit. On a refusal nothing changes, and blt-loop names the issues left, the
issues already archived, and the retry command.
When the only cause is issues that are not closed (for `archive` and
`archive --finish`), `Next:` gives the command without them and names
them with their status, for example
`Next: blt-loop archive B85 (B90 is open; archive it after it is closed)`.
When no ID is left, `Next:` names only the issues and their status, for
example `Next: B90 is open`.

`blt-loop audit ID...` starts the archive auditor when every named issue
is closed and has an uncommitted `summary.md`. `audit` with no ID is
refused with its usage. Mixed states are refused; proposals and reviews
still take one ID. The archive auditor checks each summary against
`blt show ID`, the full documents in `HEAD`, `AGENTS.md`, and `git log`,
writes no file, adds `blt note ID --by archive-auditor "archive audit: <verdict>"`
(`no findings` or `changes needed`), and prints findings (`AA1`, ...) in
the reply. The last note counts. The audit is advice only and changes no
status.

`blt-loop close ID...` on closed issues with an uncommitted `summary.md`
checks each `summary.md` again and makes one `Archive issue documents`
commit with only the documents directories and issue files of those
issues. When the last archive audit note says `changes needed`, `close`
prints a warning and still commits. A person can also commit the archive
by hand; blt-loop reads the state from Git. When `BLT_DIR` names the registry,
`Finish:` and `Next:` commands carry it. `blt-loop status ID` shows
`Archived: summary written, not committed` before the commit and
`Archived: yes` with `Next: none` after it; roles on a reopened issue list
`summary.md` under `Read:`.

Roles carry no names. The developer claims with `--by dev`, and any
session continues a claimed issue, so work resumes after rework wherever
the person starts it. A round has one lead, `audit ID` without a flag;
extra auditors are numbered from 2 in the order they start. blt-loop sees an
auditor only after it starts, so `status` and the lead cannot show auditors
that have not started. Invoking the lead for an issue is the person's
permission for that one `blt rework`.

The history lives in the contract, the decision, and the handoff; when a
fresh session lacks something, complete the document. A developer may
continue a small session whose context is still current; an auditor or the
lead never carries a session into the next round.

Instructions are in English. Agents write their documents in the language
of the issue description, and talk to the person in the person's language.
The English instructions do not change that.
