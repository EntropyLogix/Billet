# Architecture: B98

## Goal

`blt-loop report ID` prints the run summary from files that blt-loop and
the agents already keep: a header with wall, active, waiting and other
time; a table of sessions with active time and tokens; the lines under
the table. It reads only. The supervisor shows it after the closer.

Read before this document: `loop/bin/loop` (`usage`, `own_agent`,
`state_dir`, `new_run`, `session_launch`, `session_run`,
`record_session`, `session_report`, `session_answer`, `session_stop`,
`finish_run`, `commit_issue_files`, `section`, `verdict`, `items`,
`contract_audit_count`, `recorded_failure`, `made_by`, `role_work`,
dispatch), `loop/roles/supervisor.md`, `loop/README.md`
(`## Supervisor`), `.blt/docs/1fe0a2/sessions.jsonl`, and real agent
files on this machine (see "Token sources" in Approach).

The person decided (answer in `questions/02-architect.md`): agy and Devin
tokens are `n/a` in B98; B100 (agy) and B101 (Devin) are the follow-up
proposals. The issue description is the owner's text and wins over
`design.md` where they differ (B99 is the issue for the lost update).

Contract audit 1 (`contract-audit.md`, changes needed) and its answers:

- CA1 (designer): `design.md` now has the four times, `Time` and `Total`
  as active time, the old-line and running states, and the README words.
  Checked: the mock-up sums add up (active 8m08s = sum of `Time`;
  8m08s + 2m00s + 46s = 10m54s; old lines 10m08s; token totals).
- CA2: the `commit:` line names the code commit(s) of the accepted
  change, found as `blt-loop close` proves it on the main branch (D11).
- CA3: `-` only in role rows; the supervisor row takes model and effort
  from its transcript, else `n/a` (D6, D8).
- CA4: each `## Question` line counts (D13).
- CA5: role lines get `run` too; the supervisor window selects role lines
  by `run` (D2, D6).
- CA6: the test checks step 6 in the `work` output; report tests read
  only fixture transcripts (D15, "Tests").

## Decisions

- **D1. One shell script.** The report is a new function in
  `loop/bin/loop` (POSIX sh, `jq`, `awk`, `git`), like `status`. `need`
  stays `blt jq git`. The dispatch gets `report` with `need`.
- **D2. Record the start of each part and the run.** A session runs in
  parts: it ends at a question and goes on after the answer.
  `session_launch` writes `part=` (same time as `started=`) and `run=`
  (`started=` of the run file) in `info`; `session_answer` writes `part=`
  now before it starts the next part. `record_session` adds
  `"part_started"` and `"run"` to each line. `started` keeps the first
  start, so the other readers of `sessions.jsonl` see no change (they
  select fields by name).
- **D3. Sessions and parts from `sessions.jsonl`.** Every line, from all
  runs. A role session is one `session` value (when it is empty: one
  `started` value with its role and round). Each line is the end of one
  part: from `part_started` to `ended`.
  - Active time of a session: the sum of its parts.
  - Waiting time of a session: the gaps from the `ended` of one part to
    the `part_started` of the next part of the same session (a session
    goes on only after an answer).
  - Lines without `part_started` (runs from before this change): the
    session has one part from `started` to its last `ended`, and the
    header shows `n/a` for waiting and other time.
- **D4. Header times.** Wall: from the first `started` of all lines
  (supervisor lines too) to the last `ended` of the lines in the table.
  Sessions can run at the same time (extra auditors), so the header does
  not add up session times; it splits wall time into intervals:
  - active: time in which at least one part ran;
  - waiting: other time in which at least one session waited for an
    answer (a gap of D3);
  - other: wall less active and waiting (never below 0).
  Reason: the three parts then add up to wall time. The `Time` column
  stays the sum per session (D3), so with sessions in parallel the
  `Total` time can be more than the active time of the header; the
  README says so.
- **D5. `work` records the supervisor in `sessions.jsonl`.** Each call of
  `blt-loop work ID` (new run or attached) adds one line: `role`
  `supervisor`, `round` `""`, `agent` from `own_agent`, `model` `""`,
  `effort` `""`, `session` the agent's session ID from the environment,
  `started` now, `ended` `""`, `exit` `""`, `question` `""`, and `run` =
  `started=` of the run file. Session ID: `claude`
  `CLAUDE_CODE_SESSION_ID`, `codex` `CODEX_THREAD_ID`, `agy`
  `ANTIGRAVITY_CONVERSATION_ID` when set (its tokens are `n/a` anyway).
  When `own_agent` prints nothing (Devin, a person in a shell), no line
  and no supervisor row. Reason: `sessions.jsonl` survives new runs and is
  committed with the issue; `new_run` removes `$STATE/sessions`.
  `contract_audit_count`, `recorded_failure` and `made_by` select by role,
  so a `supervisor` line changes none of their results; a test proves it.
