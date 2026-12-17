# Design: B190

## Goal

One loop engine runs an issue from `blt-loop status ID` in `work` and in
cruise. The person (in `work`) and the navigator (in cruise) see the same
step lines, the same stop blocks and answer with the same command. Cruise
runs N issues at the same time, goes on while one issue waits for an
answer, and closes one issue at a time. A night run needs no script
outside blt-loop.

Users: the supervisor agent and the person in `work`; the navigator agent
(and the person reading its log) in cruise. All views are plain text
output of commands.

Read for this design: `src/loop/work.rs`, `src/loop/cruise.rs`,
`src/loop/session.rs` (wait texts), `loop/roles/supervisor.md`,
`loop/roles/navigator.md`, `loop/README.md` (Supervisor, Navigator),
`tmp/night/drive.sh`, `queue.sh`, `closeds.sh`.

## Decisions

1. The engine runs in the background, as role sessions do; `work` and
   `navigate cruise` start it and return. Reason: an agent tool call ends
   after about 10 minutes; a night run takes hours, and issues must go on
   when no agent waits.
2. `blt-loop navigate cruise [ID...]` is the one cruise command: it starts
   the run or adds IDs to the running run, then waits up to about 9
   minutes and prints what happened. Run it again to wait again. Reason:
   today's rule "run the same command again" stays true; no new wait
   command to learn.
3. `work` keeps `blt-loop session wait ID` as its wait. It prints the same
   `Step:` lines and `Stop:` blocks as cruise. Reason: the supervisor text
   already uses it.
4. Every stop that is not a role question is answered with one new
   command: `blt-loop answer ID ANSWER --reason TEXT`. Role questions keep
   `blt-loop session answer ID FILE`. Reason: a fixed list of answers can
   be checked; free text is for questions only.
5. Every stop block prints the exact answer commands it takes. Reason: the
   answerer (an agent) does not need rules from memory.
6. `answer` writes a note on the issue, `--by supervisor` in `work` and
   `--by navigator` in cruise. The engine reads preparation and contract
   audit notes by `supervisor` and by `navigator`; the last one counts.
   Reason: the history shows who decided and why; B189's work contract
   can be checked against these notes; a cruise answer must take effect
   (CA1).
7. `--reason` is required for every answer. Reason: same as 6.
8. In `work`, `changes needed` is not a stop: the engine starts the
   rework at once, as today. Only the round limit stops a long loop and
   asks the person. Only cruise stops at `changes needed`. Reason: the
   person's decision (2026-12-17); today `work` does not ask here.
9. The preparation stop also asks for the auditors (`lead` or `extra`),
   and the preparation note keeps that choice. Reason: the engine must run
   the same auditors in every round; today only the supervisor's memory
   keeps it.
10. A preparation note counts only when it names all three choices
    (designer, architect, contract audit, each `needed`, `not needed`,
    `done by hand` or `not asked`), read only from the text between
    `preparation: ` and the first `: `. The stop for a missing choice
    depends on the step:
    - Preparation step (the issue is open, or claimed by the designer,
      architect or contract auditor): no full note gives the stop
      `preparation`; the block shows the old note when one exists.
    - After preparation (status `review`, or claimed by the developer;
      the next step is the developer or the lead): no full note gives the
      stop `auditors`. Its answer writes a full note with `not asked` for
      the three choices. The issue is past them; `not asked` keeps what
      auditors are told today (`not reviewed, not asked`).
    - Any step except the close step, also the preparation step: a full
      note with no auditors part gives the stop `auditors`; its answer copies the three choices.
    - The close step needs no auditors and gives neither stop.
    Reason: the engine needs the auditors in every review round; the last
    preparation note must hold every choice; nothing is guessed from free
    text, and no choice is written as done when it was not (CA1).
19. States the loop cannot go on from (proposed, deferred, claimed by a
    name that is not a loop role, open with an open blocker, other
    `Next:` of `status ID` that names no loop role) stop with kind
    `not ready`. The answer `again` checks the state again after a person
    fixed it. The engine writes no `preparation: the issue was already
    claimed` note. Reason: one rule for both modes; the person sees why
    (CA2).
