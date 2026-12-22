# Decision: B254, round 03

## Verdict

accepted

## Changes checked

### D1 (P2), correct the TUI account-change evidence

- **Exact change.** The report identifies connection 159, its `initialize` at 07:33:05 and `account/logout` at 07:33:07. It does not name a sender process. It places `codex-tui` in request 7 rows, lists callbacks at 06:33:58, 18:00:48, 18:02:33 and 21:42:18, states that no callback follows 05:02:10 or 07:33:07 and marks the 07:33:32 `auth.json` login as inferred.
- **Place.** Round 03 handoff result, timeline, evidence, and stale-daemon sections.
- **Proof.** Read-only SQLite queries and the report source match the connection, event, callback and inference statements. The current retained database still has the connection 159 TUI rows and all five `AccountLoggedOut` events.

### D2 (P3), give one last credits failure for each logout

- **Exact change.** The timeline lists the five failure pairs, including B229 session 02 at 2026-12-20 21:21:25, B247 session 04 at 17:19:24, B247 session 14 at 21:12:43 and B249 session 11 at 02:43:04 for both later events.
- **Place.** Round 03 handoff timeline and credits paragraph.
- **Proof.** A read-only scan of session `info` and `log` files found 81 Codex sessions and 47 credit failures. Taking the latest ended failure before each event yields the five listed pairs.

### D3 (P3), report the `~/.codex/log/` source

- **Exact change.** The checks section says that `codex-login.log` was read and contains one browser login on 2026-12-13 with no entry near the logout events.
- **Place.** Round 03 handoff checks section.
- **Proof.** A read-only inspection found four lines, all dated 2026-12-13.

### D4 (P3), correct the B256 title

- **Exact change.** No title edit was needed because the person closed B256 as rejected. Its current body records that B254 supports no blt-loop code change.
- **Place.** B256 registry record.
- **Proof.** `blt show B256` reports `status: closed` and the rejection in history.

## Contract points changed by the person’s decision

No contract point changed in round 03. D1, D2 and D3 changed report evidence details. D4 was resolved by rejecting and closing B256. The B254 contract remains unchanged.

## Rejected points

None. No new finding requires rework.

## Sources

- `audit-lead.md` for this round.
- `handoff.md` for this round.
- `audit-lead.md` and `decision.md` from round 02.
- Read-only probes of `~/.codex/logs_2.sqlite`, `~/.codex/log/`, `~/.local/state/blt-loop/*/*/sessions/*/{info,log}`, `auth.json` metadata and `src/loop/session/process.rs`.

