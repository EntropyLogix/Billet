# Audit: B254, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5). The diff against `main` is empty, as the contract asks.

All times are UTC. "Log" is `~/.codex/logs_2.sqlite`, table `logs`, opened read-only. "Sessions" are `~/.local/state/blt-loop/*/*/sessions/*/{info,log}`.

## Findings

### lead-1 (P2) The evidence for the TUI account change is linked wrongly and is not complete

- Kind: normal use
- Where: `handoff.md`, "Result", "Timeline" (entry 07:08:14 to 07:33:08), "Evidence for the cause"
- Problem: one case group, the link from a TUI to a logout:
  - The report puts the direct logout under TUI `pid:3071146`, started at 07:08:14. The log does not show that link. The request came on connection 159, which sent `initialize` at 07:33:05, 2 seconds before `account/logout`. The report does not name this connection start.
  - The report says "the same rows" name `codex-tui`. The row at `message_processor.rs:734` has only the connection and request numbers. The client name is in other rows with connection 159 and request 7 (for example `login/src/auth/manager.rs:3401`).
  - The report calls the cause an account change, but leaves out the logins after the logouts: callbacks at 06:33:58, 18:00:48, 18:02:33 and 21:42:18 (`login/src/server.rs:463`). There is no login row after 05:02:10 or 07:33:07, and the report does not say so. It calls the `auth.json` write at 07:33:32 a login, but only the file time supports that.
- Reproduce: query the log for file `message_processor.rs`, line 734, `ConnectionId(159)`; for `account/logout`; and for `login/src/server.rs` line 463.
- Expected: the direct event names connection 159 and its start time, and does not claim a process the log does not show. Each event says if a login row follows. What is inferred is marked as inferred.

### lead-2 (P3) The last credits failure before each logout is not exact

- Kind: normal use
- Where: `handoff.md`, "Timeline", paragraph after the entries
- Problem: four logouts are matched "respectively" to three times. For 06:33:06 the report says there is no immediately preceding failure, but gives no time. The last one is B229 session 02, ended 2026-12-20 21:21:25. For both 05:02:10 and 07:33:07 it is 02:43:04.
- Reproduce: for each logout, take the latest `ended=` of `agent=codex` sessions with `turn.failed` in `log`.
- Expected: one failure time for each of the five logouts.

### lead-3 (P3) One source named in the contract is not reported

- Kind: normal use
- Where: `handoff.md`, "Checks run"
- Problem: the contract names `~/.codex/log/`. The report does not say what is there. It has one file, `codex-login.log`, with one browser login on 2026-12-13 and nothing near the logouts.
- Reproduce: list the directory and read the times in the file.
- Expected: the report says that this source was read and has no evidence for these events.

### lead-4 (P3) The B256 title still asks for the change that its body denies

- Kind: normal use
- Where: B256 title
- Problem: the title is "Serialize Codex-backed loop sessions". The body says that B254 supports no blt-loop code change.
- Reproduce: `blt show B256`.
- Expected: the title agrees with the body.

## Verified claims

Previous decision:

- D1: the race is not the named cause, and the five events have their log sources. Partly done: see lead-1.
- D2: 81 Codex sessions and 47 `turn.failed` events, all on credits: confirmed by a count (31 "Add credits", 16 "Ask your workspace owner"). The last failures: see lead-2.
- D3: `pi`, `pi`, `agy` and `devin` are named for the four sessions: confirmed in `info`. The B256 body is corrected. Its title: see lead-4.
- D4: the entry for about 20:00 agrees with the two sessions. No `AccountLoggedOut` row is near that time.
- D5: ten rows with HTTP 401 from 07:33:56 to 07:34:06 on thread `01a29ca9-c52b`, and no daemon auth reload after 07:33:08: confirmed. Each action has the mark "Not tried".
- D6: the new and the resumed start agree with `src/loop/session/process.rs`. The log limit is given.
- D7: the window, the agents in it, the 531 second gap and the next check are there. The times agree with the sessions.

Other points:

- No Codex loop session ran at any of the five logout times, and 18 pairs of Codex sessions overlapped: confirmed by a probe.
- Daemon flags: confirmed with `ps`. `auth.json` mode 0600, changed at 07:33:32: confirmed with `stat`.
- No secret in the report: checked by reading it and by a search for long strings and email addresses. Only the branch name matched.
- Mutants: none. The contract has no point about product behavior. Tests and gates were not run, because the diff is empty.

## Not verified

- Which process opened connection 159. A row with both the process and the connection number would confirm it.
- That a person typed `/logout` for the first four events. Their request rows are gone.
- Why the account was logged out between 02:43:04 and 04:53:03 on 2026-12-22. The log has no row that shows it.
- Whether a daemon restart clears the stale login. It was not tried, because it changes the person's running system.