20. A run that ended with events not yet read still counts as a run for
    one more wait call (`navigate cruise` or `session wait ID`): that call
    prints the events and the end lines; then the run is gone. Reason: an
    answer `stop` on the last issue, or a close while the navigator
    answers, must not lose the report (CA4).
21. Until the navigator has a work contract (B189), it asks the person at
    every stop. After `changes needed` it keeps today's rule: read the
    decision and put findings outside the contract into other issues
    before it answers. Reason: B189 comes after B190 (CA6).
11. A conflict at close is a question of the closer session (as today);
    the stop line names the closer. Reason: the closer already asks with a
    `Conflict key:` and resumes after the answer; no second path.
12. On a non-zero exit that is not a usage limit, the engine starts the
    same role again once in that round; after a second failure it stops
    with `failed`. On a usage limit it takes the next agent of the
    profile entry list, in both modes. Reason: the supervisor does one
    retry today; cruise does the agent list today. One rule for both.
13. Parallel issues: option `--parallel N` and profile key `"parallel"`
    (whole number 1 to 99); without both, 1. Only cruise reads it.
    Reason: the issue asks for an option and a profile key; 1 keeps
    today's order.
14. An issue at a stop, or waiting for the close lock, does not take one
    of the N places. An issue with an answer goes before issues that did
    not start. Reason: one stop must not slow the others; started work
    ends first.
15. One close at a time in the project, also between a `work` run and a
    cruise run. Reason: two closers rebase on the same `main`.
16. `blt-loop status ID` of an issue at a stop shows the stop block, and
    `Next:` names its answer. Reason: without it `Next:` says
    `blt-loop dev ID`, and a role started by hand runs against the
    engine.
17. `blt-loop navigate cruise stop [ID...]` stops the running sessions of
    those issues (all issues without IDs) and takes them out of the run.
    Reason: the run is in the background; Ctrl-C does not reach it.
18. Advice to the navigator: the architect is needed. Reason: a
    background engine, a project-wide close lock, shared state for two
    modes and the change of the preparation note format are large and
    risky design work.

## Views and states

### V1. `blt-loop navigate cruise ID... [--profile NAME] [--parallel N] [--rounds N]`

States:

- **New run.** No cruise run in the project. Checks as today (project
  section, loop file, agents), then starts the run and waits.
- **Add.** A cruise run is running. New IDs go to its queue; IDs already
  in it are named once. `--profile`, `--parallel`, `--rounds` with a
  running run: refused (see Texts T9).
- **Wait only.** No IDs and a run is running: wait and print.
- **Ended, not read.** The run ended and has events not yet read: print
  them, then the end lines (V1 last mock-up) and `Next: none`; the run is
  then gone (decision 20). With IDs, this comes first, then a new run
  starts.
- **No run, no IDs:** usage.
- **Return.** The command returns at the first new stop, close, or end of
  the run, or after about 9 minutes. It prints every event since the last
  call, in time order, then the issue table, then `Next:`.

Mock-up, new run that returns after 9 minutes:

```
Run:     cruise started 2026-12-17 22:10 UTC; at the same time: 2 (--parallel); review rounds: 3 (profile night)
Profile: night (--profile)
Stops:   the navigator answers within its work contract; else it asks the person
Added:   B12, B14, B15
Step: dev B12, agent opencode, round 01, started
Step: dev B14, agent opencode, round 01, started
Step: dev B12, agent opencode, round 01, handoff
Step: lead B12, agent claude, round 01, started
Issues:
  B12  lead, round 01, running (claude)
  B14  dev, round 01, running (opencode)
  B15  waits for a free place
Next: run blt-loop navigate cruise again
```

Mock-up, return at stops:

