# Handoff: B195, round 01

## Summary

Later audit rounds now check each fix's cause and all cases of its kind on
that path. Lead judges the whole change and joins findings of one kind.
Dev fixes the cause and all cases and names the kind and tests in the
handoff. blt-loop adds `full round` to the auditor and lead header after
two rounds whose decisions both have a P1 or P2 item; a full round uses
the first-round audit rules.

## Changes

- `loop/roles/auditing.md`: later rounds check the cause of each previous
  decision fix and all cases of the same kind on that path, also earlier
  fixed cases; full round uses the first-round case list and mutant rule;
  one finding covers one kind and names its cases.
- `loop/roles/lead.md`: judge the change as a whole; join findings of one
  kind into one decision item.
- `loop/roles/dev.md`: fix the cause of a finding and all cases of its
  kind; the handoff names the kind and the tests that cover each case.
- `src/loop/review_role.rs`: `round_kind` returns
  `full round (the two last decisions both have a P1 or P2 item)` when the
  decision files of the two previous rounds both have a P1 or P2 item in
  `Changes`; first round after issue start or reopen stays first; else
  later. Counts come from `issue::priority_counts` on the decision files.
- `tests/cli.rs`: `loop_audit_names_the_round_kind` covers first, later
  after P3-only and one P1/P2 round, full after two rounds, continued
  full, and first after two reopens over a P1/P2 tail; role text checks
  and word limits updated.
- `loop/README.md`: names the three round kinds, the fuse and its count
  from decision files, and the role rules.
- `tests/snapshots/loop/{audit,dev}/*/expected.json`: prompt snapshots
  updated for the changed role texts.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Auditing rules: later rounds check cause and all cases of kind; full round uses first-round rules; one finding per kind | `loop/roles/auditing.md:24-38,41-42,57-58`; prompt checks `tests/cli.rs:9589-9601` and `tests/cli.rs:9797-9804` pass in `cargo test --locked --quiet` |
| Lead rules: judge whole change; join findings of one kind into one decision item | `loop/roles/lead.md:8-9`; prompt check `tests/cli.rs:9804` passes |
| Dev rules: fix cause and all cases; handoff names kind and case tests | `loop/roles/dev.md:8-9,36`; prompt checks `tests/cli.rs:9490-9491` pass |
| Round after two rounds with P1 or P2 decisions gets full round kind | `tests/cli.rs:25268-25341`: rounds 05 and 06 (P2 at 03, P1 at 04, P2 at 05) assert `Round kind: full round ...` for lead and extra auditor; passed |
| Round after one such round gets later kind | same test rounds 04 (P2 at 03, P3 at 02) and 02 assert later; passed |
| Round after only P3 decisions gets later kind | same test round 03 (P3 at 01 and 02) asserts later; passed |
| Reopened issue starts with first round | same test rounds 07 and 08 after close/reopen (round 06 P2 tail before first reopen) assert `Round kind: first round ...`; passed |
| Counts read from decision files in code | `src/loop/review_role.rs:587-609` uses `issue::priority_counts(&path, "Changes")` on `review/round-NN/decision.md`; P1/P2 check at `:595-597` |
| README names round kinds and fuse | `loop/README.md:1106-1136` quotes the full `Round kind: full round ...` value and says when it comes |
| Prompt snapshots | `tests/loop_prompts.rs` (`loop_prompts` 23 passed) after updating four expected.json files |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` — exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` — exit 0.
- `cargo test --locked --quiet` — exit 0: 14, 63, 738 (1 ignored), 23
  passed; 0 failed.
- `blt-loop fingerprint` in the worktree — exit 0, no untracked warning.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b195
Branch: b195-audit-later-rounds-by-kind-with-a-full-round-after-a-tail
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff a0d0c586eda4 untracked e69de29bb2d1
