# Contract audit: B98

## Verdict

accepted with notes

## Findings

### CA1 (P3) "No time is `0s`" can be read as "a time is never `0s`"

- Owner: designer
- Where: `.blt/docs/5efc70/design.md` line 146 (Time form).
- Problem: The new sentence "No time is `0s`." means "a time of zero shows `0s`", but it reads in Basic English as "no time ever shows `0s`". The running-state mock-up (line 223) has `waiting 0s`, so the two readings give different output. Text that agents read must have one meaning (AGENTS.md).
- Reproduce: `sed -n '145,146p;223p' .blt/docs/5efc70/design.md`.
- Expected: one meaning, for example "A time of 0 seconds is `0s`." The developer can go on with the reading of the mock-up (`0s`).

## Sources

- Findings of the last audit (`contract-audit-prev.md`), checked:
  - CA1 fixed: `design.md` lines 44-50, 106-120, 133-134, 150-154, 200-224, 252-258 have the four times, `Time` and `Total` as active time, old lines (`waiting n/a, other n/a`), the running state with the four times, and the README words. Sums checked by hand: role `Time` cells 90+182+72+120+24 s = 8m08s = active; 8m08s + 2m00s + 46s = 10m54s; old lines: `dev 01` 1m00s + 2m00s + 30s = 3m30s, total 10m08s; running state 3m40s + 0s + 30s = 4m10s; token totals (Input 186 + 210.4k = 210.6k, Output 40.4k, Cache read 4.4M, Cache write 141.5k+; agy variant 186+, 30.5k+, 2.8M+, 141.5k+).
  - CA1 also: the table of the success mock-up and the two rows of the agy mock-up were rebuilt by a script from the column rules (widest cell, two spaces, right-aligned number columns, no trailing spaces): same bytes as `design.md` lines 88-95 and 196-197. Mock-up is ASCII only (`grep -P '[^\x00-\x7f]'` finds only the dashes in the rule text, not in the mock-ups).
  - CA2 fixed: description ("the code commit(s) of the accepted change ... as `blt-loop close` proves ... (D11)"), D11 and design lines 58-61, 175-181 agree. D11 read against `accepted_on_main`, `closer_lines`, `store_change`, `change_of`, `CODE_EXCLUDE` and the `HEAD0`/`BASE` set-up (`loop/bin/loop:1270-1450`, `1790-1830`): the `Change:` line after the last `Fingerprint:` of `handoff.md`, the audited commit from `Fingerprint: HEAD`, and `.blt` exclusion are as the code does it. The mock-up commit line `5e4a7f5 ..., 4 files, +119 -2` was checked by the last audit with `git show --numstat`.
  - CA3 fixed: description Done when "Rows", D6, D8 and design lines 54-57, 129-132 give one rule; the codex supervisor in the mock-up has effort `high` and the design says why `Cache write` is `n/a` (lines 185-188).
  - CA4 fixed: description, D13 and design line 169-170 count each `## Question`.
  - CA5 fixed: description ("A later run of one role (`session one`) does not widen this window"), D2 (`run=` in `info`, `run` in each line) and D6 (window by `run`). `new_run` (`loop/bin/loop:3064`) writes `started=` for `work` and `one` runs, so each run has its own value.
  - CA6 fixed: description Done when has the step 6 test and the test environment; architecture "Tests" and D15 say the same.
- Changed text read: the description (`blt show B98`), all of `design.md` (rewritten after the last audit), architecture lines 24-38, D2, D5-D8, D11, D13, D15, "Tests", "Affected code", "Steps". Old text of D12 and of the time form taken from the transcript of the last contract audit session (`~/.claude/projects/-config-workspace-Billet/90c48c10-....jsonl`) to see what changed.
- `loop/bin/loop`: `section`, `verdict`, `items`, `tally` (`## Findings` and `## Changes` headings `ID (Pn)`), `contract_audit_count`, `role_contract_audit` (when `contract-audit-prev.md` is kept), `question_pending`, `question_file_taken`, `session_launch`, `session_answer`, `record_session`, `own_agent`, `state_dir`, the closer `result` writing (`3335-3362`), `finish_run`; `loop/roles/closer.md`, `loop/roles/supervisor.md` steps 5-6, `loop/templates/decision.md`, `loop/README.md` lines 200-215.

## Not verified

- No code was run against the rules; the contract has no code yet.
- `ANTIGRAVITY_CONVERSATION_ID` as the agy session ID, Codex files of the older form, and `archived_sessions/` (as in the last audit).
