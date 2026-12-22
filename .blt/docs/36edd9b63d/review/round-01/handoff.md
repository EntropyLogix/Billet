Worktree: /config/workspace/Billet-b254
Branch: b254-find-why-codex-accounts-get-logged-out-during-loop-runs

# B254 investigation

## Result

The repeatable failure is a shared Codex authentication state changing to logged out while the long-lived app-server daemon and other Codex clients are active. The logs support a concurrent auth-state or refresh race. They do not identify the writer of the bad state or contain a server response that proves a one-use refresh token failure, so that part remains unproven.

## Timeline

All times below are UTC. The source is `/config/.codex/logs_2.sqlite`, table `logs`, queried by timestamp and the printed target, file, and line.

- 2026-12-21 06:33:06. The daemon process `pid:76899` recorded `reasons={AccountLoggedOut}` in `codex_core::session::mcp_refresh`, `core/src/session/mcp_refresh.rs:94`. A login callback arrived at 06:33:58, the OAuth exchange succeeded at 06:33:59, and `Reloaded auth, changed: true auth_changed_for_refresh=true` was recorded at 06:34:02 by a new login process.
- 2026-12-21 17:57:32. The blt-loop session file `/config/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/08/info` says B247 gate session 08 started with agent `pi`. From 17:57:53 to 17:57:56 process `pid:1642373` logged many auth-manager reloads with `changed: false`. At 17:58:09 the daemon recorded `AuthChangeNotification` followed by `AccountLoggedOut`. A login process began at 17:58:12. Its callback and successful exchange were at 18:00:48, followed by `changed: true` at 18:00:52. A second successful callback and auth change occurred at 18:02:33 and 18:02:37.
- 2026-12-21 21:41:32. `/config/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/16/info` says B247 gate session 16 ended, while `sessions/17/info` says B247 lead session 17 started at the same second. The daemon then recorded `AuthChangeNotification` at 21:41:57 and `AccountLoggedOut` at 21:41:58. A new login callback arrived at 21:42:18, the exchange succeeded at 21:42:19, and auth changed at 21:42:22.
- 2026-12-22 05:01:55. `/config/.local/state/blt-loop/fc14cbbffd74533b/29090b7b2b/sessions/06/info` says B251 lead session 06 started. At 05:02:09 two daemon threads recorded `AuthChangeNotification`. At 05:02:10 both recorded `AccountLoggedOut`. No OAuth exchange appears in the database from 05:01:00 through 05:10:00.
- `/config/.codex/auth.json` currently has mode 0600 and its file birth, modify, and change times are 2026-12-22 05:31:43 UTC. The file shape was inspected by key names and value types only. No token value was printed or copied.

## Evidence for the cause

- The same daemon process `pid:76899` handled the logout notifications at 06:33:06, 17:58:09, 21:41:58, and 05:02:10. At 05:02:10 two daemon threads observed the same logout transition at once. This points to shared auth state rather than one isolated role process.
- Near the 17:58 event, the database contains an auth-reading process, the daemon, and a separate login process. Near 21:42 it contains an existing Codex process, the daemon, and a new login process. The process UUIDs are in the same database rows as the events. The daemon was started on 2026-12-17 23:59:00 UTC and remains the process recorded in `/config/.codex/app-server-daemon/daemon.pid`.
- The daemon command shown by `ps` includes `--managed-daemon` and `-c features.mcp_oauth_refresh_coordination=false`. This is a relevant configuration fact, but the available logs do not prove that this MCP-specific flag controls ChatGPT account refreshes.
- `src/loop/session/process.rs` constructs every Codex role as `codex exec --json ... --approve-for-me` and adds workspace directories. It does not set a per-session `CODEX_HOME`, isolate `auth.json`, or serialize Codex processes. The loop can therefore start multiple Codex clients against the same global auth state.
- The three later logout events are correlated with blt-loop session starts or role turnover, but the Codex process that changed `auth.json` is not identified in the available logs. Correlation is not proof that the loop wrote the bad state.

## Ruled out or not verified

- No `status=401`, `status_code=401`, `status=403`, `invalid_grant`, or explicit refresh-token failure was found in the investigated windows. The one-use refresh-token explanation is plausible but not proven.
- The logs do not show a five-hour limit as the cause. Rate-limit polling continues after re-login, and there is no logout reason naming a usage limit.
- `auth.json` content was not used as evidence beyond safe metadata. Token values and account identifiers were not printed, copied, or placed in this report.
- No code or tests were changed in B254. A code regression test is not applicable because this issue is an evidence report.

## Actions

Immediate workaround is to avoid concurrent Codex clients and concurrent Codex-backed loop roles. Close stale Codex TUI clients before starting a new loop run, and reauthenticate once if the daemon reports `AccountLoggedOut`.

The proposed B256 asks blt-loop to serialize Codex-backed sessions or give each session an isolated auth home, and to record non-secret auth transition diagnostics. It was added with `blt add --proposed` and noted on B254.

Disputed: none.

Fingerprint: HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff e69de29bb2d1 untracked e69de29bb2d1
