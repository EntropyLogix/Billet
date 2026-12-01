# Decision: B42, round 08

## Verdict

changes needed

## Changes

### D1 (P2) Test the refusal of staged-only document changes

- Change: Add a test where a document of a closed issue has a change only in the index: the staged content differs from HEAD, and the file on disk equals HEAD (`git status` shows `MM`). Run it on `blt-crew archive ID` and on `blt-crew archive --finish ID` (with a valid `summary.md`). Do not change the product code unless the test shows a bug.
- Where: `tests/cli.rs`.
- Done when: Both runs are refused with "documents of ID have changes that are not in a commit" (or "… other than summary.md" on finish), exit 2, and no file, index entry, HEAD, or commit changes. The mutant that replaces `[ -z "$dirty" ] || archive_refuse "$changed"` in `archive_check_documents` with `true` fails this test. Today that mutant passes every crew test and loses the staged content.

### D2 (P3) Test the 3072-byte boundary of the size warning

- Change: Add cases to `crew_archive_warns_about_large_summary` or a new test: a valid summary of exactly 3072 bytes, and one of exactly 3073 bytes.
- Where: `tests/cli.rs`.
- Done when: 3072 bytes gives no warning and 3073 bytes gives exactly one warning line; both archive with exit 0. The mutant `-le 3072` → `-lt 3072` in `role_archive` fails the test.

### D3 (P3) Tell the archivist to pass the size warning to the person

- Change: In the last step of the archivist role, tell the agent to give the person each `blt-crew: warning:` line that the `Finish:` command printed, with the summary path, so that a person looks at that summary. Basic English, as AGENTS.md says.
- Where: `crew/roles/archivist.md` (last paragraph).
- Done when: The role text names the warning in its final report to the person. A test that reads the archivist role output (for example the existing start test) checks this line is present.

## Rejected points

| Point | Reason |
| --- | --- |
| Index-flag check mutant (`!/^H /` never true) survives | Equivalent mutant: `archive_documents_match` hashes every disk file against HEAD, so each hidden edit or removal is still refused. No test change needed. |
| Heading check `m == n` → `m >= n` survives | Equivalent mutant: `++m > n` already marks the summary bad. |
| Warning on stdout instead of stderr survives | The contract asks for a warning, not a stream. Keep stderr; no test change needed. |

## Decided by the person

Nothing in this round needed a decision of the person: all three changes are tests or role text inside the contract.

## Sources

- `blt show B42`
- `.blt/docs/3bb20d/review/round-08/handoff.md`
- `.blt/docs/3bb20d/review/round-07/decision.md`
- `.blt/docs/3bb20d/review/round-08/audit-lead.md`
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (all OK)
- Mutants and probes listed in `audit-lead.md`
