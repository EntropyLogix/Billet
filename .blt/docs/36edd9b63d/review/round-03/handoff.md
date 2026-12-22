# Handoff: B254, round 03

## Result

The evidence supports an account change through the Codex TUI for the direct event at 2026-12-22 07:33:07. Connection 159 sent `initialize` at 07:33:05 and `account/logout` at 07:33:07. The client name `codex-tui` is in the request 7 rows in `login/src/auth/manager.rs`. The process that opened connection 159 is not known. Four earlier `AccountLoggedOut` events have TUI startup rows near them, but their request rows are not retained. The evidence does not support a refresh race caused by blt-loop. The person’s statement makes a separate night logout real, but its cause is unknown.

B254 changes no code. B256 was updated with `blt update` to remove the unsupported loop-correlation and isolated-auth-home proposal. It now records that B254 found no blt-loop code change supported by the evidence.

## Timeline

All times are UTC. The Codex database is `~/.codex/logs_2.sqlite`. Session paths are under `~/.local/state/blt-loop`.

- **2026-12-21 06:32:56 to 06:33:06.** TUI process `pid:3643351` started at `codex_tui::app::startup`, `tui/src/app/startup.rs:674`. The long-lived daemon `pid:76899` logged `reasons={AccountLoggedOut}` at 06:33:06 in `core/src/session/mcp_refresh.rs:94`. The last earlier credits failure was B229 session 02 at 2026-12-20 21:21:25. No `account/logout` request row is retained for this event. A login callback follows at 06:33:58 in `login/src/server.rs:463`.
- **2026-12-21 17:57:37 to 17:58:09.** TUI process `pid:1642373` started at `tui/src/app/startup.rs:674`. The daemon logged `AccountLoggedOut` at `core/src/session/mcp_refresh.rs:94`. The last earlier credits failure was B247 session 04, agent `codex`, which ended at 17:19:24 with `turn.failed` and `Your workspace is out of credits`. The loop session near the logout was B247 session 08, agent `pi`, from its `info` file. No request row is retained for this event. Login callbacks follow at 18:00:48 and 18:02:33 in `login/src/server.rs:463`.
- **2026-12-21 21:41:32 to 21:41:58.** TUI process `pid:2165617` started at `tui/src/app/startup.rs:674`. B247 session 16, agent `pi`, ended at 21:41:32 and B247 session 17, agent `agy`, started then. The daemon logged `AccountLoggedOut` at `core/src/session/mcp_refresh.rs:94`. The last earlier credits failure was B247 session 14, agent `codex`, ending at 21:12:43. No request row is retained for this event. A login callback follows at 21:42:18 in `login/src/server.rs:463`.
- **2026-12-22 02:43:04 to 04:53:03.** B249 session 11, agent `codex`, ended at 02:43:04 with `turn.failed` and `Your workspace is out of credits`. The person reports that the account was already logged out and that a new login happened at 04:53:03. No Codex loop session ran between those times. This logout is real by the person’s statement, but its cause is unknown.
- **2026-12-22 04:53:03 to 05:01:54.** TUI process `pid:271522` has its first retained row at 04:53:03 in `http-client/src/client.rs:189`, then its TUI startup row at 05:01:54 in `tui/src/app/startup.rs:674`. The gap is 531 seconds. It may be a login screen, but the log has no login row proving that.
- **2026-12-22 05:01:54 to 05:02:10.** TUI process `pid:271522` started at `tui/src/app/startup.rs:674`. B251 session 05, agent `pi`, was active before B251 session 06, agent `devin`, started at 05:01:55. The daemon logged `AccountLoggedOut` on two threads at `core/src/session/mcp_refresh.rs:94`. The last earlier credits failure was B249 session 11, agent `codex`, ending at 02:43:04. No request row is retained for this event, and no login callback follows it.
- **2026-12-22 07:33:05 to 07:33:08.** Connection 159 sent `initialize` at 07:33:05 and `account/logout` with request 7 at 07:33:07, both at `app-server/src/message_processor.rs:734`. The process that opened connection 159 is not known. `app_server.client_name="codex-tui"` appears in the rows for request 7 in `login/src/auth/manager.rs`, not in the `message_processor.rs:734` row. `AccountLoggedOut` followed at 07:33:08 in `core/src/session/mcp_refresh.rs:94` for three threads. No login callback follows this event in the event window. The `~/.codex/auth.json` mtime at 07:33:32 is only an inferred login.
- **2026-12-21 about 20:00.** B249 session 01, agent `codex`, ran from 19:13:57 to 19:34:07 and ended normally. B247 session 11, agent `codex`, started at 20:34:41 and failed at 20:37:07 with `Your workspace is out of credits`. The session `info` files and logs show no logout line near 20:00.

The session scan found 81 Codex loop sessions and 47 exact `{"type":"turn.failed"}` events. Every one carries `Your workspace is out of credits` in the sibling `log`. These failures explain why some roles stopped. They are separate from account logout. The last credits failures before the five logout events were 2026-12-20 21:21:25 for 06:33:06, 17:19:24 for 17:58:09, 21:12:43 for 21:41:58, 02:43:04 for 05:02:10, and 02:43:04 for 07:33:07. These times come from the matching session `info` and `log` files.

