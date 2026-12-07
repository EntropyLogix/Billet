# Decision: B106, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Write receive in sh, without Python

- Change: remove `loop/bin/receive.py` and the `python3` call. Write `receive` in `loop/bin/loop` (sh) with `git`, `jq` and `gh`, as the other blt-loop commands. Keep all behavior and safety of round 01: exact head, contract from paths, stops, diff-only audit with no tools for audit agents, lease push, CI identity, `--match-head-commit`, verdicts and `Next:` lines. Remove the `receive.py` line from `loop/install.sh`, and Python from `loop/README.md`.
- Where: `loop/bin/receive.py`, `loop/bin/loop` (`receive)` case, `receive_profile`), `loop/install.sh:49`, `loop/README.md:496`.
- Done when: `git ls-files -co --exclude-standard loop/bin` lists only `loop`; `grep -rn -i python loop/ README.md install.sh` prints nothing; all `loop_receive_*` tests pass on the sh code, with the same cases as round 01.

### D2 (P2) No branch protection check

- Change: do not read or require branch protection, `enforce_admins` or rules (`require_strict_protection_without_queue`). Right before the merge, `receive` fetches `origin` and checks that the current tip of the base branch is an ancestor of the pull request head, that CI passed on the current head, and that the head is the candidate; then it merges with `gh pr merge --rebase --match-head-commit SHA`. Remove the protection text from `README.md`, `loop/README.md` and the help.
- Where: `loop/bin/receive.py:1562-1587,1774`, `README.md` (B106 lines on "classic strict branch protection"), `loop/README.md:511-520`.
- Done when: no `gh api` call reads `/protection` or `/rules/`; a test shows a merge with no protection data in the fake `gh`; a test shows a stop with no merge when main on `origin` moved after CI.

### D3 (P2) Stops before the push and the approval (was lead-1)

- Change: every check that can stop `receive` runs before the push to the fork and before any CI run approval, where it can (for example the merge settings that `gh pr merge` needs and every check on the pull request and the candidate). Only the checks that need the new head or CI run after them.
- Where: `run` in the new sh code.
- Done when: a test shows that a stop known at the start comes with no audit session, no push and no approval.

### D4 (P3) Requirements name gh (lead-2)

- Change: `README.md` and `install.sh` (its help text) say that `receive` also needs `gh`, logged in. `loop/install.sh` does not require `gh`.
- Where: `README.md:31`, `install.sh:15-16`.
- Done when: both lines name `gh` for `receive`.

## Rejected points

| Point | Reason |
| --- | --- |
| Python 3.9 as a blt-loop dependency | The person: no Python; sh with git, jq and gh. |
| Require strict protection with `enforce_admins` | The person: main in Billet has no protection, and the owner pushes main directly. |

## Decided by the person

- Python: no. `receive` is sh with `git`, `jq` and `gh`; `gh` only for `receive` (D1, D4). Changes contract point 9.
- Branch protection: not required and not read; `receive` checks base, head and CI itself before the merge (D2). Changes contract point 7. This replaces the line "Require GitHub's up-to-date protection" in `architecture.md` (Gate and merge).
- Checks that can stop the role run before the push and before CI approval, where they can (D3). Changes contract point 5.

## Sources

- `.blt/docs/214e57cab6/review/round-01/audit-lead.md` (the only report; no other auditors in this round).
- The person's answers in the lead session.
