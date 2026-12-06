# Design: B98

## Goal

After `blt-loop work ID` the person sees, in one short text, what the loop
cost: how many sessions ran, of which role and round, with which agent and
model, how long, and how many tokens; then the verdicts, the questions, the
failed sessions and the commit. `blt-loop report ID` prints it; it is the
same text the supervisor shows at the end of a run.

Looked at before this design (read with `sed` and run): `blt-loop status B97`
(the closest view: `Issue:` line, `Round 01:` blocks, `[agent, model,
effort]`), the `usage()` text in `loop/bin/loop`, and
`.blt/docs/1fe0a2/sessions.jsonl` (fields `role`, `round`, `auditor`,
`agent`, `model`, `effort`, `session`, `started`, `ended`, `exit`,
`question`). Preparation roles (designer, architect, contract audit) get
round `00` (`role_checks` in `loop/bin/loop`). A session that goes on after
an answer keeps its `started` value; B98 adds `part_started` to each line
(architecture D2). Rewritten after the contract audit
(`contract-audit.md`): times of the description (CA1), the commit of the
work (CA2), supervisor model and effort (CA3), question count (CA4). The
closer makes the code commit and blt-loop then commits the issue files
(`commit_issue_files`, `finish_run` and `roles/closer.md`, read).

## Decisions

- The report covers every session in `sessions.jsonl` of the issue, from all
  runs. Reason: a stop and a new `work` are the same piece of work.
- Plain text, ASCII only, no colour, columns padded with spaces. Reason: fits
  `status`, works in every terminal, in a pipe and with a screen reader.
- One row per role, round, agent, model and effort; sessions with the same
  values are one row with a count. Reason: every cell has one value; rows
  split only when a new run used another profile.
- Role names are the `role` values of `sessions.jsonl`: `designer`,
  `architect`, `contract-audit`, `dev`, `lead`, `audit-N` (extra auditor N),
  `closer`, and `supervisor`. Reason: the same names as in the files.
- The round is shown as stored (`00`, `01`, ...); `00` is the preparation
  before the first review round. The supervisor row shows `-`. Reason: the
  same round IDs as in `status` and in the review directories.
- Rows in order of their first start; the supervisor row after them; the
  total row last. Reason: the table reads as the run went.
- Tokens in short form (`842`, `6.1k`, `412.3k`, `12.4M`). Reason: keeps the
  table near 110 columns; exact counts are not needed to see the cost.
- (CA1) Four times in the header: wall, then active, waiting and other,
  which add up to wall. The `Time` column and the `Total` time are active
  time only. Reason: the description; the person sees what the agents ran
  apart from the time spent waiting for them.
- The words of the header are the ones of the description:
  `wall time T, active A, waiting W, other O`. Reason: short, and the order
  says that the last three are parts of the first.
- The supervisor row has `-` as its time. Reason: the supervisor runs for
  the whole run; its time is the wall time in the header and would count
  twice.
- (CA3) Model and effort of a role row are as recorded; a recorded `""`
  shows `-`. The supervisor row takes them from its transcript, `n/a` when
  they cannot be read (a Claude transcript has no effort). Reason: `work`
  records `""` for the supervisor, so `-` would hide a value that is known.
- (CA2) The `commit:` line names the code commit of the accepted change,
  not the commit of the issue files that blt-loop makes after it. Reason:
  the person wants the size of the work; the issue files are loop
  documents. How the report finds it: architecture D11.
- (CA4) `questions to the person` counts questions, not files: two
  `## Question` sections in one file count 2. Reason: each one is a stop
  for the person. How the report finds them: architecture D13.
- A total with an `n/a` value in its column is the sum of the known values
  with `+` after it (`1.2M+`); with only `n/a` values it is `n/a`. Reason:
  the person still sees a lower bound, and the `+` says it is one.
- The four lines under the table are always there (with `0` or `none`),
  except the verdict lines, which are there only for audits that ran.
  Reason: a fixed form is easy to read and to test.
- No `Next:` line. Reason: the report is a summary, not a step; the
  supervisor puts its own `Next:` after it.
