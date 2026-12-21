# Decision: B109, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Check the contribute fork host before a write

- Change: Accept `lead-1`. Check whether the fork host can supply the pull request head on the upstream GitHub host. Refuse a fork on the wrong host before lock, hold or cleanup, name that host, and give a `Next:` for using Git and the upstream host's web page. Keep the login advice for a host that could serve both as GitHub Enterprise.
- Where: `src/loop/sync/contribute.rs` (remote preflight), `tests/cli.rs`.
- Done when: An offline test with `github.com` as upstream and a different unknown fork host with no `gh` login gives the host refusal and manual `Next:` before remote Git work, and leaves the hold, lock and prunable worktree record as they were. The same-host GitHub and Enterprise tests still pass.

### D2 (P2) Give receive host advice before repo path advice when there is no login

- Change: Accept `lead-2`. For a recognized host with no login, give both cases in the contract and a manual `Next:` even if the URL cannot name a GitHub repo. Keep the existing path checks for a host that can go on and the GitLab refusal without `gh`.
- Where: `src/loop/receive/list.rs`, `src/loop/receive/preflight.rs`, `tests/cli.rs`.
- Done when: Offline tests with `gh` present and no login check the host message, `Next:` and unchanged state for both receive forms with an unknown host's subgroup URL, HTTP URL and SSH URL without a user. The positive GitHub cases and the known-host refusal still pass.

### D3 (P2) Test for a number hold during the failed receive login check

- Change: Accept `lead-3`. Observe the hold while `gh` checks login on a GitHub-shaped URL at an unknown host, not only after `receive N` returns.
- Where: `tests/cli.rs` (numbered receive with no login).
- Done when: The offline test passes as written and fails when the number hold is moved to just before the `gh` checks.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three lead findings need a change. |

## Decided by the person

None in this round. The work stays within contract changes 1 and 2 and the offline test requirement. No contract point or scope changed. Keep the Git-only path in change 3 and the README text in change 4.

## Sources

- `blt show B109`
- `handoff.md`
- `../round-01/decision.md`
- `audit-lead.md` (lead report only; no other auditor reports for this round)
