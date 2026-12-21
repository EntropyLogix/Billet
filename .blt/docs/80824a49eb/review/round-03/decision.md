# Decision: B109, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Keep GitHub SSH on port 443 working

- Change: Accept `lead-1`. Check whether the fork is on the same GitHub
  service. Count GitHub's `ssh.github.com:443` SSH endpoint as the same
  service as `github.com`, not as a different fork host.
- Where: `src/loop/sync/contribute.rs`, `src/loop/remote.rs`, `tests/cli.rs`.
- Done when: An offline test with HTTPS upstream on `github.com` and
  `ssh://git@ssh.github.com:443/CONTRIB/REPO.git` as the fork opens the
  stub pull request, with the GitHub login and the correct fork owner.
  Keep the refusal for a fork on an unrelated host.

### D2 (P1) Check the fork push host before a write

- Change: Accept `lead-2`. Check the effective push URLs of `origin`
  before a hold, lock, cleanup or sync. When a push host is on another
  service, name it in the GitHub-only refusal and give a `Next:` for
  using Git and the upstream host's web page by hand.
- Where: `src/loop/sync/contribute.rs` (remote preflight), `tests/cli.rs`.
- Done when: An offline test with GitHub upstream and fork fetch URLs
  and a separate `gitlab.com` push URL stops in preflight with the host
  and manual `Next:`. It observes no hold, lock, sync or push and no
  repo change. Separate HTTPS and SSH URLs on the same GitHub service
  still work.

## Rejected points

| Point | Reason |
| --- | --- |
| Bracketed IP host advice in `receive` | A rare URL case. Keep it as a proposal, not a change for this round. |

## Decided by the person

No new decision is needed. Both changes follow contract points 1 and 2
and the offline test requirement. The contract text, the Git-only sync
path and both READMEs stay as they are.

## Sources

- `blt show B109`
- `handoff.md`
- `../round-02/decision.md`
- `audit-lead.md` (the only auditor report for this round)
