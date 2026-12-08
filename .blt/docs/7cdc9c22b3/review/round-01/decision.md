# Decision: B138, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Kill the five surviving mutants in `next_step` filtering

- Change: Add tests in `tests/cli.rs` covering the five untested branches of the new `next_step` filtering logic (`lead-2`):
  - `open_next` filtering when `last_step` is `designer`, `architect`, and `contract-auditor` (role notes present, not only the no-notes wildcard branch).
  - A failed open-role session is still offered in `Next:` (retry is allowed by `session start`).
  - A running `00-contract-audit` session on an open issue with verdict `changes needed` (`ca_count < ca_limit`) is omitted from `Next:`.
  - After `one more audit` raises the limit and `contract audit: go to dev` is recorded at or above `run_limit`, `audit` is omitted from `Next:` on an open issue.
  - After a 0-extra-auditor supervisor run is stopped on a `review` issue, `Next:` offers `extra auditors in parallel: blt-loop audit ID --extra` again.
- Where: `tests/cli.rs` (and `loop/bin/loop` only if a branch is found to be wrong or unreachable)
- Done when: Each of mutants M1, M2, M4, M5, and M6 from `.blt/docs/7cdc9c22b3/review/round-01/audit-lead.md` fails the tests, and all gates from the README (`sh -n loop/bin/loop`, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --lib --test cli`, `cargo +1.89 test --locked`) pass.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 | The person narrowed the contract (Option A) to optional roles during an active supervisor run, keeping primary continuation steps, `work_limit_stop`, and pre-B138 test assertions. |

## Decided by the person

- Contract point changed (`## Change`, bullet 2): replaced ``- `next_step` does not offer a role that `session start` refuses in that state.`` with ``- During an active supervisor run, `next_step` omits optional roles (`designer`, `architect`, `audit` on open issues, and `--extra` in review) that `session start` refuses in that state.``
- Approved updating B138's description with that exact text, and sending only `lead-2` to rework.

## Sources

- `.blt/docs/7cdc9c22b3/review/round-01/audit-lead.md` (no other auditor reports)
