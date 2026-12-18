# Decision: B196, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Detect pi usage limits in role logs

- Change: Read pi JSON assistant errors (`stopReason: "error"` with `errorMessage`) from the role log and classify an `errorMessage` that is a usage limit as `usage limit`, so the engine prints `usage limit` and takes the next role entry, or waits / reports `no agent left` as for the other agents.
- Where: `src/loop/usage.rs` (`classify_json_event` / `classify_log_line`), `src/loop/engine/driver.rs:808`, `src/loop/session/process.rs:241`.
- Done when: a pi 1.10.0 role with a 429 usage-limit JSON response gives `Step: ... usage limit`, and a role list starts the next entry; a test covers pi JSON usage-limit log lines.

### D2 (P1) Treat pi assistant errors as failed role runs

- Change: Treat a pi assistant error in the role log (`stopReason: "error"`, any `errorMessage`) as a failed role run even though `pi --mode json` exits 0, so the engine does the one retry and stops with `failed` only after the retry fails.
- Where: `src/loop/session/worker.rs:185`, `src/loop/engine/driver.rs:849`, `src/loop/usage.rs`.
- Done when: a pi 1.10.0 role with a 401 or 529 error retries once and then stops with `failed`; `loop_sessions_run_pi` covers the failure with pi's real JSON error output and exit 0.

### D3 (P3) Read the pi sessionDir setting for supervisor tokens

- Change: When `PI_CODING_AGENT_SESSION_DIR` is unset, read pi's `sessionDir` from `<agent dir>/settings.json` (relative to the root as pi resolves it) before the default `<agent dir>/sessions`, so `blt-loop report` finds the supervisor session file. If the setting is not supported, state in `loop/README.md` that only the environment variable and the default path are read.
- Where: `src/loop/report/transcript.rs:107`.
- Done when: `blt-loop report` shows the supervisor pi tokens from a session file in the configured `sessionDir`, and a test covers it.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No contract text changed. The person asked for the audit; no finding was rejected.

## Sources

- `.blt/docs/9c9ae30b98/review/round-01/handoff.md`
- `.blt/docs/9c9ae30b98/review/round-01/audit-lead.md`
- No other auditor reports.