```
Step: lead B14, agent claude, round 01, changes needed
Stop: B14 round 01: changes needed: P1 1, P2 2
  Decision: .blt/docs/a1b2c3d4e5/review/round-01/decision.md
  Answer:   blt-loop answer B14 rework --reason TEXT
            blt-loop answer B14 stop --reason TEXT
Step: closer B12, agent opencode, round 01, question
Stop: B12 round 01: question of the closer
  Question: .blt/docs/f6e5d4c3b2/questions/03-close.md
  Answer:   blt-loop session answer B12 .blt/docs/f6e5d4c3b2/questions/03-close.md (answer text on standard input)
Issues:
  B12  closer, round 01, stop: question
  B14  stop: changes needed
  B15  dev, round 01, running (opencode)
Next: answer each stop above, then run blt-loop navigate cruise again
```

Mock-up, close and end of the run:

```
Step: closer B15, agent opencode, round 01, waits for the close of B12
Step: closer B15, agent opencode, round 01, closed
<output of blt-loop report B15, as it is>
Run ended: 3 issues: 2 closed, 1 stopped
<one stats line for each closed issue, as today>
B14  stopped: changes needed, round 02 (navigator: stop: the lead wants a contract change)
Next: none
```

`Step:` keeps today's form
`Step: ROLE ID, agent AGENT, round NN, RESULT`. New results: `started`,
`waits for the close of ID`, `retry after exit code N`. Old results
(`question`, `usage limit`, `not done`, a verdict) stay.

### V2. Stop block (cruise output, `session wait ID` in `work`, `status ID`)

Form:

```
Stop: ID round NN: KIND[: DETAIL]
  LABEL: PATH or VALUE          (zero or more lines)
  Answer:   COMMAND             (one line for each allowed answer)
            COMMAND
```

Stop kinds, when they happen, their lines and answers:

| Kind | When | Lines | Answers |
| --- | --- | --- | --- |
| `not ready` | the loop cannot go on (decision 19); DETAIL: `proposed`, `deferred`, `claimed by NAME`, `blocked by ID[, ID]` or `other` | `Issue:` (first line of `status ID`), `By hand:` (its `Next:` without the run) | `again`, `stop` |
| `preparation` | preparation step (open issue, or claimed by the designer, architect or contract auditor) and no preparation note that names all three choices (decision 10) | `Designer:`, `Architect:`, `Contract audit:` as in the `work` header; `Preparation:` (the old note) when one exists | `prepare` |
| `auditors` | any step except the close step, and no full note gives the auditors: the full note has no auditors part (also at the preparation step), or, after preparation (next step the developer or the lead), there is no full note (decision 10) | `Preparation:` (the last note, or `none`) | `prepare` with `auditors=` only |
| `question of the ROLE` | a role session wrote a question (also a closer conflict) | `Question:` | `session answer` |
| `contract by hand` | contract audit says `changes needed` and `Next:` says to change the contract by hand | `Contract audit:` (path), findings by priority | `again`, `stop` |
| `contract audit limit` | `changes needed` at contract audit N | `Contract audit:` (path), `Count: N of N` | `one-more-audit`, `go-to-dev`, `stop` |
| `changes needed` | lead verdict `changes needed`; cruise only | `Decision:` (path), changes by priority | `rework`, `stop` |
| `round limit` | N review rounds in this run and the next step is the developer | `Count: N of N` | `one-more-round`, `stop` |
| `fingerprint` | the worktree does not match the handoff | `Handoff:`, `Worktree:` as today | `again`, `stop` |
| `failed` | the role failed twice, or ended with exit 0 and no work done | `Log:` (each log) | `again`, `stop` |
| `no agent left` | every agent of the entry list hit a usage limit | `Agents tried:`, `Log:` | `again`, `stop` |

Rounds in the header are `round NN`; before the first review round,
`round 00`.

### V3. `blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT`

Answers:

- `prepare designer=V architect=V contract-audit=V auditors=A`: V is
  `needed`, `no` or `done` (done by hand); A is `lead` or `extra`. Writes
  `preparation: designer needed, architect not needed, contract audit needed, auditors extra: REASON`
  (`no` gives `not needed`, `done` gives `done by hand`;
  `auditors lead` or `auditors extra`). At an `auditors` stop only
  `auditors=A` is allowed. When a full note exists, the new note copies
  its three choices, for example
  `preparation: designer done by hand, architect not needed, contract audit needed, auditors lead: REASON`.
  When none exists (after preparation), it writes
  `preparation: designer not asked, architect not asked, contract audit not asked, auditors lead: REASON`.
  `not asked` is not a value of `designer=` and the other keys; only the
  engine writes it.
