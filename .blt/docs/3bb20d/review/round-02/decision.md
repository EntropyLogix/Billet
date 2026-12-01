# Decision: B42, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Refuse every uncommitted document change

- Change: Make `archive_check_documents` inspect a path after its directory was deleted. Include ignored files in the dirty check. Refuse before writing summaries when any document change has no commit.
- Where: `crew/bin/crew:1260-1273`. Add CLI tests in `tests/cli.rs` for an ignored file and a deleted documents directory.
- Done when: Both cases refuse, keep the old documents, and make no archive commit. The current dirty and upstream tests still pass.

### D2 (P2) Include the work commit in the summary

- Change: Make archive commit collection include the commit named by the handoff fingerprint. Do not require the issue ID in its message.
- Where: `crew/bin/crew:1297-1307`. Add a CLI test with a generic work commit and a later handoff commit.
- Done when: `## Commits` contains the generic work commit and does not use the issue ID as its only match.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All reproduced findings are required by the contract. |

## Decided by the person

No contract or scope decisions were requested. Both findings are code defects inside the approved contract. Recommendation: implement D1 and D2.

## Sources

- `blt show B42`
- `.blt/docs/3bb20d/review/round-02/handoff.md`
- `.blt/docs/3bb20d/review/round-01/decision.md`
- `crew/bin/crew`
- `tests/cli.rs`
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-targets`
- `blt check`