- **D6. Supervisor window.** For each distinct `run` value R of the
  supervisor lines: from R to the last `ended` of the role lines with
  the same `run` value (D2). No such role line: an empty window. So a
  later `session one` run (its own `run` value) does not widen the
  window. A supervisor answer counts when its time is in a window (the
  edge is inside). `Sessions` of the row = distinct supervisor `session`
  values. Model and effort: of the last counted answer (codex: model of
  the answer, effort of the last `turn_context` before it; claude: model
  of the answer, effort `n/a`), else `n/a`; never `-`. Its `Time` is
  `-`.
- **D7. Running sessions.** A session is running when its directory in
  `$STATE/sessions` has `session_running` true (read only; the report
  never calls `session_report`, which writes). A running session is left
  out of the table, the sums and the header times, also when it has
  earlier lines, and is counted in `, N session(s) still running`.
- **D8. Empty model or effort.** In role rows a recorded `""` shows
  `-`. The supervisor row does not use the recorded values (D6). `n/a`
  is only for values that cannot be read.
- **D9. Tokens of agy and Devin are `n/a`** (the person's answer). An agy
  role or supervisor row has `n/a` in the four token cells. Devin has no
  row (D5). `loop/README.md` names B100 and B101 in one line each, as
  open follow-ups. No probe of agy or Devin in B98.
- **D10. Verdict lines** reuse `section`, `verdict` and `items`:
  - contract audits: notes `contract-auditor: contract audit: VERDICT` in
    time order; counts by priority from the `## Findings` headings
    `ID (Pn)` of `contract-audit.md`, for the last audit only;
  - review rounds `01` to the highest round in `sessions.jsonl`, from
    `review/round-NN/decision.md` (verdict, `## Changes` headings);
    `no decision` when the file is missing or its verdict is
    `in progress`.
- **D11. Commit line: the code commit(s) of the accepted change.** The
  `Commit:` line of the closer's `result` file is the commit of the issue
  files (`commit_issue_files`), so the report does not use it for the
  hash. It finds the code as `accepted_on_main` does, without refusing:
  - from the last round whose `decision.md` is `accepted`: its
    `handoff.md` gives the `Change:` line (after the last
    `Fingerprint:`) and the audited commit (`Fingerprint: HEAD HASH`);
  - main checkout: the first worktree of the registry's repository, its
    branch; base: `git merge-base` of the audited commit and that branch;
  - the commits C in base..branch, newest first, and j from 1, where the
    change from `C~j` to C (same exclusion of `.blt`) is the `Change:`
    line. The range is `C~j..C`.
  - Of that range only commits that change a file outside `.blt/` count
    (so a `Close TITLE` commit on top is not in it). One: `commit: HASH
    SUBJECT, ...`; more: `commits: N, FIRST..LAST, ...` (short hashes).
    Files and `+A -D` from `git diff --numstat` over these commits, files
    outside `.blt/` only, distinct; a binary file counts as a file with 0
    lines.
  - Not found (no accepted round, no `Change:` line, the empty change,
    a git error): `commit: none (Not committed: TEXT)` when the last
    closer `result` file has a `Not committed:` line, else
    `commit: none`.
  The developer may move the search out of `accepted_on_main` into one
  function that both use; `blt-loop close` keeps its behavior and its
  tests.
- **D12. Failed and started again** from role lines only: failed = the
  last line of a session has an `exit` that is a number other than `0`;
  started again = second or later distinct session of one role and
  round. In time order.
- **D13. Questions** = the number of lines that are exactly
  `## Question` in the files `.blt/docs/KEY/questions/*.md` (two in one
  file count 2). Files named in `sessions.jsonl` but gone count 0.
- **D14. Exit codes.** 0 for every state of the design, also with
  missing transcripts. `refuse` (exit 2) for wrong arguments
  (`usage: blt-loop report ID`) and for an issue `load` cannot find.
- **D15. Supervisor step.** `loop/roles/supervisor.md` step 6: after the
  closer ends and its `Commit:` line, run `blt-loop report ID` and put its
  output, unchanged, in a code block before `Next:`; if it fails, say so
  in one line and go on. A test cannot see an agent do this; it checks
  the text of step 6 in the `work` output.

## Approach

**Token sources.** Per answer: a time, a model, four counts. One answer counts once (by its
ID). A missing or unreadable file gives `n/a` in the four cells of that
session; a missing field gives `n/a` in its cell only.

| Agent | Where | One answer | Input | Output | Cache read | Cache write |
| --- | --- | --- | --- | --- | --- | --- |
| claude | `${CLAUDE_CONFIG_DIR:-~/.claude}/projects/*/SID.jsonl` and `projects/*/SID/subagents/*.jsonl` | line with `type` `assistant`; ID `message.id`; time `timestamp`; model `message.model`; usage `message.usage` | `input_tokens` | `output_tokens` (thinking is in it) | `cache_read_input_tokens` | `cache_creation_input_tokens` |
| codex | `${CODEX_HOME:-~/.codex}/sessions/YYYY/MM/DD/rollout-*-SID.jsonl` (also `archived_sessions/`) | line with `type` `token_usage_record`; ID `payload.response_id`; time `timestamp`; model `payload.model`; usage `payload.usage` | `input_tokens` - `cached_input_tokens` | `output_tokens` (reasoning is in it: `total_tokens` = input + output) | `cached_input_tokens` | `cache_write_input_tokens` if present, else `n/a` |
| codex, older files | same file, no `token_usage_record` | `event_msg` with `payload.type` `token_count`: `payload.info.total_token_usage` is a running total; take the last total in the window less the last total before it | as above | as above | as above | as above |
| agy | its own store is SQLite (`~/.gemini/antigravity-cli/conversations/ID.db`); form of `stream-json` usage not known | not read (D9, B100) | `n/a` | `n/a` | `n/a` | `n/a` |
| devin | `~/.local/share/devin/cli/transcripts/NAME.json` (`session_id`, `steps[].timestamp`, `steps[].metrics`) | not read (D5, D9, B101) | | | | |

Supervisor effort: codex `payload.effort` of the last `turn_context`
before the answer; Claude transcripts have no effort: `n/a`. The Codex
`--json` output in the session log is not read: `new_run` removes it,
and the rollout file has the same counts with times.

Checked on this machine: a Claude transcript repeats one `message.id` on
up to 3 lines with the same `usage`; a Codex rollout file has
`token_usage_record` lines with a distinct `response_id` each, and
`token_count` events that repeat one total.

**Flow.** `report` runs `load ID` and `state_dir` (no lock, no write). One `jq`
program over `sessions.jsonl` builds sessions and parts (D3, D5, D7); one
reader per agent gives the counts per session (role: all answers;
supervisor: answers in the windows of D6). `awk` makes the intervals of
D4, sums the rows, writes the number and time forms of the design and
pads the columns. Then the lines under the table (D10 to D13). Output
goes to standard output; nothing depends on a terminal.

Transcript times have fractions of a second (`...54.911Z`); cut them
before `fromdateiso8601`.

**Tests.**

- Every report and `work` test sets a test `CLAUDE_CONFIG_DIR` and
  `CODEX_HOME`, and removes or sets `CLAUDECODE`,
  `CLAUDE_CODE_SESSION_ID`, `CODEX_THREAD_ID`, `ANTIGRAVITY_AGENT` and
  `ANTIGRAVITY_CONVERSATION_ID`. Reason: this machine's agent sessions
  set them, and a test must not read real transcripts.
- The expected success text is the design's mock-up with the fixture's
  ID and commit hash put in, nothing else.

## Affected code

- `loop/bin/loop`: `usage()` line; dispatch `report`; new report
  functions; `session_launch`, `session_answer`, `record_session` (D2);
  `role_work` (D5).
- `loop/roles/supervisor.md`: step 6 (D15).
- `loop/README.md`: `### Report` in `## Supervisor` (design "Texts"),
  with the token sources in short form, the meaning of the four times,
  and the note about `Total` with sessions in parallel; the
  `sessions.jsonl` item names `part_started`, `run` and the `supervisor`
  lines.
- `tests/cli.rs`: fixture `sessions.jsonl`, notes, review files with a
  handoff `Change:` line, state directory, a code commit with a
  `Close TITLE` commit after it, and transcripts under a test
  `CLAUDE_CONFIG_DIR` and `CODEX_HOME`.

## Steps

1. Record parts and runs (D2) and the supervisor line (D5). Tests: a
   session with a question has two lines with their own `part_started`;
   each line has `run`; `status`, `contract_audit_count`, `made_by` and
   restarts give the same results with a supervisor line.
2. Token readers for claude and codex (both file forms): message ID
   once, subagent files, window filter by `run`, missing file `n/a`.
3. The report: rows, sums with `+` and `n/a`, number and time forms,
   header times (D3, D4), states (empty, running, error); the success
   mock-up of the design byte for byte.
4. Lines under the table (D10 to D13), with the code commit search of
   D11 shared with `blt-loop close`.
5. `usage()`, `supervisor.md` step 6, `loop/README.md` `### Report`.
6. Gates of the README.

## Risks and open questions

- The code commit search (D11) needs the audited commit and the main
  branch. After `git gc` or a rewritten main branch it can find nothing;
  the line is then `commit: none`, never an error.
- Agent file forms change with agent versions. Every reader takes a
  missing file or field as `n/a` and never fails (D14).
- The supervisor's transcript can hold other work inside a window; the
  report counts it.
- `sessions.jsonl` is committed with the issue; the supervisor line adds
  the agent's session ID. Role lines already have session IDs.
- A test commit has another hash than the mock-up; the test puts its own
  hash and ID into the expected text, nothing else.
