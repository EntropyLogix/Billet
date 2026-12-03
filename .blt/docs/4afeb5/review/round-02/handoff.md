# Handoff: B65, round 02

## Summary

Fixes after round 01 (`review/round-01/decision.md`, D1-D4): two new
`session one` tests (the round in the failure read, and a failed start
that ends the run), shorter Basic English in `roles/invoke.md`,
`roles/invoke-off.md` and `roles/config.md`, and the reason line removed
from `roles/invoke.md`. No product code in `loop/bin/loop` changed: both
tests pass on the round 01 code, and both mutants of the decision make
them fail.

## Changes

- D1: `tests/cli.rs` `loop_session_one_reads_a_failure_only_in_its_round`
  (new). `audit-2` fails in round 01 (`FAKE_ACT=fail`); after `blt rework`
  and a new review, round 02 has an `audit-2.md` and no `audit-2` session.
  `session one ID audit --extra 2` is refused with `already exists`;
  `session one ID audit --extra` takes 3, which the profile does not have,
  and is refused; the run file, `$STATE/sessions` and the report do not
  change.
- D2: `tests/cli.rs` `loop_session_one_ends_its_run_when_the_start_fails`
  (new). `questions` in the issue's documents is a file, so `mkdir -p` in
  `session_launch` fails: `session one ID dev` exits 2, the run file has
  `kind=one` and `state=ended`, and no agent was called. After the file is
  removed, the next `session one ID dev` starts and ends with exit code 0.
- D3:
  - `loop/roles/invoke-off.md:10-11`: "To let an agent start a role when
    the person asks in words, the person sets `"invoke"` with
    `{{LOOP}} config`." (no "they" before "the person").
  - `loop/roles/invoke.md:4-6`: "When the person's words do not say where
    the role runs, the `Invoke:` line above says it: `here` is this
    session, `session` is a new session."
  - `loop/roles/invoke.md:34-35`: "It waits up to about 9 minutes. If it
    prints `running`, run it again." (`session wait` prints
    `NAME: running`, `loop/bin/loop:3163`).
  - `loop/roles/config.md:72-74` step 4: "Profile: make one only when the
    person wants one; a file with only `"invoke"` is valid. Ask its name,
    ..."
- D4: the last paragraph of `loop/roles/invoke.md` ("A new session is
  better for an audit: ...") is removed. `loop/README.md:254-255` keeps
  its paragraph ("A new session is better for audits: ...").

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 refusal with `already exists` in round 02 | `tests/cli.rs:12018-12022` (`loop_session_one_reads_a_failure_only_in_its_round`) |
| D1 `--extra` without N does not take 2 | `tests/cli.rs:12023-12027`: refused `has no extra auditor 3` |
| D1 nothing changes after the refusals | `tests/cli.rs:12028-12029` (`run_snapshot` equal, report text equal) |
| D1 mutant (drop `and .round == $round` from `recorded_failure`) fails the test | perl replace on `loop/bin/loop:2924`, `cargo test -q --test cli loop_session_one_reads_a_failure_only_in_its_round`: FAILED, `must refuse: left: Some(0) right: Some(2)`; file restored (`cmp` equal), test ok again |
| D2 exit 2, `state=ended` | `tests/cli.rs:12043-12051` (`loop_session_one_ends_its_run_when_the_start_fails`) |
| D2 next `session one` of the same role starts | `tests/cli.rs:12053-12057` |
| D2 mutant (`(session_launch) \|\| { set_value "$RUN_FILE" state ended; exit 2; }` to `session_launch`) fails the test | perl replace at `loop/bin/loop:3103`, `cargo test -q --test cli loop_session_one_ends_its_run_when_the_start_fails`: FAILED at `tests/cli.rs:12051` (state not `ended`); file restored (`cmp` equal) |
| D3 texts | read in `loop/roles/invoke-off.md:10-11`, `loop/roles/invoke.md:3-6,34-35`, `loop/roles/config.md:72-74` |
| D3 rule guards and `invoke` tests pass unchanged | `loop_shows_people_only_the_usage_forms`, `loop_invoke_prints_the_value_and_its_rules` pass in `cargo test --locked`; I did not change their code in this round; in `tests/cli.rs` this round only adds the two tests above (not verified by a command: the work is not committed, so `git diff` shows rounds 01 and 02 together) |
| D4 paragraph removed, README keeps it | `grep -rn "A new session is better for an audit:"` outside `target/` and `.blt/`: no match; `loop/README.md:254` has "A new session is better for audits:" |
| Gates | see Checks run |

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0; 11 + 186 passed, 0 failed.
- `cargo test -q --test cli loop_session_one_`: 4 passed.

## Disputed

- D4 changes the Approach of `architecture.md` (`roles/invoke.md`, "What
  a new session is good for (one line)"). The developer does not write
  `architecture.md`; that line is now out of date. No point of the
  contract changes (decision, "Decided by the person").

## Unrelated problems recorded

None. `loop/roles/supervisor.md:80` also says "It blocks for up to"; it is
outside B65 and not changed.

Worktree: /config/workspace/Billet-b65
Branch: b65-let-an-agent-start-a-blt-loop-role-when-the-person-asks-in-words
Fingerprint: HEAD 94482ce65ff4b1389ace36fe9909aed85feae5e5 diff 936c823c5df6 untracked 8b40aa611879
Change: 83a0e281fa4528300be62ccaf423a249d353fd55
