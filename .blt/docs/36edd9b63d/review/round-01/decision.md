# Decision: B254, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Replace the cause (lead-1)

- Change: state that the evidence supports a logout on purpose from the Codex TUI (`account/logout`) to change accounts. Mark 2026-12-22 07:33:07 as direct evidence, and the four earlier events as the same pattern without the request row. Move the refresh race to the causes not supported, with the reasons: no Codex loop session ran at any of the five logout times, and overlapping Codex sessions ended well with no logout. Write the person's statement (see "Decided by the person") as a statement, not as log evidence. This cause does not cover the possible night logout in D7.
- Where: the report: result, timeline, evidence.
- Done when: the timeline has five events, each with its TUI start and its log source, and the result does not name a race as the supported cause.

### D2 (P1) Add the credits failures (lead-2)

- Change: add the `Your workspace is out of credits` failures to the timeline, and say that they, not a login error, stopped the Codex roles in the session logs. Correct the point about the limit.
- Where: the report: timeline, causes ruled out.
- Done when: the report gives the number of failed turns by message, with the way to count them, and the last failure before each logout where there is one.

### D3 (P2) Correct the loop link and B256 (lead-3)

- Change: name the agent of each loop session in the timeline, and remove the claim that role changes are correlated with the logouts. Correct the B256 body with `blt update`: remove that reason and the idea of an isolated auth home for each session, and keep only what the evidence supports. The report must not advise copying `auth.json` or tokens. If nothing is left to fix in blt-loop, say so in the B256 body and in the report, so the person can decide on the proposal.
- Where: the report; B256.
- Done when: `pi`, `agy` and `devin` are named for the four sessions, and B256 has no claim that this report denies.

### D4 (P2) Cover the time named in the contract (lead-4)

- Change: add an entry for 2026-12-21 about 20:00 UTC with what the sessions and the log show.
- Where: the report: timeline.
- Done when: the entry points to session files and says if a logout is logged then.

### D5 (P2) Describe the stale daemon login and correct the advice (lead-5)

- Change: add the 401 errors from 07:33:56 to 07:34:06 after the login at 07:33:32. Replace the advice "avoid concurrent Codex roles" with steps for an account change: when to do it (no Codex role running), and what to do about open Codex threads and the daemon. Mark each step that was not tried. Do not restart the daemon or log out to test this without the person's yes.
- Where: the report: timeline, actions.
- Done when: each step has a source or the mark "not tried".

### D6 (P3) Correct two statements (lead-6)

- Change: describe both the new and the resumed Codex start; give the limit of the log for daemon rows without a thread.
- Where: the report: evidence, causes ruled out.
- Done when: both statements agree with `process.rs` and the log.

### D7 (P2) Cover the possible night logout (lead-7)

- Change: add the window from 2026-12-22 02:43:04 to 04:53:03: the last answer from the account, the agents that kept the loops going, and the 531 second gap of the morning TUI. Say that the cause of a logout in this window is not known, and name what would show it next time. For this window, keep a refresh failure as possible, not as proven or ruled out.
- Where: the report: timeline, causes not verified, actions.
- Done when: the window has its sources, and the report gives a check without secrets for the next night (for example `codex login status` and the change time of `auth.json` before and after a run).

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings are accepted. |

## Decided by the person

- The person does not remember using `/logout` at the logged times, but says it is possible, that nobody else used the computer, and assumes it was them.
- The person says that after the night the Codex session was logged out while the loops went on.
- The person remembers that 2026-12-22 04:53 UTC (05:53 local) was the time of a new login. So the account was already logged out then. With the last answer from the account at 02:43:04, the logout was between 02:43:04 and 04:53:03, when no Codex loop session ran. For D7, treat this logout as real (person's statement), with the cause not known.
- The person rules out copying the Codex login token or `auth.json`: it can break the login, and the person recalls that it can get the account banned (not checked).
- No contract point changes.

## Sources

- `audit-lead.md` (lead). There are no other auditor reports.
