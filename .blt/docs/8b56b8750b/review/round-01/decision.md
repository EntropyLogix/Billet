# Decision: B186, round 01

## Verdict

changes needed

## Changes

### D1 (P2) A peak wait takes no parallel place (lead-1)

- Change: an issue waiting for peak hours takes no parallel place. `issue_active_place` is false while the issue waits for peak, so with `--parallel N` another issue starts; when the peak ends, the issue starts again when a place is free.
- Where: `src/loop/engine/driver.rs:315-331` (`issue_active_place`), `src/loop/engine/driver.rs:189-224` (`tick_cruise`), and a CLI test in `tests/cli.rs`.
- Done when: a test with two prepared issues, a fixed clock at `2026-12-21T01:30:00Z`, `--parallel 1`, `dev` and `lead` free, and `closer` `claude` with peak `mon-fri 01:00-04:00` shows: issue B1 waits for its closer peak; issue B2 starts its `dev` role and gets to its own peak wait while B1 waits; `cruise-calls` has B2's calls while B1 waits; the gates from the README pass.

### D2 (P2) A peak wait at close does not hold the close lock (lead-2)

- Change: the close step does not keep the close lock when `start_named_role` returns early to wait for a closer peak; another issue can run a free closer while this issue waits.
- Where: `src/loop/engine/driver.rs:1219-1254` (`decide_and_act`), `src/loop/engine/driver.rs:1440-1479` (`start_named_role`), `src/loop/close_lock.rs:105-124` (`record_free`), and a CLI test in `tests/cli.rs`.
- Done when: a test with two prepared issues, `--parallel 2`, a fixed clock at `2026-12-21T01:30:00Z`, `closer` list `claude` then `codex` with peak `mon-fri 01:00-04:00`, and a first-issue `closer:claude` usage limit shows: B1 prints `Step: closer B1, agent codex, round 01, waits until 2026-12-21 04:00 UTC`; B2 starts its `closer` with `claude` and closes, without `waits for the close of B1`; `cruise-calls` has both closer calls; the gates pass.

### D3 (P3) Test that work mode ignores peak hours (lead-3)

- Change: add a CLI test that runs `work ID` at a fixed clock inside the peak hours of the agent entry and checks that the agent starts without a wait line and the issue closes.
- Where: `tests/cli.rs`; `src/loop/engine/driver.rs:1440`.
- Done when: the test fails when `if self.mode == Mode::Cruise && !self.allow_peak {` at `src/loop/engine/driver.rs:1440` becomes `if !self.allow_peak {`, and the gates pass.

### D4 (P3) Test the `--allow-peak` refusal on a running run (lead-4)

- Change: add a CLI test that starts a cruise run, runs `navigate cruise --allow-peak` while the run is running, and checks that the refusal names `--allow-peak` and adds nothing.
- Where: `tests/cli.rs`; `src/loop/cruise.rs:411-415` (`any_option`).
- Done when: the test fails when `|| options.allow_peak` is removed at `src/loop/cruise.rs:414`, and the gates pass.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

No contract or scope point needs a decision: D1 to D4 fix behavior and tests that the contract, README and handoff already require. No answer was collected in this session; the lead's advice (accept lead-1 to lead-4) is the decision. The contract is not changed.

## Sources

- `cd /config/workspace/Billet && blt show B186`
- `.blt/docs/8b56b8750b/review/round-01/handoff.md`
- `.blt/docs/8b56b8750b/review/round-01/audit-lead.md` (lead, finished). No other auditor reports in this round.
- lead-1: D1.
- lead-2: D2.
- lead-3: D3.
- lead-4: D4.