During the night window, loop work continued with other agents. The session `info` files show B249 `agy` from 02:43:04 to 02:54:55, B249 `devin` to 03:17:03, B247 `agy` to 04:54:36, B251 `pi` to 05:01:55 and B251 `devin` to 05:13:04. This explains why the possible night logout did not stop the loops.

## Evidence for the cause

- The direct 07:33:07 request is an `account/logout` JSON-RPC request on connection 159, recorded by the daemon at `app-server/src/message_processor.rs:734`. Its `initialize` was at 07:33:05. The client name `codex-tui` appears in the request 7 rows in `login/src/auth/manager.rs`, not in the `message_processor.rs:734` row. The process that opened connection 159 is not known. The account state changed immediately after it.
- The four earlier events have TUI startup rows 10, 32, 26 and 16 seconds before the daemon’s `AccountLoggedOut` rows. Login callbacks follow the first three at 06:33:58, 18:00:48, 18:02:33 and 21:42:18 as recorded at `login/src/server.rs:463`. No login callback follows 05:02:10 or 07:33:07 in the event window. Their request rows are not retained, so the exact user action is not proven for those four. The person says nobody else used the computer and assumes the account change was theirs.
- All five logout events were recorded by daemon `pid:76899`. Codex loop sessions did not run at the five event times. Codex loop sessions did overlap in 18 observed pairs, including B240 and B239 from 06:43 to 06:52, and those sessions ended without a logout. This does not support a loop-session concurrency cause.
- `src/loop/session/process.rs:155-214` starts a new Codex role as `exec --json ... --approve-for-me`. A resumed role uses `exec resume ...` and configuration options at the same source location. The code does not set `CODEX_HOME`. This describes the process paths, but the logs do not show either path causing a logout.
- The daemon command from `ps` has `--managed-daemon` and `-c features.mcp_oauth_refresh_coordination=false`. The available evidence does not establish that this MCP-specific setting controls ChatGPT account refresh.

## Stale daemon after the direct logout

`~/.codex/auth.json` has mode 0600 and was modified at 2026-12-22 07:33:32 UTC. That file time is consistent with a login, but no login callback row follows the 07:33:07 event in the event window, so the login is inferred. A turn sent on open thread `01a29ca9-c52b-7402-bf3d-4819ea7269a4` then received repeated HTTP 401 responses from 07:33:56 through 07:34:06 at `core/src/responses_retry.rs:268`. There is no daemon `Reloaded auth` row after the logout in the queried window. This shows that the inferred login did not repair that existing daemon thread immediately.

The log keeps no daemon rows with a null `thread_id` before 07:22, so the absence of an `account/logout` request or refresh error for the first four events is limited by the retained log shape.

## Causes not supported or not verified

- A one-use refresh-token race is not supported for the five listed logout events. No Codex loop session ran at those event times, overlapping Codex sessions completed without logout, and no `invalid_grant` or explicit refresh failure appears in the available rows. The missing threadless daemon rows before 07:22 limit this conclusion for the first four events.
- A five-hour usage limit is not a logout cause in this evidence. The 47 loop failures say `Your workspace is out of credits`, and there is no logout reason naming a time limit.
- The night logout between the last answer at 02:43:04 and the person’s login at 04:53:03 has no logged request or refresh error. A refresh failure remains possible in that window. The delayed TUI startup is only a clue.
- `auth.json` content was not used. No token, account identifier or copied auth file is in this report.

## Actions

- **Not tried.** Before changing accounts, stop starting Codex-backed loop roles and wait for active Codex roles to finish.
- **Not tried.** Close open Codex TUI threads before the account change. The direct event shows that a TUI logout changes the shared daemon state.
- **Not tried and requires the person’s yes.** Change accounts while no Codex role is running, then open a fresh TUI thread. Do not copy `auth.json` or any token.
- **Not tried and requires the person’s yes.** Decide whether to restart the managed daemon or close and reopen stale threads after the login. The 401 rows show that an existing daemon thread can keep the logged-out state. No daemon restart or logout test was performed.
- **Not tried.** For the next night run, record `codex login status` and the UTC change time of `~/.codex/auth.json` immediately before and after the loop run. Correlate those times with `AccountLoggedOut`, `account/logout`, `invalid_grant` and 401 rows without printing file contents.

B256 no longer has a supported B254 reason. There is no blt-loop code change to make from this investigation. A person can keep B256 only as a separate design or diagnostics proposal.

## Contract notes

None.

## Checks run

- Read-only SQLite queries against `~/.codex/logs_2.sqlite` for `AccountLoggedOut`, `account/logout`, TUI startup, 401 and auth-manager rows.
- Read-only scan of `~/.local/state/blt-loop/*/*/sessions/*/{info,log}` for agent names, session times and exact `turn.failed` events.
- Read-only inspection of `src/loop/session/process.rs:155-214`, `ps` output and `stat` metadata for `~/.codex/auth.json`.
- Read-only inspection of `~/.codex/log/codex-login.log`. It contains one browser login on 2026-12-13 and no entry near the listed logout events.
- No code or tests changed. Project gates are not applicable to this evidence-only issue.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b254
Branch: b254-find-why-codex-accounts-get-logged-out-during-loop-runs
Fingerprint: HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff e69de29bb2d1 untracked e69de29bb2d1
Change: e69de29bb2d1d6434b8b29ae775ad8c2e48c5391
Change base: 95e8048d5c80c0a50033e32cf401b3eaffe9fca5
Change tree: 37e434982e0c3de053c5adb11dad7a729606f234
