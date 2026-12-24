# Decision: B298, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Keep the navigator running while warning about refused write entries

- Change: `src/loop/navigate.rs` prints the navigator header and one warning naming each refused entry, so `navigate` and `navigate load` do not stop. Developer, closer and other role starts still refuse.
- Proof: `loop_write_dirs_refused_entry_only_warns_the_navigator` passes. Removing the warning block in a temporary copy makes that test fail.
- Contract point: point 3's navigator exception follows the navigator note recorded for round 02. The issue text still contains the original broad refusal sentence.

### D2 (P2) Show Write dirs in invalid global configuration output

- Change: `src/loop/config.rs` prints the shared `Write dirs:` lines before the invalid-settings tail.
- Proof: `loop_write_dirs_show_in_config_with_an_invalid_global_file` passes. Removing the block in a temporary copy makes that test fail.
- Contract point: point 7.

### D3 (P1) Update the invalid-JSON configuration snapshot

- Change: `tests/snapshots/loop/config/json-encoding/expected.json` must include `Write dirs: none (not set)` in the invalid-JSON case.
- Proof required: `cargo test --test loop_prompts loop_prompts` and the full `cargo test` pass after the snapshot is updated.
- Contract point: point 7 and the Done when gate requiring the full test suite.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other scope point was rejected. |

## Decided by the person

None.

## Sources

- `blt show B298`
- `.blt/docs/55f106328f/architecture.md`
- `.blt/docs/55f106328f/review/round-02/handoff.md`
- `.blt/docs/55f106328f/review/round-01/audit-lead.md`
- `.blt/docs/55f106328f/review/round-01/decision.md`
- `cargo test --test cli loop_write_dirs_`
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
