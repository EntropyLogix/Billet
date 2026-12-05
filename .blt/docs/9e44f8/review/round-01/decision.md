# Decision: B87, round 01

## Verdict

changes needed

## Changes

### D1 (P1) A whole number written as 2.0 or 1e1 turns off both limits (2-1)

- Change: every profile `"rounds"` value that passes the loop file check gives a plain whole number limit in the run file, the header and `config --show` (for example `2.0` → 2); or the check refuses a value that is not written as a plain integer, with the problem `supervisor.profiles.NAME.rounds: not a whole number from 1 to 9999`. Both limits hold for every value that passes.
- Where: `loop/bin/loop:2803` (check), `loop/bin/loop:2948` (`PROFILE_ROUNDS`), `PROFILES_FILTER` (`config --show` line); `tests/cli.rs` `loop_rounds_limits_each_loop`.
- Done when: a test with `"rounds": 2.0` (and `1e1` or the same class) shows either the problem line, or `config --show` → `rounds: 2`, `work` → `Run:   new; contract audits: 0 of 2, review rounds: 0 of 2`, with no stderr, and a third `session start ID audit` refused.

### D2 (P2) Test the `go to dev` check with N other than 3 (2-2)

- Change: add a test with a limit other than 3 (for example `--rounds 2`: 2 audits, `contract audit: one more audit`, then `contract audit: go to dev` before the extra audit) where `session start ID audit` is refused.
- Where: `tests/cli.rs`; code `loop/bin/loop:3469`.
- Done when: the test passes, and the mutant `"$(run_limit)"` → `3` on `loop/bin/loop:3469` fails it.

### D3 (P3) `status` must not use the limit of a `session one` run (2-3)

- Change: `status` shows `audits: C of L` with the same limit that `work` shows for the issue: the limit of the last `work` run, else 3; never the `limit=1` of a `one` run.
- Where: `loop/bin/loop:2707` (`role_status`), `run_limit`.
- Done when: a test with `session one ID audit` twice (each with `changes needed`) shows `status` → `  audits: 2 of 3`, the same as the `work` header `contract audits: 2 of 3`.

### D4 (P3) Name one number in supervisor step 2 (2-4)

- Change: `loop/roles/supervisor.md:49` says which limit is N, for example "N is the contract audit limit in the `Run:` line". Basic English.
- Where: `loop/roles/supervisor.md:49`; the test that checks this line, if any.
- Done when: the text names one number; tests pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff "Disputed" 1: count contract audits per run | Not changed. The contract says "with its own count", not per run. Per issue keeps the behavior of `main`, and contract audits run once before the developer. The README says "at most N contract audits for the issue". No contract change. |
| Handoff "Disputed" 2: the first paragraph says nothing in `blt-loop` made the limit hold | True: `main` refused a fourth audit (code read). It is background text; item 2 is done by making the limit follow N. No change. |

## Decided by the person

No contract point changed; the person was not asked in this round. The lead decided the two "Disputed" points above.

## Sources

- `.blt/docs/9e44f8/review/round-01/handoff.md`
- `.blt/docs/9e44f8/review/round-01/audit-2.md`: 2-1 accepted (D1), 2-2 accepted (D2), 2-3 accepted (D3), 2-4 accepted (D4)
- `.blt/docs/9e44f8/review/round-01/audit-lead.md`: no new findings; all 4 findings of report 2 reproduced
