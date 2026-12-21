---
id: "91cdd4dcd2"
number: 226
title: "Choose agents for each issue in cruise: named agents and --role"
status: closed
priority: 1
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-20T05:56:21Z"
updated_at: "2026-12-21T14:59:45Z"
closed_at: "2026-12-20T14:49:29Z"
release: "1.5.5"
claim_id: null
---

## Closing Summary

> Add named agents and --role for per-issue agent choice in work and cruise

One cruise run has one profile for all its issues, and a running run refuses `--profile`. The night scripts that cruise replaced (B190) could choose the developer and the lead for each issue (`issue.sh B198 codex agy`). This was lost: the B190 contract did not name it. Today an issue that needs another agent must run by hand.

Decisions (D1 to D15), parts of the code, steps and risks: `.blt/docs/91cdd4dcd2/architecture.md`. In the outputs below, `blt-loop` in a `Next:` line is the loop command, as today.

## What must change

### Loop file

1. `supervisor` takes an optional key `"agents"` next to `"profiles"`: an object of names and entries, for example `{"agy": {"agent": "agy", "model": "gemini-helium-high", "effort": ""}, "sonnet": {"agent": "claude", "model": "claude-sonnet-5-5", "effort": "medium"}}`. An entry has the same fields and checks as a profile entry, `peak_hours` too.
2. An agent name is not empty, is not `none`, and has no comma, `=`, white space or control character. Profile names stay without a rule.
3. Everywhere a profile takes a role entry (`designer`, `architect`, `dev`, `gate`, `closer`, `audit.lead`, each item of `audit.extra`), it takes a name, or a list of names and full entries. A name gives the same result as its entry written there, in each command that reads a profile: `work`, cruise, `session one`, `receive` (a name with one agent; lists in `receive` are B227). A name cannot point to another name.
4. A name that does not exist is a problem of the file: `supervisor.profiles.P.dev: no agent named "x"; names: agy, sonnet`. In a list the path has the index, as `agent[0]` has today: `supervisor.profiles.P.dev[1]`, `supervisor.profiles.P.audit.lead[0]`, `supervisor.profiles.P.audit.extra[0]`, `supervisor.profiles.P.audit.extra[0][1]`. A problem in a named entry has the path `supervisor.agents.NAME`. With no named agents in the file, a name gives `supervisor.profiles.P.dev: no agent named "x"; the file has no named agents`. Files without `"agents"` work as before.
5. `blt-loop config --show` has one part `Agents:` with one line for each name (agent, model, effort, peak hours), and lists problems of these entries with the others, also an agent that is not installed. With no `"agents"`, the output is as before. An agent that is not installed and that a command does not use does not stop this command.

### Options

6. `--role ROLE=NAME[,NAME...]` in `blt-loop navigate cruise ID...` and `blt-loop work ID`, one option for each role. Roles: `designer`, `architect`, `dev`, `gate`, `audit`, `lead`, `closer`. It replaces the entries of that role; other roles come from the profile. A list is the order on a usage limit.
   - `lead` also sets the contract auditor, as in a profile.
   - `audit=A,B` is one extra auditor (number 2): A, then B on a usage limit. It replaces all extra auditors of the profile. The preparation note still says if extra auditors run.
   - `gate=NAME` also works when the profile has no gate. `gate=none` turns the gate off.
7. In cruise, `--role` and `--profile` apply only to the IDs of the same command, when a run starts and when IDs are added to a running run.
   - The default profile of the run is the default profile of the loop file for the agent that starts the run, also when the first command has `--profile`. An ID with no `--profile` takes it as it was when the run started.
   - When the loop file has no default for that agent, a start with `--profile` works; a later added ID without `--profile` is refused, and the message lists the profiles.
8. An issue takes `rounds` and `sessions` from its own profile; with no such key, the defaults apply (3; no limit). `--rounds N` of the run comes first. `rounds` limits the review rounds and contract audits of this issue. `sessions` means what it means today: the most sessions of an agent at the same time in the project; the engine checks the issue's own value when it starts a role of this issue. Both stay after a restart of the engine. `parallel` is for the whole run: `--parallel N`, else the profile of the command that starts the run, else 1.
9. In `work`, `--role` applies to a new run. On a run that exists, `work` keeps the choice and says so in the line it prints today for `--profile` and `--rounds`.

### Change of an issue in the run

