# Audit: B254, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5). No code change: the diff against `main` is empty, as the contract asks.

All times are UTC. "Log" is `~/.codex/logs_2.sqlite`, table `logs`, opened read-only. "Sessions" are `~/.local/state/blt-loop/*/*/sessions/*/{info,log}`.

## Findings

### lead-1 (P1) The reported cause does not agree with the evidence

- Kind: normal use
- Where: `handoff.md`, "Result", "Evidence for the cause", "Actions"
- Problem: the report says the logs support a concurrent auth-state or refresh race. The evidence points to a logout on purpose from the Codex TUI (`/logout`), used to change accounts after the credits ran out:
  - Direct, for the event at 2026-12-22 07:33:07 (after the handoff was submitted): the daemon logged `app-server request: account/logout connection_id=ConnectionId(159)` (`message_processor.rs:734`), with `client_name="codex-tui"`. `AccountLoggedOut` followed at 07:33:08 on three threads.
  - Same pattern for the four events in the report: a Codex TUI starts (`tui/src/app/startup.rs:674`) a short time before the logout: 06:32:56 before 06:33:06; 17:57:37 before 17:58:09; 21:41:32 before 21:41:58; 05:01:54 before 05:02:10 (see lead-7: this one is not clear). In the first three, a new Codex process logs 2 to 3 seconds after the logout (pids 3643827, 1645903, 2170226) and gets a browser login.
  - `~/.codex/slash_command_usage.json` holds `logout` six times. It has no times, so it only supports the other evidence.
  - No Codex loop session was running at any of the five logout times. The nearest earlier ones ended at 05:48:48, 17:19:24, 21:12:43, 02:43:04 and 06:07:48.
  - Codex loop sessions did overlap (18 pairs), for example B240 and B239 on 2026-12-21 06:43 to 06:52. Both ended with exit 0, with no logout.
- Reproduce: query the log for `feedback_log_body like '%account/logout%'` and for target `codex_tui::app::startup`; compare `started=` and `ended=` of sessions with `agent=codex` to the logout times.
- Expected: the report names the cause the evidence supports, says which events have direct evidence and which have only the same pattern, and puts the refresh race under the causes ruled out or not supported, with the reason.

### lead-2 (P1) The report misses why the Codex roles failed

- Kind: normal use
- Where: `handoff.md`, "Ruled out or not verified", second point; "Timeline"
- Problem: the contract says the next Codex role cannot start. All 47 `turn.failed` events in the logs of the 81 Codex loop sessions kept on this machine say `Your workspace is out of credits`. None names login or auth. The report says a limit is not the cause and does not show these failures. The credits failure comes before three of the logouts: 17:19:24 before 17:58:09, 21:12:43 before 21:41:58, 02:43:04 before 05:02:10.
- Reproduce: count `turn.failed` messages in `log` of sessions with `agent=codex`.
- Expected: the timeline has these failures, and the report separates "a role failed because credits ran out" from "the account was logged out".

### lead-3 (P2) Loop sessions named as correlated did not use Codex

- Kind: normal use
- Where: `handoff.md`, "Timeline" and "Evidence for the cause", last point; B256 body
- Problem: the report links three logouts to loop sessions. Their `info` files name other agents: B247 session 08 `pi`, session 16 `pi`, session 17 `agy`, B251 session 06 `devin`. The report gives the agent only for session 08. Proposal B256 uses this link as its reason.
- Reproduce: `grep ^agent=` in the four `info` files.
- Expected: the report names the agent of each session and does not use these sessions as evidence against blt-loop. B256 is corrected to match.

### lead-4 (P2) The logout named in the contract is not covered

- Kind: normal use
- Where: `handoff.md`, "Timeline"
- Problem: the contract names a logout on 2026-12-21 about 20:00 UTC. The report has no entry for it and does not say so. The sessions show working Codex near that time: B249 dev ran from 19:13:57 to 19:34:07 with exit 0; B247 dev started at 20:34:41 and failed at 20:37:07 on credits, not login.
- Reproduce: read the two `info` and `log` files (`3cd2692f78/sessions/01`, `97838e214c/sessions/11`).
- Expected: an entry for this time that says what the logs show and which logged event is the likely match, or that no log line shows a logout then.

### lead-5 (P2) The report misses that the daemon keeps the logged-out state after a new login

