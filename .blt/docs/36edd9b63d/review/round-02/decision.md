# Decision: B254, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Correct the link from the TUI to the logouts (lead-1)

- Change:
  - For 2026-12-22 07:33:07, name connection 159, its `initialize` at 07:33:05 and its `account/logout` at 07:33:07. Do not say that `pid:3071146` sent it; say that the process is not known.
  - Say that the client name `codex-tui` is in the rows of request 7 on connection 159, not in the row at `message_processor.rs:734`.
  - Add the login callbacks at 06:33:58, 18:00:48, 18:02:33 and 21:42:18 (`login/src/server.rs:463`). Say that no login row follows 05:02:10 or 07:33:07.
  - Mark the login at 07:33:32 as inferred from the `auth.json` time.
- Where: the report: result, timeline, evidence, stale daemon.
- Done when: each of the five events says if a login row follows, and no process is named as the sender of the direct logout.

### D2 (P3) Give one last credits failure for each logout (lead-2)

- Change: list the five pairs: 06:33:06 with 2026-12-20 21:21:25 (B229 session 02); 17:58:09 with 17:19:24; 21:41:58 with 21:12:43; 05:02:10 with 02:43:04; 07:33:07 with 02:43:04.
- Where: the report: timeline.
- Done when: the five pairs agree with the `info` files.

### D3 (P3) Report the `~/.codex/log/` source (lead-3)

- Change: say that `codex-login.log` was read, and that it has only a login on 2026-12-13.
- Where: the report: checks run.
- Done when: every source named in the contract is in the report.

### D4 (P3) Correct the B256 title (lead-4)

- Change: use `blt update B256 --title` so that the title does not ask for serialized Codex sessions. If the person rejects the proposal first, this item is done.
- Where: B256.
- Done when: the title agrees with the body, or B256 is closed.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings are accepted. |

## Decided by the person

- Nothing new in this round. No contract point changes.

## Sources

- `audit-lead.md` (lead). There are no other auditor reports.
