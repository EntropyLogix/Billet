---
id: "4afeb5"
number: 65
title: "Let an agent start a blt-loop role when the person asks in words"
status: closed
priority: 2
depends_on: ["83d66f"]
assignee: "dev"
defer_until: null
created_at: "2026-12-02T14:57:50Z"
updated_at: "2026-12-04T05:22:54Z"
closed_at: "2026-12-03T09:27:01Z"
release: "1.4.0"
claim_id: null
---

## Closing Summary

> An agent can start a blt-loop role when the person asks in words, if "invoke" is set with blt-loop config

## Problem

A person can start a blt-loop role only by typing its command (`/blt-loop audit B55`). When the person asks in words ("audit B55"), the agent loads the skill itself, and `SKILL.md` lets it run only `status` and `flow` and give the command to the person. Some people want the agent to start the role. Others do not.

## Change

Details, decisions and steps: `.blt/docs/4afeb5/architecture.md`.

### Setting

The person's loop file (`loop.json`) gets an optional top-level key `"invoke"`:

- `"off"`: as now. This is the value when the key or the file is not there, and when the file has a problem.
- `"here"`: when the person asks for a role in words, the agent takes that role in the current session, the same as when the person types the command.
- `"session"`: when the person asks for a role in words, the agent starts that role in a new, clean session, as the supervisor of `work` does.

`"supervisor"` becomes optional too; `{}` and a file with only `"invoke"` are valid. Without `"supervisor"`, `work` works as without the file, and `work --profile NAME` refuses with `--profile needs profiles in the loop file FILE; it has no "supervisor" key.` and `Next: the person runs blt-loop config`. In the own-agent refusals of `work` and `session one` without `"supervisor"`, the file is named in place of "there is no loop file" (exact texts: decision 19 of the architecture). Any other `"invoke"` value is the problem `invoke: unknown value <json>; use "off", "here" or "session"`, listed with the other problems of the file by `work` and `config`. `blt-loop config` shows the value and can set it, with the same confirmation as for the rest of the file. Its `Loop file:` line for a valid file is exactly `Loop file: FILE, invoke: VALUE, profiles: A, B; default: X`, or `Loop file: FILE, invoke: VALUE, profiles: none` without `"supervisor"`; VALUE is `off (not set)` without the key.

### `blt-loop invoke`

New internal form, with no arguments. It needs no issue, no registry, and only `jq`. With an argument it refuses with `usage: blt-loop invoke`; without `jq` it refuses with `jq is required but not installed` (both exit 2). It checks only the shape of the file, not the agents. Its first line is exactly one of these (FILE is the absolute path of the loop file, as in `config`; decision 20):

- no file: `Invoke: off (no loop file at FILE)`
- file without the key: `Invoke: off (no "invoke" key in FILE)`
- `"off"`, `"here"`, `"session"`: `Invoke: VALUE (loop file FILE)`
- file with problems: `Invoke: off (the loop file FILE is not valid:)`, then each problem as `  - PROBLEM`, then `Next: the person runs blt-loop config`.

Then `--- instructions ---` and the rules for the value: `roles/invoke-off.md` for `off`, `roles/invoke.md` for `here` and `session`. These outputs exit 0.

`SKILL.md` tells an agent that loaded the skill itself: "**You loaded the skill yourself.** Run `blt-loop invoke` first, and do what its output says." `SKILL.md` does not hold the rules for each value, and no longer has "Never start a role (".

### Rules for the agent (`roles/invoke.md`, `roles/invoke-off.md`)

- `off`: today's rule (only `status` and `flow`, give the command), with the sentence "Never start a role (`designer`, `architect`, `dev`, `audit`, `close`, `archive`, `config`, `work`) yourself.", and how to turn it on with `blt-loop config`.
- The person's words come before the value: "here" or "in this session" means here; "in a new session" means a new session. With `off`, words start no role.
- "Start only a role that the person clearly asked for, and only for the issue that the person named." When not clear, ask.
- "Never start the next step of the loop yourself; that is `blt-loop work ID`."
- `status` and `flow` work with every value.
- `work`, `config`, `archive`, `close ID...` and `audit ID...` with more than one ID, and `audit ID` and `close ID` of a closed issue (archive forms) always run in the current session, also when the words say "in a new session". Before a new session for `audit` or `close`, the agent reads the status with `blt-loop status ID` (decision 4). `session one` keeps the refusals of `session start` for a closed issue.
- Here: run `blt-loop ROLE ID` and follow its output.
- New session: run `blt-loop session one ID ROLE [--extra [N]]` (N only when the person named it), then `session wait`; give questions to the person and the answers back with `session answer`; at the end show `blt-loop status ID` and its `Next:` line, and start nothing more.

### Run of one role (`blt-loop session one ID ROLE [--extra [N]]`)

