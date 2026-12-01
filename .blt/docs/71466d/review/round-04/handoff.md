# Handoff: B39, round 04

## Summary

Zaimplementowano D1 i D2 z decyzji rundy 03.

## Changes

- D1: test przepływu wymaga wiersza `0c` dla opcjonalnego audytu kontraktu.
- D2: prompty projektanta i architekta wymagają przeczytania `contract-audit.md` oraz odpowiedzi na każde finding w dokumencie i opisie issue.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:7244-7249` — `crew_review_loop` wymaga wiersza `0c` w `flow_prose`; test `cargo test --locked crew_review_loop -- --exact` przechodzi. |
| D2 designer | `tests/cli.rs:7294-7298` — test wymaga instrukcji dla projektanta; `crew/roles/designer.md:10-15` zawiera instrukcję. |
| D2 architect | `tests/cli.rs:7320-7324` — test wymaga instrukcji dla architekta; `crew/roles/architect.md:8-13` zawiera instrukcję. |

## Checks run

- `cargo fmt --all -- --check` — przechodzi.
- `cargo clippy --locked --all-targets -- -D warnings` — przechodzi.
- `cargo +1.89 test --locked` — 112 testów CLI i 11 testów jednostkowych przechodzi.
- `cargo test --locked crew_review_loop -- --exact` — przechodzi.

## Disputed

Brak.

## Unrelated problems recorded

Brak.

Worktree: /config/workspace/Billet-isolate
Branch: b39-isolated
Fingerprint: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 92e853603a91 untracked 622f4c78e691
Change: 7cbab9962fda5bea31663a81702c5cf03952885c
