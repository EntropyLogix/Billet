# Contract audit: B98

## Verdict

changes needed

## Findings

### CA1 (P1) design.md does not follow the three times of the description

- Owner: designer
- Where: `.blt/docs/5efc70/design.md` lines 39-44 (Time with the wait for an answer), 42-44 (supervisor time reason), 66 (header of the mock-up), 75 (Total), 86-90 (header rule), 118-120 (Total time), 159-163 (run still going), 191-194 (README part).
- Problem: The description says: header with wall, active, waiting and other time; `Time` is active time; a header form `Run of ID: R review rounds, S sessions, wall time T, active A, waiting W, other O`; old lines give `n/a` for waiting and other. The description and the person's answer (`questions/02-architect.md`, (b)) say the designer updates `design.md` before development. That did not happen: `design.md` was last changed at 20:05 UTC, before the owner note of 20:07; `sessions.jsonl` has no designer line after 20:06:11. The success mock-up still has `wall time 8m24s` only, and its `Time` cells are from first start to last end. Done when asks for the success mock-up byte for byte, so the developer has no valid target. `architecture.md` (Risks) says the same.
- Reproduce: `sed -n '39,44p;66p;86,90p' .blt/docs/5efc70/design.md`; compare with the "Time has three parts" part and the header line in Done when of `blt show B98`.
- Expected: `design.md` has the header with the four times (and its words), in the rules and in the success mock-up, with A + W + O = T; `Time` and `Total` as active time; a mock-up or rule for old lines (`waiting n/a, other n/a`); the running state with the four times; the README part names the four times and the note that `Total` can be more than active with sessions in parallel. The numbers of the mock-up add up as the rules say.

### CA2 (P2) "the commit of the work" is the commit of the issue files

- Owner: architect
- Where: description, "Under the table" (`the commit of the work: hash, subject, files changed, lines added and removed`); `architecture.md` D11; `design.md` lines 141-144 and 81.
- Problem: D11 takes the `Commit:` line of the closer, else the commit that added `.blt/closed/KEY.md`. That commit is made by `commit_issue_files` (`loop/bin/loop:1510`): subject `Close TITLE` or `Record the sessions of TITLE`, with only the issue files. It is not the commit of the work. Example from git: `d8fdfd5 Close Show blockers ...` has 8 files, all under `.blt/`, +250 -0; the code is in `5e4a7f5 Show blockers ...` (4 files, +119 -2). So `F files, +A -D` counts loop documents, not the change. The description and D11 do not agree.
- Reproduce: `git show --numstat --format='%h %s' d8fdfd5` and `git show --numstat --format='%h %s' 5e4a7f5`; read `commit_issue_files` and `finish_run` (`loop/bin/loop:1695`).
- Expected: one rule in the description, D11 and the design: either the code commit(s) of the accepted change (say how the report finds them, for example from the audited commit and the base of the last handoff, and what it prints for more than one commit or for code not committed), or the close commit, with words that say it (for example `close commit: ...`) and the description changed to match.

### CA3 (P2) Model and effort of the supervisor row: `-` or `n/a`

- Owner: architect
- Where: description, Done when "Rows" (`an empty recorded model or effort shows -`); `architecture.md` D5 (supervisor line with `model ""`, `effort ""`), D6 (model and effort of the last counted answer, else `n/a`), D8 (`A recorded "" shows - for every agent`); `design.md` lines 74, 99-101, 149.
- Problem: The supervisor line always has a recorded `""` model and effort, so D8 and the description give `-`, and D6 and the design give the value from the transcript or `n/a`. Also: the success mock-up has a `codex` supervisor with effort `n/a`, but the architecture reads the Codex effort from `turn_context` `payload.effort`; a real rollout file on this machine has it (`{"effort":"xhigh","model":"gpt-6.2-sol"}`). The rule for a Claude supervisor (no effort in its transcript) is `n/a` in D6 but `-` by D8.
- Reproduce: read D5, D6 and D8 of `architecture.md` and `design.md` line 74; run `jq -c 'select(.type=="turn_context") | .payload | {effort, model}'` on a file in `~/.codex/sessions`.
- Expected: one rule: the supervisor row takes model and effort from its transcript, `n/a` when they cannot be read; the `-` rule is for role rows only. The description, D8 and the design say it; the codex mock-up row shows an effort, or the fixture has no `turn_context` and the design says so.

### CA4 (P3) Count of questions counts files, not questions