- `rework`: the developer starts the next round.
- `one-more-round`: the round limit of this run goes up by one.
- `one-more-audit`, `go-to-dev`: as the notes `contract audit: one more
  audit` and `contract audit: go to dev` of today.
- `again`: the stopped step runs again (role, contract audit, or
  fingerprint check).
- `stop`: the issue leaves the run. Its state stays; `status ID` gives
  `Next:` as by hand.

Note written for each answer, by `supervisor` (work run) or `navigator`
(cruise run): `KIND round NN: ANSWER: REASON`, for example
`changes needed round 01: rework: only P2 changes; the contract stays`.
The preparation and contract audit answers use the forms above.

States: success, wrong answer for the stop, no stop, missing reason, bad
key or value, the run is gone.

### V4. `blt-loop work ID [--profile NAME] [--rounds N]`

The header stays as today, with one new line after `Profile:`/the role
rows:

```
Stops:   the supervisor asks the person; it answers only the preparation and the auditors
```

The supervisor no longer runs `session start`. After `work`, it runs
`blt-loop session wait ID`. Wait prints `Step:` lines, `Stop:` blocks,
and the closer `Commit:`/`Not committed:` line; it ends with `running`
(wait again), a stop (answer it), or the end of the run.

The end of a `work` run uses the end lines of cruise (T8) for one issue,
so both modes share them. After a close:

```
Step: closer B14, agent claude, round 02, closed
<output of blt-loop report B14, as it is>
Run ended: 1 issue: 1 closed, 0 stopped
<the stats line of B14, as today>
Next: none
```

After `answer B14 stop`, the next `session wait B14` prints the events not
yet read, then:

```
Run ended: 1 issue: 0 closed, 1 stopped
B14  stopped: round limit, round 03 (supervisor: stop: the person ends the loop here)
Next: none
```

The run is then gone (decision 20).

### V5. `blt-loop status ID` at a stop

Before `Next:` it prints the stop block (V2). `Next:` is the first answer
line, for example
`Next: blt-loop answer B14 rework --reason TEXT, or blt-loop answer B14 stop --reason TEXT`.
For a question stop, `Next:` is the `session answer` command.

### V6. `blt-loop navigate cruise stop [ID...]`

Stops running sessions of the named issues (all without IDs), takes them
out of the run, prints one line for each:
`Stopped: B12 (dev, round 02, session ended)`. When no issue is left, the
run ends. `Next: none`, or `Next: run blt-loop navigate cruise again` when
issues are left.

### V7. `blt-loop config [--show]`

The profile line shows the new key when set:
`Profile night (default), rounds: 3, parallel: 4`.

## Texts

T1. Cruise header: see V1. Lines `Run:`, `Profile:`, `Stops:`, `Added:`.
For an added ID already in the run: `Already in the run: B12`.
For a closed ID: `Closed, not added: B9`.

T2. `Issues:` rows: `ID  ROLE, round NN, running (AGENT)`,
`ID  waits for a free place`, `ID  waits for the close of ID`,
`ID  stop: KIND`, `ID  closed`, `ID  stopped`.

T3. `Next:` lines of cruise:
- events but no open stop: `Next: run blt-loop navigate cruise again`
- open stops: `Next: answer each stop above, then run blt-loop navigate cruise again`
- run ended: `Next: none`

T4. `answer` success:
```
Answer: B14 changes needed round 01: rework (note by navigator)
Next: run blt-loop navigate cruise again
```
In a `work` run: `Next: blt-loop session wait B14`.