- Kind: normal use
- Where: `handoff.md`, "Actions"
- Problem: `auth.json` was written at 2026-12-22 07:33:32. A turn sent to the daemon at 07:33:56 on an open thread (`01a29ca9-c52b`) still got HTTP 401 many times until 07:34:06 (`responses_retry.rs:268`). The log has no daemon `Reloaded auth` row after 07:33:07. So a login in another process did not repair that daemon thread. This is a second way to see "logged out", and the workaround in the report does not name it.
- Reproduce: query the log for `401` from 07:33:56 to 07:34:07 and for target `codex_login::auth::manager` after 07:33:00.
- Expected: the report describes this event and gives the person a safe order of steps for an account change. A step that was not tried is marked as not tried.

### lead-6 (P3) Two statements are not exact

- Kind: normal use
- Where: `handoff.md`, "Evidence for the cause" and "Ruled out or not verified"
- Problem: (a) "every Codex role as `codex exec --json ... --approve-for-me`" is wrong for a resumed session: `src/loop/session/process.rs` then uses `exec resume` and `-c` options, without `--approve-for-me`. (b) The absence of refresh errors is given without its limit: the log keeps no daemon rows without a thread from before 2026-12-22 07:22, so an `account/logout` request or a refresh error there would not be visible for the first four events.
- Reproduce: read the `"codex"` arm in `process.rs`; count daemon rows with `thread_id is null` before 07:22 (0).
- Expected: both statements corrected.

### lead-7 (P2) A possible logout in the night is not covered

- Kind: normal use
- Where: `handoff.md`, "Timeline", entry 2026-12-22 05:01:55
- Problem: the person says the Codex account was already logged out in the morning, while the loops went on. The report looks only at the event at 05:02:10. The logs show:
  - The account still answered at 02:43:04: B249 dev session 11 got the credits error, not a login error. No Codex loop session ran from then until 05:13:04.
  - The loops went on with other agents: from 02:43:04 to 05:13:04 all roles ran on `agy`, `devin` or `pi`. So a logout in this time would not stop them.
  - The morning TUI (pid 271522) has its first log row at 04:53:03, but its start screen (`startup.rs:674`) only at 05:01:54, 531 seconds later. Processes that waited for a login also have a long gap here (27, 60 and 165 seconds). But pid 271522 has no login row, and two other TUIs have gaps of 31 and 54 seconds with no login row. So this can be a login screen, but it is not proof.
- Reproduce: read `info` of the sessions from 02:43 to 05:13; compare the first log row and the `startup.rs:674` row for each TUI process.
- Expected: the report has this time window, says what is known and not known, and does not explain a night logout with `/logout` without evidence.

## Verified claims

- The four `AccountLoggedOut` events, their times, the daemon pid 76899, and the two threads at 05:02:10: confirmed in the log.
- Login callbacks and exchanges at 06:33:58, 18:00:48, 18:02:33 and 21:42:18: confirmed (`login/src/server.rs:463`, `:856`).
- Session start and end times for B247 sessions 08, 16, 17 and B251 session 06: confirmed.
- Daemon flags `--managed-daemon` and `features.mcp_oauth_refresh_coordination=false`: confirmed with `ps`.
- blt-loop sets no `CODEX_HOME` for a role: confirmed in `src/loop/session/process.rs`.
- No `invalid_grant`, `status=403` or refresh failure text in the log: confirmed, with the limit in lead-6.
- No secret in the report: checked by reading it and by a search for long strings and email addresses; only the branch name and the fingerprint match.
- B256 exists and is `proposed`: confirmed.
- Audit cases (files, failing tools, parallel work, repository, system, repeated runs): not used here, because the round changes no code.
- Mutants: none, because the contract has no point about product behavior. Tests and gates were not run, because the diff is empty.

## Not verified

- That the person typed `/logout` for the first four events. The request rows are gone from the log. The person does not remember, but says nobody else used the computer and assumes it was them.
- Why the account was logged out between 02:43:04 and 04:53:03 on 2026-12-22. The person remembers a new login at 04:53 UTC, so the logout is real by the person's statement. No log row shows it. A refresh token failure is possible there: the log has lost the rows that would show it.
- `auth.json` times of 2026-12-22 05:31:43. The file was written again at 07:33:32.
- How the account was logged in again between 05:02:10 and 05:13:04. The log has no login row there, but a Codex role worked from 05:13:04.
- If a daemon restart clears the state in lead-5. It was not tried, because it would change the person's running system.
