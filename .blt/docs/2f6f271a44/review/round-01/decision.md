# Decision: B288, round 01

## Verdict

changes needed

## Changes

- lead-1 (P3): `tests/cli.rs`, next to `loop_fingerprint_with_a_remark_after_the_value_closes`. Add a test: a `Fingerprint: HEAD H diff D untracked zz` line (non-hex token) is not read as the value, and status or close refuse as for a missing handoff. Proof: the test passes, and fails when the `untracked` hex check is removed.
- lead-2 (P3): `src/loop/issue.rs` `recorded_fingerprint_text`. Read only the last line that starts with `Fingerprint:`; if it has no valid value, return `None`. Add a test with a valid line and a later malformed line. Proof: the test passes.

## Rejected points

None.

## Decided by the person

None. The rule in lead-2 is the reading of "refused as today".
