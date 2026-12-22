# Audit: B254, round 03 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff at HEAD `95e8048d5c80c0a50033e32cf401b3eaffe9fca5`. The diff against the handoff base is empty. The issue contract asks for an evidence report and no code change.

## Reports used

I used the round 02 lead report and the round 03 handoff. `blt-loop status B254` showed no other auditor report in progress, so no report was waiting.

## Findings

None.

## Previous decision checks

- **D1 (P2), TUI account-change evidence.** Done. The handoff names connection 159, its `initialize` at 07:33:05 and `account/logout` at 07:33:07, leaves the sender process unknown, places `codex-tui` in the request 7 rows, lists the four login callbacks and states that none follows 05:02:10 or 07:33:07. Read-only SQLite queries retain the connection 159 TUI rows and the five `AccountLoggedOut` events. The direct request row is subject to log retention, as the handoff says for older request rows.
- **D2 (P3), last credits failure for each logout.** Done. A read-only scan of the 659 session records found 81 Codex sessions and 47 exact `turn.failed` events. All 47 contain `Your workspace is out of credits`. The latest failures before the five logout events are B229 session 02 at 2026-12-20 21:21:25, B247 session 04 at 17:19:24, B247 session 14 at 21:12:43, and B249 session 11 at 02:43:04 for both 05:02:10 and 07:33:07.
- **D3 (P3), `~/.codex/log/` source.** Done. `codex-login.log` is readable and contains only the 2026-12-13 browser login. No entry is near the five events.
- **D4 (P3), B256 title.** Done by the person’s decision. `blt show B256` reports status `closed` and the history records the proposal as rejected. Its body says that B254 supports no blt-loop code change.

## Verified claims

- **Files.** Checked by a read-only probe. The loop state has 659 `info` files and 659 `log` files. All `info` files are non-empty and readable. One empty log belongs to unrelated B105 Claude work, not B254 or a Codex session, so it is not evidence for this issue. The B254 records all have an `ended` field. The report names every source required by the contract, including `logs_2.sqlite`, `~/.codex/log/`, `auth.json` metadata and loop session files.
- **A tool or command failing in the middle.** Checked by the session probe. Each B254 session record has both its start and end, and the five event windows have the expected session records. No partial B254 record changes the report’s result. No code or command is changed by this issue.
- **Parallel work.** Checked by the session probe and worktree status. Eighteen Codex-session overlap pairs were found, yet no Codex session was active at any of the five logout times. The worktree is clean and has no code diff. Other issue registry changes in the main checkout are outside this worktree and do not alter the handoff fingerprint.
- **Repository structure.** Checked with `git submodule status`, a nested `.git` search and recent history inspection. There are no submodules or nested checkouts in the worktree. No rename or long-history behavior is part of this evidence-only contract.
- **System cases.** The current host uses Git 2.43.0 and a Linux file system. The longest inspected loop-state path is 116 characters. Native Windows, a case-insensitive file system and another Git version are not used here because the contract concerns logs from this machine.
- **A run started again or stopped in the middle.** Checked by the session probe. All B254 session records have an end time. The report also marks untried operational actions as untried and does not claim that they were performed.
- **Mutants.** No mutants apply. The contract has no product behavior or code path. Its points concern an evidence report, source attribution, secret exclusion and a conditional proposal. The report was checked directly against those points.

## Contract and scope advice

- Keep the report as an evidence-only investigation. The evidence supports a direct TUI account change at 07:33:07, while the night logout remains unexplained.
- Keep the distinction between `Your workspace is out of credits` failures and account logout. The session scan supports that distinction.
- Keep the operational actions marked as untried until the person explicitly performs them.
- Do not add a blt-loop code change to B254. B256 is already closed as rejected.

The person gave no new answers or contract changes in this round.

## Not verified

- The process that opened connection 159 cannot be identified from the retained rows.
- The exact user action for the first four events is not retained.
- The cause of the night logout between 02:43:04 and 04:53:03 is not recorded.
- A daemon restart or stale-thread recovery was not tried because it changes the running system.

