# Decision: B109, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep the fork owner with an SSH fetch alias

- Change: Accept `lead-1`. Keep the repo path and fork owner from a
  valid SCP-style Git URL even if its SSH alias is not a DNS name.
  Check the resolved host for the GitHub service.
- Where: `src/loop/remote.rs:1-9,81-97`,
  `src/loop/sync/contribute.rs:32-35,73-96,1563-1570`.
- Done when: An offline test with HTTPS upstream and push URLs and the
  fetch URL `git@github_work:CONTRIB/REPO.git` pushes the branch and
  calls `gh pr create` on `OWNER/REPO` with
  `--head CONTRIB:contribute/...`. Its SSH config maps `github_work`
  to `ssh.github.com:443`.

### D2 (P1) Check the SSH host for the user in the URL

- Change: Accept `lead-2`. Use the SSH user from the remote URL when
  checking which service the configured SSH transport reaches.
- Where: `src/loop/remote.rs:81-97`,
  `src/loop/sync/contribute.rs:270-331,489-511`.
- Done when: An offline test with GitHub HTTPS fetch URLs and
  `git@github-work:CONTRIB/REPO.git` for push succeeds when
  `Match originalhost github-work user git` sets `ssh.github.com:443`.
  It pushes the branch and opens the stub PR on `github.com`.
  Keep the direct GitHub and Enterprise tests and the tests that
  refuse pushes to another service before writes.

## Rejected points

| Point | Reason |
| --- | --- |
| Failed push URL read; bracketed IP advice in `receive` | Prior proposals; outside the round 04 D1 repair. |

## Decided by the person

The navigator limited round 05 to round 04 D1, the gates, and normal
use on GitHub and Enterprise. The gates pass. Both changes fix normal
SSH use in round 04 D1, including the fetch alias the navigator asked
to check. They follow contract points 1 and 2 and the offline test
requirement. No contract text changes or new scope decisions.

## Sources

- `blt show B109`
- `handoff.md`
- `../round-04/decision.md`
- `audit-lead.md` (the only auditor report for this round)