- No money amounts, no option flags. Reason: the issue says so; `--json` is
  not asked for.

## Views and states

One view: the output of `blt-loop report ID` on standard output, exit code
0. The supervisor runs it after the closer session ends (and after the
commit step of blt-loop), and puts the output, unchanged, in a code block in
its last message, before its `Next:` line.

### Success (a run that ended)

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
```

Rules:

- **Header:** `Run of ID: R review round(s), S session(s), wall time T,
  active A, waiting W, other O` on one line. R is the highest review round
  in `sessions.jsonl` (`00` does not count). S is the number in the
  `Sessions` column of the total row. Singular for 1 (`1 review round`,
  `1 session`). The four times (architecture D3 and D4 say how they are
  found):
  - T, wall: from the first start (supervisor lines too) to the last end.
  - A, active: time in which at least one part of a session ran.
  - W, waiting: other time in which a session waited for an answer from
    the person.
  - O, other: the rest (the supervisor between sessions, a stopped run, the
    time before a failed session started again).
  - A + W + O = T, in whole seconds, each in the time form.
  - Lines from before B98 (no `part_started`): `waiting n/a, other n/a`;
    A and T are still given.
- An empty line, the table, an empty line, the lines under the table.
- **Columns**, in this order: `Role`, `Round`, `Sessions`, `Agent`,
  `Model`, `Effort`, `Time`, `Input`, `Output`, `Cache read`,
  `Cache write`. Each column is as wide as its widest cell or header; two
  spaces between columns; text left-aligned; `Sessions`, `Time` and the four
  token columns right-aligned, with their headers. No trailing spaces.
- `Sessions`: distinct sessions of the row (one session that went on after
  answers counts once; a session started again counts again).
- `Agent`, `Model`, `Effort`: as recorded in `sessions.jsonl`; a recorded
  `""` shows `-` (for example `agy` with no effort). For the supervisor:
  the agent `work` recorded, and the model and effort from its transcript,
  else `n/a`; never `-`.
- `Time`: active time of the row, the sum of the parts of its sessions. The
  wait for an answer is not in it. The supervisor row shows `-`.
- **Token columns:**
  - `Input`: input tokens not read from a cache.
  - `Output`: output tokens, reasoning included.
  - `Cache read`: input tokens read from a cache.
  - `Cache write`: input tokens written to a cache.
  - An agent that does not give a value shows `n/a` in that cell. The
    architecture document says where each agent's values come from.
- **Number form:** below 1000, the whole number (`842`); below 999950,
  thousands with one decimal and `k` (`6.1k`, `412.3k`); else millions with
  one decimal and `M` (`1.0M`, `12.4M`). Round half up. `0` is `0`.
- **Time form:** below 60 seconds `24s`; below an hour `3m02s`; else
  `1h02m`. Whole seconds, rounded down. No time is `0s`.
- **Supervisor row:** only when `work` recorded a supervisor. Its tokens
  count only answers inside the run (architecture D6). Several supervisor
  sessions (for example after `work` again) are one row with their count.
- **Total row:** `Total` in `Role`; `Sessions` and the token columns are
  sums; `Time` is the sum of the active time of the role rows (not the
  supervisor); other cells empty. `+` and `n/a` as in the decisions. When
  sessions ran at the same time (extra auditors), this `Time` is more than
  the active time in the header; that is correct, not an error.

Lines under the table, in this order:

1. One line for each contract audit that ran, then one for each review
   round:
   - `contract audit N: VERDICT[, P1 n, P2 n, P3 n]` — N from 1 in time
     order; the verdict from the note `contract audit: VERDICT`; the counts
     by priority from `contract-audit.md` for the last audit only (earlier
     audits have no document left, so only the verdict).
   - `round NN: VERDICT[, P1 n, P2 n, P3 n]` — the verdict and the changes
     by priority of `decision.md` of that round; `round NN: no decision`
     when it has none.
   - Only priorities with a count above 0, highest first. No counts for
     `accepted` or `no findings`.
2. `questions to the person: N` — the number of questions the person was
   asked; two `## Question` sections in one question file count 2.
