# Decision: B204, round 09

## Verdict

accepted

## Changes

### D1 (P1) Do not reuse a hash when Git stops using a bare store

- Change: The `root_hash` cache key includes Git config files and their included files, and skips the cache when a config file cannot be read or an include path cannot be resolved. The new test `root_hash_follows_a_global_config_change` changes `safe.bareRepository` in `GIT_CONFIG_GLOBAL` from `all` to `explicit` in one process and checks both hashes against fresh Git.
- Where: `src/loop/session_state.rs:244-246`, `:282-322`, `:351-589`, `:755-788`, `:1515-1572`; `.blt/docs/3a75d563d5/review/round-09/handoff.md`.
- Done when: `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed all 9 tests; the new test failed on reconstructed round-08 code and on the mutant; both full macOS logs passed; all four Linux README gates passed. See `audit-lead.md`.

## Rejected points

| Point | Reason |
| --- | --- |
| Reopen round-08 D1 | It is fixed. The new test fails on reconstructed round-08 code and on the mutant. All 9 root hash tests pass. |
| Reopen the macOS free-place fix or zombie test | Round 09 changed neither file. Both macOS logs show the zombie test and all suites passing. |
| Remove the round-09 config key and test as out of scope | The 2026-12-19 03:39 navigator note allows keeping them only if all gates pass. All four Linux README gates and both macOS runs pass. Keep them; add no new cache cases. |
| Change the contract or scope | The Cache bounds and Done when points are met. The issue has no Contract notes IDs. |

## Decided by the person

No contract point changed in this session. No new question was asked. The 2026-12-19 03:39 navigator note about Cache bounds stays as written.

## Sources

- `blt show B204` (Hash `a249621853afe350`)
- `.blt/docs/3a75d563d5/review/round-08/decision.md`
- `.blt/docs/3a75d563d5/review/round-09/handoff.md`
- `blt-loop status B204`