10. A cruise command with `--role` or `--profile` and an ID that is in the run changes the choice of this issue:
    - `--role` changes only the roles it names; earlier choices for other roles stay.
    - `--profile NAME` starts again: that profile and only the `--role` options of the same command. With the name of the default profile and no `--role`, the issue has no own choice.
    - The round limit of the issue does not change, also when the new profile has other `rounds`, or after the answer `one-more-round`. `sessions` comes from the new profile.
    - The command reads the loop file as it is now, also for the name of the default profile.
11. A running session, and a session that waits for the answer to its question, goes on with its agent. Every role start after the command uses the new choice, also a second start of the same role after a failure or a usage limit, and also when the command comes while the engine prepares a start: then the engine does not start the old agent.
    - An agent entry that hit a usage limit in this round is skipped also after the change, until the answer `again`. An entry is its agent, model and effort together; its name and `peak_hours` do not count. So two names with the same three values are one entry, and the same agent and model with another effort is another entry. A limit of the old session never marks another entry of the new list.
    - A stop stays a stop until its answer.
    - A role that is no longer in the choice (gate off, fewer extra auditors) does not start and gives no `failed` or `no agent left` stop. Its running session goes on.
12. The command prints one line for each changed ID: `Changed: B1: ` and these parts, in this order, with `; ` between them:
    - always: `applies after the answer to the stop` when the issue is at a stop that has no answer yet and is not a question; else `applies from the next role`;
    - if sessions run: `running: dev (pi)`;
    - if sessions wait for the answer to their question: `waits for an answer: dev (pi)`.

    More sessions in one part: with commas. Examples: `Changed: B1: applies from the next role; running: audit-2 (agy), audit-3 (pi)`; at a question stop: `Changed: B1: applies from the next role; waits for an answer: dev (pi)`. While the engine prepares a start, no session runs yet: `Changed: B1: applies from the next role`. The rule is the same when the command removes the choice or gives the same choice again.

    An ID in the run that is closed prints `Closed, not changed: B1`. With no option, `Already in the run: B1` as before.
13. A choice stays after a restart of the engine. It ends when the issue leaves the run: added again with no option, the issue has the default profile.

### Output

14. The run header names the default profile as today, also when the first command has `--profile`. With no default for the agent: `Profile: no default; an added issue needs --profile`.
15. A row of the `Issues:` table ends with the choice of the issue, if it has one: `; profile NAME` when it is not the default, then `; ROLE=NAME[,NAME...]` for each role, in the order of point 6. Example: `  B1  dev, round 01, running (agy); profile night; dev=agy,sonnet; gate=none`. With the default profile and `--role dev=agy` the row ends with `; dev=agy`. Rows `closed` and `stopped` do not change.
16. The `work` header shows the entries in use, as today, and one line `Roles:   dev=agy,sonnet; gate=none` when `--role` was given.

### Refusals

17. All checks come before any write, for all IDs of the command: no run starts, no issue is added or changed, and events of an ended run stay unread. Refused, with the valid names in the message:
    - `--role: unknown role "x"; use designer, architect, dev, gate, audit, lead or closer`;
    - `--role: no agent named "x"; names: agy, sonnet`, or with no named agents: `--role: the loop file PATH has no named agents` and `Next: the person runs blt-loop config`;
    - `--profile: no profile named "x"; profiles: cruise, night`;
    - `--role: none works only as gate=none`, for another role or in a list;
    - the same role two times, the same name two times in one list, an empty name, no `=`;
    - `--profile` or `--role` with no ID in cruise, with or without a run: `--profile and --role need an ID.`;
    - an agent in use that is not installed, as today.

    The usage lines are:
    - `usage: blt-loop navigate cruise [ID...] [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--parallel N] [--rounds N] [--allow-peak] | blt-loop navigate cruise stop [ID...]`
    - `usage: blt-loop work ID [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--rounds N]`

    `navigate cruise stop` refuses every option with the usage line, as today, also `--role` and `--profile`.
18. `--parallel`, `--rounds` and `--allow-peak` on a running run are refused as before; the message no longer names `--profile`.

### As before, and texts

19. Session limits, peak hours, `--parallel`, `--rounds` and `--allow-peak` work as before. A run that an older version started goes on.
20. Usage, loop/README.md, loop/SKILL.md, loop/roles/navigator.md and loop/roles/config.md describe the names and the options, in Basic English. They also say that `--profile` is for the IDs of its command (before: for the run).