3. `sessions failed or started again: N[ (ROLE ROUND failed, ROLE ROUND
   started again, ...)]` — a failed session ended with a non-zero exit code;
   a session started again is a second or later session of the same role in
   the same round. In time order.
4. `commit: HASH SUBJECT, F file(s), +A -D` — the code commit of the
   accepted change (not the `Close TITLE` commit of the issue files);
   architecture D11 says how the report finds it. When the change has more
   than one commit: `commits: N, FIRST..LAST, F file(s), +A -D`, with short
   hashes, F the distinct files and A, D the sums over all of them.
   `commit: none` when there is none yet; `commit: none (Not committed:
   TEXT)` when blt-loop saved that line for the closer.

In this mock-up `dev 01` asked one question: its first part ran 1m00s,
the answer came 2m00s later, its second part ran 30s. Other time is the
46s of the supervisor between sessions. The codex supervisor has its
model and effort from `turn_context` in its rollout file, and its lines
have no `cache_write_input_tokens`, so `Cache write` is `n/a` and the
total has `+`.

### A row with `n/a`

The same run with an `agy` supervisor (the whole table, last two rows
shown; the `Input` column is narrower):

```
supervisor  -             1  agy     n/a                n/a         -    n/a     n/a         n/a          n/a
Total                     6                                     8m08s   186+  30.5k+       2.8M+      141.5k+
```

### Lines from before B98

The same run, recorded without `part_started`: each session is one part
from its `started` to its last `ended`, so `dev 01` has `Time` 3m30s, the
total 10m08s, and the header:

```
Run of B97: 2 review rounds, 6 sessions, wall time 10m54s, active 10m08s, waiting n/a, other n/a
```

### Failed and started again

```
sessions failed or started again: 2 (dev 01 failed, dev 01 started again)
```

### Run still going

Sessions still running are not in the table, the sums or the times. The
header has the four times up to the last `ended`, then
`, 1 session still running` (`N sessions still running`):

```
Run of B97: 1 review round, 3 sessions, wall time 4m10s, active 3m40s, waiting 0s, other 30s, 1 session still running
```

### Empty (no session ended)

```
Run of B98: no sessions yet
```

Exit code 0, nothing else.

### Error

Wrong arguments or an unknown issue: the usual refusal on standard error,
exit code not 0:

```
blt-loop: usage: blt-loop report ID
```

A transcript that is missing or cannot be read is not an error: its cells
are `n/a`.

## Texts

- Usage line in `usage()`, after `status`:
  `  blt-loop report ID              run summary: sessions, time, tokens`
- All texts of the report are given above, exactly. Lower case after the
  header, as in the issue's example (`round 01: changes needed, P1 1, P2 2`).
- `loop/README.md`: a short part `### Report` in `## Supervisor` that gives
  the command, the mock-up of a success, the four times of the header
  (wall, active, waiting, other; A + W + O = T), the meaning of each
  column, that `Total` time can be more than active time when sessions ran
  at the same time, the number and time forms, `n/a` and `+`, where each
  agent keeps its token counts, and B100 and B101 as follow-ups for agy and
  Devin tokens.

## Interactions

- A person runs `blt-loop report ID` from the main checkout or a linked
  worktree, at any time. It reads only; it writes and claims nothing and
  takes no lock.
- The supervisor runs it once, after the closer session ends, and shows its
  output unchanged; when the report fails, the supervisor says so in one line
  and goes on.

## Accessibility

- ASCII only; no colour, no box lines, no tabs. Meaning never depends on
  colour or on alignment alone: every line under the table has its own
  label, and missing values are the word `n/a`, not an empty cell.
- The table is about 110 columns wide with Claude model names; on a narrow
  screen lines wrap but every value stays in the text. A pipe gets the same
  text as a terminal.

## Open questions

None for the person. For the architect: CA2 (which commit D11 reads),
CA3 (D8 says `-` for every agent; this design says `-` for role rows
only) and CA4 (D13 counts files) must follow the decisions above.