- New internal form. Roles and checks as `session start`: `designer`, `architect`, `dev`, `audit`, `audit --extra [N]`, `close`.
- A failed extra auditor starts again (decision 23). `session one` reads the failure from `sessions.jsonl`: the session of `audit-N` in round R failed when the last line with that role and round has an `exit` of digits, not `0`. Then `audit --extra N` skips `audit-N.md already exists` and continues that report. Without that failure, the refusal of `session start` stays.
- `audit --extra` without N takes the lowest number from 2 for which the round has no `audit-N.md`, or for which the session of `audit-N` failed. A number the default profile does not have is refused as in `session start`. On an issue not in review, `--extra` (with or without N) is refused before the number is taken, with the text of `session start` (`ID is STATUS: an extra auditor works on an issue in review.` and `Next: NEXT-STEP`); it never starts the contract auditor. `session start` keeps N required.
- Refuses when the value is `off` or the file has a problem. Checks the agents as `work` does: of the default profile, or the own agent without `"supervisor"`.
- Agent, model and effort from the default profile; without `"supervisor"`, as `work` without the file.
- It makes a new run as `work` does: it removes the sessions of the last run (`$STATE/sessions`) and writes a new run file. It does this only after every check passed (decision 22): the gate, the file, the agents, no running run, the checks of the role as in `session start` (the extra auditor number against the default profile's table, not the old roles file), and the `dev` preparation. A refused `session one` changes nothing: `$STATE/sessions`, the run file and the roles file stay as they were, and no session starts. When the start fails after the run is made, the run is set `ended`.
- Same machinery as `work`: own process group, a line in `sessions.jsonl`, questions in `questions/`. `session wait`, `session answer` and `session stop` work on it.
- The run file has `kind=one` (`kind=work` for `work`; no `kind` means `work`). Refused while any run of the issue is running. `work` refuses (and names `session wait` and `session stop`) while a one-role run is running; `session start` refuses during a one-role run.
- The run ends when `session wait` reports its session ended (any exit code). A pending question keeps it running.
- Refusal texts, each first line after `blt-loop: ` (exit 2), with `Next: wait for it with blt-loop session wait ID, or stop it with blt-loop session stop ID` for the last three:
  - value `off`: `session one needs "invoke" set to "here" or "session" in the loop file FILE; the value is off.` and `Next: the person runs blt-loop config`;
  - file problems: the lines of `work` (`the loop file FILE is not valid:`, the problems, its `Next:`);
  - `session one` during a running run: `ID has a running run; session one starts no second run.`;
  - `work` during a one-role run: `ID has a running run of one role; work does not take it over.`;
  - `session start` during a one-role run: `ID has a run of one role, not a supervisor run; session start starts no role in it.`
- `session stop` of a one-role run ends with `The run of ID is stopped.`; for a `work` run the line does not change.

### Text of role sessions

`roles/supervised.md` is in every session of `work` and `session one`. Its first line says, true for both: "An agent started this session for {{ID}} with blt-loop. No person reads it or can type into it."

### Question file numbers

A new session (of `work` or `session one`) never gets a number NN for which `questions/NN-*.md` already exists in the issue's documents.

## Docs

`loop/README.md`: a section on `"invoke"`: what each value does, an example of a request in words for each value, how the words come before the value, and why a new session is better for audits (independent eyes, only the contract, the model from the profile). Also update the loop file part (who reads it), the internal forms, "Role sessions" and the `supervised.md` line in Layout (text of role sessions), the Install paragraph on an agent that picks the skill on its own, Layout (`roles/`), and one line in `## The loop` (the `flow` text) on starting a role from words. README.md: the blt-loop part names the setting and links to that section. Text for agents in Basic English.

## Done when

- Without `"invoke"` nothing changes: `invoke` prints `off` and today's rules; `work`, `config` and the roles behave as before. The only changed texts are the `Loop file:` line of `config`, the usage heading and internal forms, `SKILL.md`, the first line of `roles/supervised.md`, the `flow` text (the new line in `## The loop`), the instructions of `config` (`roles/config.md`) and the two usage refusals of `blt-loop session`, which name `one`: `usage: blt-loop session start|one|wait|answer|stop|probe ...` and `unknown session form "X"; use start, one, wait, answer, stop, or probe` (decision 21); the tests that check them change with them: the `config` test expects `Loop file: FILE, invoke: off (not set), profiles: mixed, lone, other; default: mixed`; the `flow` test and the check of the start of the `config` instructions stay as they are. All other existing tests pass unchanged.
- Tests show `blt-loop invoke` output (the exact `Invoke:` line of decision 20 and the rule file) for: no file, a file without the key, `"off"`, `"here"`, `"session"`, and a file with a problem (value `off`, the problems, `Next:` line); `"here"` with an agent of the profile not on PATH still prints `here`; `invoke x` gives `usage: blt-loop invoke` with exit 2.
- Tests show the `Loop file:` line of `blt-loop config` for a file with only `"invoke"` (`invoke: VALUE, profiles: none`) and for a file with both keys (value, profiles, default), in the exact forms of Setting.
- Tests show that an unknown `"invoke"` value is a problem from `work` and `config`, that a file with only `"invoke"` is valid and `work` with it runs as without the file, and that `work --profile NAME` with it gives the refusal from Setting.
- Tests show `session one`: refused with `off` (text of the refusal); starts a session with the default profile's agent, model and effort; a question and its answer go through; after the end the run is ended and no other session started; a second `session one` of the same role and round starts after the first run ended; an extra auditor whose session exited 1 and left `audit-2.md` starts again with `session one ID audit --extra 2` and with `session one ID audit --extra` (it takes 2), and `audit-2.md` of an auditor that did not fail is refused with `already exists`; after a refused `session one` (a role check, for example `close` on an open issue, and an extra auditor number outside the profile) the run file and `$STATE/sessions` are unchanged, and `work` and a next `session one` are not refused for a running run; `audit --extra` without N takes the next free number, and a number outside the profile is refused; `audit --extra` without N on an issue not in review is refused with the text of `session start`, and the run file and `$STATE/sessions` are unchanged; refused during a running run; `work` and `session start` refused during a one-role run, each with its text and `Next:` line; `session stop` of a one-role run prints `The run of ID is stopped.`
- A test shows that a new session skips a number whose question file exists.
- A test shows `blt-loop session x ID` refused with `unknown session form "x"; use start, one, wait, answer, stop, or probe`.
- `roles/supervised.md` has the new first line.
- `loop_shows_people_only_the_usage_forms` passes and checks (decisions 13 and 15 of the architecture): the internal forms heading is `Internal forms, for agents, not for people:`; the internal forms are, in order, `archive --finish ID...`, `invoke`, `session start ID ROLE [--extra N]`, `session one ID ROLE [--extra [N]]`, `session wait ID [--timeout SECONDS]`, `session answer ID QUESTION-FILE`, `session stop ID`, `session probe AGENT MODEL EFFORT`; the quoted sentences above are in `SKILL.md`, `roles/invoke-off.md` and `roles/invoke.md`; `SKILL.md` has no "Never start a role ("; the spelling builder takes the nested optional part of `session one`.
- `loop/README.md` and README.md describe the setting as in Docs.
- The gates from the README pass.


## History

- 2026-12-02 14:57:50 UTC approved
- 2026-12-03 09:09:49 UTC submitted for review by dev
  summary: round 01: invoke setting (off/here/session), blt-loop invoke, session one run of one role, question file numbers, docs; gates pass
- 2026-12-03 09:20:29 UTC rework requested: round 01: see .blt/docs/4afeb5/review/round-01/decision.md
- 2026-12-03 09:23:25 UTC submitted for review by dev
  summary: round 02: tests for the round in the failure read and for a failed start of session one; shorter Basic English in invoke, invoke-off and config rules; reason line removed from invoke.md; gates pass
- 2026-12-03 09:27:01 UTC closed: accepted in round 02

## Notes

- 2026-12-03 07:01:40 UTC architect: contract ready: invoke setting (off/here/session), blt-loop invoke, session one run, question file numbers; see architecture.md
- 2026-12-03 07:04:52 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 07:10:12 UTC architect: contract ready: answers CA1-CA5: session one makes a new run as work, --extra [N] optional, --profile refusal without supervisor, new supervised.md line; see architecture.md
- 2026-12-03 07:13:33 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 07:16:46 UTC architect: contract ready: answers CA1-CA5 of the second audit: rule guards and usage heading in the test, exact config Loop file line, refusal texts, invoke args and jq, agent checks; see architecture.md
- 2026-12-03 07:19:39 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 07:23:04 UTC architect: contract ready: answers CA1-CA2 of the third audit: exact Invoke: lines (decision 20), the texts that change without invoke and their tests (decision 21); see architecture.md
- 2026-12-03 07:28:49 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 07:32:04 UTC architect: contract ready: answers CA1 of the fourth audit: session one does every check before it makes the new run; a refusal changes nothing (decision 22); see architecture.md
- 2026-12-03 07:35:10 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 07:36:02 UTC architect: contract ready: answers CA1-CA2 of the fifth audit: flow text and roles/config.md in the list of changed texts; --extra on an issue not in review refused before the number is taken; see architecture.md
- 2026-12-03 07:38:32 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 08:47:37 UTC architect: contract ready: answers CA1-CA3 of the sixth audit: audit and close of a closed issue run here (decision 4); session usage refusals name one (decision 21); words come before the value; see architecture.md
- 2026-12-03 08:51:07 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 08:56:26 UTC B65 waits for B57. Restart after a failed session uses the rule of B57; do not design it again in B65.
- 2026-12-03 08:57:12 UTC architect: contract ready: answers CA1 of the seventh audit: session one reads a failed extra auditor from sessions.jsonl and starts it again, also --extra without N (decision 23); B57 and B67 are on main; see architecture.md
- 2026-12-03 09:00:11 UTC contract-auditor: contract audit: no findings
- 2026-12-04 05:22:54 UTC archivist: archive: summary written