Out of scope: changing `--parallel`, `--rounds` or `--allow-peak` of a running run; changing the choice of a `work` run that exists; a free `agent:model` text in `--role`; choosing agents by rules; entry lists in `receive` (B227).

## Done when

- Tests with stub agents show:
  - two issues in one run with different developers;
  - an issue added to a running run with its own role, and one with its own profile; an issue added after a start with `--profile` gets the default profile;
  - `rounds` and `sessions` from the issue's own profile, also after a kill and restart of the engine; after `--profile` with other values, the old round limit and the new `sessions`;
  - a change during a running role, a change at a stop, and a change while the engine prepares a start: the next start uses the new agent;
  - `--role` after `--role` keeps the other role; `--profile` removes earlier roles;
  - a list that goes to the next name on a usage limit; a usage limit of the old session after a change marks only its own entry: a name with the same agent and model but another effort still starts, and a name with the same agent, model and effort is skipped;
  - `audit=A,B` with a profile that has two extra auditors, also as a change while both run;
  - `gate=none`, also as a change while the gate runs; `gate=NAME` with a profile that has no gate;
  - the choice after a kill and restart of the engine, and no choice after the issue left the run and was added again;
  - `work` with `--role`, new and on a run that exists;
  - each refusal of point 17 with nothing changed, also with two IDs where only one is bad, and after an ended run;
  - names in a profile in `work`, cruise, `session one` and `receive`; each name rule;
  - an old loop file with no `"agents"`: `config --show` and runs as before.
- Tests check the texts of points 4 (each path), 12 (each part; a stop while an extra auditor runs; a question stop; the prepare window), 14, 15, 16 and 17 (usage lines, options with `stop`), and `config --show` with named agents, with and without problems.
- README gates pass.


## History

- 2026-12-20 05:56:21 UTC approved
- 2026-12-20 06:50:40 UTC submitted for review by dev
  summary: round 01: named agents, --role options, per-issue profiles and choice changes in work and cruise
- 2026-12-20 08:35:25 UTC rework requested: round 01: see .blt/docs/91cdd4dcd2/review/round-01/decision.md
- 2026-12-20 08:54:19 UTC submitted for review by dev
  summary: round 02: fix D1 to D14: effective install checks, add/change locks, whole writes, bad roles, empty default, config rows and missing tests
- 2026-12-20 09:02:07 UTC rework requested: round 02: see .blt/docs/91cdd4dcd2/review/round-02/decision.md
- 2026-12-20 09:33:20 UTC submitted for review by dev
  summary: round 03: one combined state file, staged writes with rollback, locked queue planning, mandatory roles, profile name data, saved default
- 2026-12-20 09:47:08 UTC rework requested: round 03: see .blt/docs/91cdd4dcd2/review/round-03/decision.md
- 2026-12-20 10:20:20 UTC submitted for review by dev
  summary: round 04: one staged publish with rollback for add, change, new start and work start; one file says the state version; live recheck of the run; full default name; saved default table check
- 2026-12-20 10:36:49 UTC rework requested: round 04: see .blt/docs/91cdd4dcd2/review/round-04/decision.md
- 2026-12-20 13:25:57 UTC submitted for review by dev
  summary: round 05: rebase on B228; run-ID replanning, live finish recheck, shared ended-run cleanup, guard placement, lead-4 to lead-7
- 2026-12-20 13:35:57 UTC rework requested: round 05: see .blt/docs/91cdd4dcd2/review/round-05/decision.md
- 2026-12-20 14:41:52 UTC submitted for review by dev
  summary: round 06: D1-D3 fixed, stop-shown.loop-old leak removed, mutant proofs and all gates pass
- 2026-12-20 14:49:29 UTC closed: accepted in round 06

## Notes