T5. `answer` refusals (each with a `Next:`):
- `blt-loop: B14 has no stop to answer.` / `Next: blt-loop status B14`
- `blt-loop: the stop of B14 (changes needed) takes rework or stop, not again.` / `Next:` the answer lines of the stop
- `blt-loop: the stop of B14 (question of the closer) is a question of a role; use session answer.` / `Next:` the `session answer` command of the stop
- `blt-loop: --reason TEXT is needed.` / `Next:` the same command with `--reason TEXT`
- `blt-loop: changes needed takes no keys.` / `Next:` the answer lines of the stop
- `blt-loop: foo is not a prepare key; use designer=, architect=, contract-audit= and auditors=.` / `Next:` the full form
- `blt-loop: prepare needs designer=, architect=, contract-audit= and auditors=.` / `Next:` the full form
- `blt-loop: designer=maybe is not valid; use needed, no or done.` / `Next: blt-loop answer B14 prepare designer=needed|no|done architect=needed|no|done contract-audit=needed|no|done auditors=lead|extra --reason TEXT`
- `blt-loop: auditors=maybe is not valid; use lead or extra.` / `Next:` the full form (`preparation`), or `blt-loop answer B14 prepare auditors=lead|extra --reason TEXT` (`auditors`)
- `blt-loop: the auditors stop of B14 takes only auditors=.` / `Next: blt-loop answer B14 prepare auditors=lead|extra --reason TEXT`
- `blt-loop: prepare needs auditors=lead or extra.` / `Next: blt-loop answer B14 prepare auditors=lead|extra --reason TEXT`
- `blt-loop: B14 is not in a running run.` / `Next: blt-loop status B14`
- `blt-loop: could not write the note for B14.` / `Next: blt-loop status B14`

T6. Retry step: `Step: dev B12, agent opencode, round 02, retry after exit code 1`.

T7. `work` `Stops:` line: see V4. Cruise `Stops:` line: see V1.

T8. Run end line, cruise and `work`: `Run ended: N issues: C closed, S stopped`
(`1 issue` for one). After it: one stats line for each closed issue (as
today), then one row for each stopped issue:
`ID  stopped: KIND, round NN (SIGNER: ANSWER: REASON)`, then `Next: none`.

T9. Options on a running run:
`blt-loop: a cruise run is running; --parallel, --profile and --rounds apply to a new run.`
`Next: run blt-loop navigate cruise again with no options, or blt-loop navigate cruise stop`.

T10. No run and no IDs: the usage line
`usage: blt-loop navigate cruise [ID...] [--profile NAME] [--parallel N] [--rounds N] | blt-loop navigate cruise stop [ID...]`.

All texts in Basic English, as the rest of blt-loop.

## Interactions

Cruise (the navigator):

1. `navigate cruise B12 B14 B15 --parallel 2` starts the run.
2. It runs it again each time it returns.
3. At a stop it reads the paths of the block. If the work contract (B189)
   covers the answer, it runs the answer command with a reason; else it
   asks the person and passes the person's answer. Until B189, it has no
   work contract and asks the person at every stop. At `changes needed`
   it first puts findings outside the contract into other issues
   (decision 21).
4. After the answers it runs `navigate cruise` again. Other issues go on
   all the time.
5. The run ends when every issue is closed or stopped.

`work` (the supervisor):

1. `work ID` starts the run and prints the header.
2. At the `preparation` stop it decides and answers (`prepare ...`), and
   tells the person why.
3. It runs `session wait ID`. At every other stop it shows the block to
   the person and passes their answer with the command of the block.
4. After the close it shows the report, as today.

The loop by hand (`/blt-loop dev ID` and so on) does not change. A role
started by hand while a run holds the issue is refused as today.

## Accessibility

- Plain text; no color, no cursor moves, no progress bars; works in a
  log file and on a small screen.
- Every line starts with a fixed label (`Step:`, `Stop:`, `Answer:`,
  `Next:`), so an agent and `grep` find it.
- Each stop block holds all it needs: paths and full commands; no answer
  depends on an earlier block.
- Paths are relative to Root, as in other blt-loop output.
- The issue table is one line for each issue, ID first.

## Open questions

None.
