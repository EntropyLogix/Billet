# Decision: B199, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Work driver stops when a cruise run takes the issue

- Change: A work driver that sees `kind=cruise` in the run file must not
  write work `end` state or events for the issue. It must exit and leave
  the cruise run state alone. The cruise run must keep `state=closed` and
  report `Run ended: 1 issue: 1 closed, 0 stopped`.
- Where: `src/loop/engine/driver.rs:104`,
  `src/loop/engine/driver.rs:286`
- Done when: The lead-1 probe (work start, claim wait, `session stop`,
  `navigate cruise`, release, cruise finish) has no work engine process
  left, prints `Run ended: 1 issue: 1 closed, 0 stopped`, and the run
  file keeps `state=closed`. A regression test covers this.

### D2 (P2) Add a test for the work driver meeting a cruise run

- Change: Add a test where a work driver meets a run with `kind=cruise`.
  The test must fail when `Mode::Work => "cruise"` changes to
  `Mode::Work => "one"` in `issue_terminal`.
- Where: `tests/cli.rs`
- Done when: The mutant fails the test and the unchanged code passes it.

### D3 (P3) Add a test for an incomplete run file

- Change: Add a test with a run file that has no `kind`. A cruise driver
  must not treat it as a work run. The test must fail when
  `issue_terminal` uses `state.run_kind() == other_mode` instead of
  reading only a written `kind`.
- Where: `tests/cli.rs`
- Done when: The mutant fails the test and the unchanged code passes it.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

The person did not answer in this session: the audit run is
non-interactive and the question tool was cancelled. Lead advice:
- Include lead-1 in B199: fix the work driver takeover bug (D1).
- Include lead-2 in B199: add the work-direction test (D2).
- Include lead-3 in B199: add the incomplete-kind test (D3).
- Change no contract text.

Contract points changed by the person's decision: none. The issue body
stays as it is.

## Sources

- B199 description (`blt show B199`)
- `.blt/docs/24024e69da/review/round-01/handoff.md`
- `src/loop/engine.rs`, `src/loop/cruise.rs`,
  `src/loop/engine/driver.rs`, `tests/cli.rs`
- Gates: `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo test --locked`, `cargo +1.89 test --locked`
- Probes and mutants in a temporary copy under the project `tmp/`
  (deleted after the audit)