- 2026-12-20 05:58:40 UTC navigator: preparation: designer not needed, architect needed, contract audit needed, auditors lead: Adam 2026-12-20: important part; Opus as architect (engine, loop file, restart), Sonnet audits the contract, DeepSeek writes, Sonnet leads
- 2026-12-20 06:04:58 UTC architect: proposed B227: receive reads a profile by itself and finds no agent in a list entry; out of scope here, but receive must resolve agent names
- 2026-12-20 06:08:45 UTC architect: contract ready: named agents in supervisor.agents, --role and --profile for each issue in cruise and --role in work, change of an issue in the run; 6 steps in architecture.md
- 2026-12-20 06:09:34 UTC contract-auditor: contract audit: changes needed (P2: 3, P3: 3); see .blt/docs/91cdd4dcd2/contract-audit.md
- 2026-12-20 06:10:58 UTC architect: contract ready: contract audit CA1 to CA6 answered (rounds and sessions for each issue, identity of an agent entry, Changed: line parts, paths of name errors, usage lines)
- 2026-12-20 06:11:26 UTC contract-auditor: contract audit: no findings
- 2026-12-20 08:22:12 UTC navigator: no agent left round 01: again: Navigator: the Claude usage limit reset at 9:20
- 2026-12-20 08:35:40 UTC navigator: changes needed round 01: rework: Navigator under the work contract (cruise.rework 320): D1 to D14 are within the contract, do all. Keep D5 small: existing names stay valid, no new rule.
- 2026-12-20 09:02:26 UTC navigator: changes needed round 02: rework: Navigator, with Adam's word of 2026-12-20: D1 to D6 are within the contract. Five of six have one cause: one change is spread over many files. Fix the cause, not each case: under the issue locks, plan the whole command from the rechecked queue, then publish the choice, role table, profile and limits of an issue in one file with write to a temporary file and rename; readers use only that file. On an error, put back the earlier files of all IDs.
- 2026-12-20 09:02:34 UTC navigator: round limit round 02: one-more-round: Navigator, with Adam's word of 2026-12-20: round 3 for D1 to D6, see the note above
- 2026-12-20 09:50:30 UTC navigator: changes needed round 03: rework: Navigator, with Adam's word of 2026-12-20: do only D4, D5 and D7. D1, D2, D3 and D6 are now out of scope (B231). Read .blt/docs/91cdd4dcd2/feedback-4.md.
- 2026-12-20 09:50:30 UTC navigator: For the lead of round 04: the contract changed (out of scope: failed writes, kills, bad state files; see B231). Make one full check as .blt/docs/91cdd4dcd2/feedback-4.md says.
- 2026-12-20 09:50:40 UTC navigator: round limit round 03: one-more-round: Navigator, with Adam's word of 2026-12-20: round 4 only for D4, D5 and D7; see .blt/docs/91cdd4dcd2/feedback-4.md. The rest is B231.
- 2026-12-20 09:51:17 UTC navigator: Adam 2026-12-20: no split, the full contract stays for this release; B231 is closed. Do D1 to D7 of round 03. This replaces the two navigator notes of today that name B231. Developer and lead of round 04: follow .blt/docs/91cdd4dcd2/feedback-4.md.
- 2026-12-20 11:53:42 UTC navigator: Round 05, developer and lead: follow .blt/docs/91cdd4dcd2/feedback-5.md. B228 is closed in main (f2fb63e): rebase first. It replaces feedback-4.md.
- 2026-12-20 13:36:40 UTC navigator: changes needed round 05: rework: Navigator: fix only D1 to D3 of round 05. Read feedback-6.md in the B226 documents directory first: it has a small approach for each fix and the limits for the developer and the lead. Older races and lead-4 are proposals, not for this issue.
- 2026-12-20 14:03:23 UTC Round 06: Devin stopped twice on its rate limit (reset 14:16 UTC). The engine did not recognize the message; proposed as a separate issue. Round started again after the reset.
- 2026-12-20 14:09:20 UTC Adam 2026-12-20: Codex audits from round 06. Navigator: the run was stopped and starts again with profile cruise-codex after the Devin reset (14:16 UTC); the code of round 06 is already in the worktree: check the diff, then finish the tests, gates and handoff. Guidance: feedback-6.md.
- 2026-12-20 14:24:25 UTC navigator: failed round 06: again: Navigator: Devin rate limit, reset at 14:21 UTC. The code of this round is already in the worktree: check the diff, then finish the tests, gates and handoff.
- 2026-12-20 14:30:27 UTC Round 06: Devin stopped on its short rate limit 3 times. Navigator: Gemini Helium (agy, by hand, log tmp/agy-b226-dev-6.log) finishes the round; then cruise with profile cruise-codex for the Codex audit.
- 2026-12-20 14:49:29 UTC closer: code commits: 3f09d6b16c07e972f5287764c487cabb1c17e722 480b552535101c1d0d2f7d14bd62b5f59ca624d3
- 2026-12-21 14:59:45 UTC archivist: archive: summary written