- Owner: architect
- Where: `architecture.md` D13; `design.md` lines 135-136.
- Problem: One session can ask more than once: the supervised rules add a `## Question` section at the end of the same file, and `question_pending` (`loop/bin/loop:3283`) sees a new question by the file's `cksum`. D13 counts files with a `## Question` line, so two questions in one file count as 1. Also a file named in `sessions.jsonl` can be gone: `.blt/docs/5efc70/sessions.jsonl` names `questions/01-designer.md`, which is not on disk.
- Reproduce: `cat .blt/docs/5efc70/sessions.jsonl`; `ls .blt/docs/5efc70/questions`; read `question_pending`.
- Expected: the count is the number of `## Question` lines in the question files of the issue (the design says the same words), or the rule says that it counts files.

### CA5 (P3) The last supervisor window can take in later runs of one role

- Owner: architect
- Where: `architecture.md` D6 (`up to the next run value (none: to the end)`).
- Problem: Role lines have no `run` value. Role lines of a later `session one` run (`new_run one`, `loop/bin/loop:3064`) fall into the window of the last `work` run, so the window and the supervisor tokens counted in it go on to the end of that later run, when the supervisor session can do other work.
- Reproduce: read D6 and `new_run`; think of `work` that ends, then `blt-loop session one ID audit` a day later.
- Expected: `record_session` writes `run` (the `started=` of the run file) in role lines too, and D6 selects role lines by `run`; or D6 says why the window stays as it is.

### CA6 (P3) Test of "the supervisor printing the report after the closer"

- Owner: architect
- Where: description, Done when, first item; `architecture.md` D15 and Affected code (`tests/cli.rs`).
- Problem: The supervisor is an agent; a test cannot see it print the report. A test can only check the text of the `work` output (step 6 of `supervisor.md`). Also, tests that run `work` with `CLAUDECODE=1` (`tests/cli.rs:10919`) get `CLAUDE_CODE_SESSION_ID` from the outer Claude Code session (it is set in this session and names a real transcript), and the existing env clean-up (`tests/cli.rs:7605-7606`) removes only `CLAUDECODE` and `CODEX_THREAD_ID`. A report test without its own `CLAUDE_CONFIG_DIR` and `CODEX_HOME` and without these variables removed reads real transcripts.
- Reproduce: `sed -n '81,83p' loop/roles/supervisor.md`; `sed -n '7600,7610p;10919p' tests/cli.rs`; `env | grep CLAUDE_CODE_SESSION_ID`.
- Expected: Done when says: the `work` output has step 6 with `blt-loop report ID` after the closer ends and before `Next:`. The architecture says that tests remove `CLAUDE_CODE_SESSION_ID`, `ANTIGRAVITY_CONVERSATION_ID` and `ANTIGRAVITY_AGENT` or set them, and always set a test `CLAUDE_CONFIG_DIR` and `CODEX_HOME`.

## Sources

- `blt show B98` (description, notes of 20:02 to 20:18); `.blt/docs/5efc70/design.md`, `architecture.md`, `questions/02-architect.md`, `sessions.jsonl`; `ls -la .blt/docs/5efc70` for file times.
- `loop/bin/loop`: `usage`, `own_agent`, `state_dir`, `new_run`, `record_session`, `session_run`, `session_launch`, `session_report`, `session_answer`, `session_stop`, `question_pending`, `recorded_failure`, `contract_audit_count`, `made_by`, `role_checks`, `role_work`, `role_status`, `section`, `verdict`, `items`, `tally`, `commit_issue_files`, `finish_run`, dispatch. `contract_audit_count`, `recorded_failure` and `made_by` select by role, so a `supervisor` line does not change them (read, not run).
- `loop/roles/supervisor.md` steps 5-6; `loop/README.md` `## Supervisor` (lines 195-250); `loop/templates/decision.md`.
- `git show --numstat` of `d8fdfd5` and `5e4a7f5`.
- Claude transcripts on this machine: `type` `assistant` lines have `message.id`, `message.model`, `timestamp` and `message.usage` with the four fields; in 20 transcripts, 420 message IDs repeat, all with the same `usage`; `projects/*/SID/subagents` exists; `CLAUDE_CODE_SESSION_ID` is set and names a transcript.
- A Codex rollout file on this machine: `token_usage_record` lines with `payload.response_id`, `payload.model`, `payload.usage` (`input_tokens`, `cached_input_tokens`, `cache_write_input_tokens`, `output_tokens`, `reasoning_output_tokens`, `total_tokens`); `input_tokens + output_tokens = total_tokens` in the lines checked; `turn_context` has `payload.effort`.

## Not verified

- `ANTIGRAVITY_CONVERSATION_ID` as the agy session ID (no agy session here).
- Codex files of the older form (`event_msg` `token_count` only) and `archived_sessions/`.
- The Devin transcript path in the architecture.
