# Decision: B26, round 03

## Verdict

changes needed: one P2. D1 of round 02 is done, the gates pass on stable and
on 1.89, and the diff applies cleanly to the current `main`. One contract
rule of the round view has no test.

## Changes

### D1 (P2) Test that a document in progress shows only `in progress` in the round view

- Change: contract point 2 says that in `blt-crew status ID ROUND` a report
  or decision that is `in progress` shows only `in progress`: not its
  verdict section and not its `###` headings. No test checks this for a
  document that has something to hide: the only round view with a report in
  progress has nothing but the template placeholder heading, and no round
  view has a decision in progress. Add a case to the existing round view
  assertions of `crew_review_loop` (a case of that contract test, not a new
  test) where, in the same round, a report has an empty `## Verdict` and a
  real heading under `## Findings` (for example `### 3-2 (P2) Real`), and
  the decision is the untouched template (verdict
  `changes needed | accepted`, placeholder heading). Compare the whole
  output of `status ID ROUND`, as the other round view assertions do.
- Where: `tests/cli.rs`, `crew_review_loop`, next to the round view
  assertions (`tests/cli.rs:6575`, `tests/cli.rs:6705–6711`).
  `crew/bin/crew` only if the test shows a defect.
- Done when: the new case expects exactly `    in progress` under that
  report and under that decision, and this mutant of `detail()` in
  `crew/bin/crew` fails `cargo test --locked --test cli -- crew`: delete the
  `return` line after `printf '    in progress\n'` (with it, the report
  also lists `- 3-2 (P2) Real` and the decision also prints
  `changes needed | accepted`). The README gates pass: `cargo fmt`,
  `cargo clippy --locked --all-targets -- -D warnings`, and
  `cargo test --locked` on stable and on 1.89.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant M4 `'changes needed'*)` survives | Not a contract violation: contract point 1 says the verdict "starts with" the keyword, which `changes neededx` does. The word boundary is a stricter choice of the code. No change. |
| Mutant M14 (breakdown only for P1–P3) survives | Crew priorities are P1–P3 only; no other priority occurs. No change. |
| Mutant N2 `accepted*)` in `next_step()` survives | Equivalent: `verdict()` already returns the bare keyword. No change. |
| macOS not run | Not verified in this round; not a finding. No change. |

## Decided by the person

Nothing in this round.

## Sources

- `.blt/docs/041ec1/review/round-03/audit-lead.md` (lead-1 → D1; the
  surviving mutants M4, M14, N2 → rejected)
- No other auditor reports in round 03 (`blt-crew status B26`).
- `blt show B26` (contract)
- Code read in `/config/workspace/Billet-b26` (branch
  `b26-crew-status-results`) at the handoff fingerprint `HEAD
  1b271b374eee4216e0bd0694d93458f037bccc12 diff 525cf32193d7 untracked
  e69de29bb2d1`, confirmed by `blt-crew fingerprint` there. The installed
  `blt-crew` run in the main checkout reported a change because it reads the
  main checkout; hand over the next round with `blt-crew dev B26` as before,
  so the handoff records `Worktree:` and `Branch:`.
