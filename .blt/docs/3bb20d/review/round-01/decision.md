# Decision: B42, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Archive closed issues with no prior documents

- Change: Permit a closed issue with no documents directory or no committed document file to proceed. Keep refusal for existing document changes that are not committed and for a committed document change whose commit is absent from the upstream.
- Where: `crew/bin/crew`, `archive_check_documents` and the archive path.
- Done when: A CLI test archives a closed issue with no documents and finds only `.blt/docs/KEY/summary.md` in one archive commit. Existing dirty and upstream refusal behavior still passes.

### D2 (P2) Test upstream and path isolation

- Change: Add CLI coverage for a document commit that is not on the branch upstream, and for an archive commit that leaves a file outside `.blt/docs/KEY/` unchanged and uncommitted.
- Where: `tests/cli.rs` archive tests.
- Done when: The upstream test asserts refusal and intact documents. The path-isolation test inspects the archive commit and finds only summary/removal paths below `.blt/docs/KEY/`.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings are required changes. |

## Decided by the person

No additional contract or scope decisions were requested. The existing contract remains unchanged.

## Sources

- `blt show B42`
- `.blt/docs/3bb20d/review/round-01/handoff.md`
- `crew/bin/crew`
- `tests/cli.rs`
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-targets`
- `blt check`
