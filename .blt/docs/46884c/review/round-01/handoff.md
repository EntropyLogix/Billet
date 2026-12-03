# Handoff: B73, round 01

## Summary

Added the `accepted with notes` contract-audit verdict, `Contract notes` surfacing and handoff/lead tracking, re-audit history (`contract-audit-prev.md`) and scope rules, the 3-audit limit with person-answer enforcement in `session start ID audit`, and developer-vs-architect scope guidance across the 9 `loop/` files and `tests/cli.rs`.

## Changes

- `loop/bin/loop`:
  - `verdict()` parses `changes needed | accepted with notes | no findings` placeholder as `in progress` and matches `accepted with notes` before `accepted`.
  - Added `contract_audit_decision()`, `contract_audit_count()`, `contract_audit_limit()`, and `contract_notes_ids()`.
  - `open_next()` handles `accepted with notes` and `go to dev` notes.
  - `role_dev()` allows taking over `contract-auditor` claim when `changes needed` + `go to dev`, and prints `Contract audit:` summary and `Contract notes: ... in <docs>/contract-audit.md`.
  - `role_lead()` prints `Contract notes: ... in <docs>/contract-audit.md` when open notes exist.
  - `role_contract_audit()` saves previous `changes needed` report to `contract-audit-prev.md` (preserving it on `in progress` retries, removing it after `no findings` or `accepted with notes`) and lists it under `Read:`.
  - `role_status()` and `role_work()` print contract audit count vs limit (`audits: N of M` / `Contract audits: N of M`).
  - `session_start()` enforces the 3-audit limit (plus each `supervisor: contract audit: one more audit` note, and blocks after `go to dev`) for `contract-audit`.
- `loop/templates/contract-audit.md`: added `accepted with notes` to the `## Verdict` placeholder.
- `loop/templates/handoff.md`: added `## Contract notes` between `## Evidence` and `## Checks run`.
- `loop/roles/contract-audit.md`: defined the 3 verdicts, unclaim on `no findings` or `accepted with notes`, and re-audit scope (fixed findings + changed text; new finding in unchanged text must be P1).
- `loop/roles/supervisor.md`: marked `accepted with notes` done, replaced the 2-audit rule with the 3-audit limit and the person question (`one more audit` or `go to dev`), and allowed step 2 supervisor notes.
- `loop/roles/architect.md`: limited contract to external behavior (commands, output, files, errors, tests) and left internal code details to the developer.
- `loop/roles/dev.md` & `loop/roles/lead.md`: added `Contract notes` handoff listing and lead finding checks in Basic English (`dev.md` 339 words, `lead.md` 246 words).
- `loop/README.md`: documented the 3 verdicts, `Contract notes`, `contract-audit-prev.md` re-audit scope, 3-audit limit, and architect scope.
- `tests/cli.rs`: updated `loop_review_loop`, `loop_session_starts_the_contract_auditor`, and `loop_work_shows_preparation_done_by_hand`; added `loop_contract_audit_verdicts_and_contract_notes` and `loop_contract_audit_limit_and_person_answer`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Three verdicts (`changes needed`, `accepted with notes`, `no findings`) in `status`, `work`, `dev`, `Next:` | `tests/cli.rs:12948-12972`, `tests/cli.rs:13046-13056`, `tests/cli.rs:13118-13126`, `tests/cli.rs:13354-13367` |
| `accepted with notes` treated as done in `work` and lets `work` start `dev` | `tests/cli.rs:12789` (`loop_work_shows_preparation_done_by_hand`), `tests/cli.rs:13354-13367` (`loop_contract_audit_limit_and_person_answer`) |
| `Contract notes: CA2, CA4 in PATH` in `dev` and `lead` headers (and `go to dev` P2+P3 notes) | `tests/cli.rs:12967-12994`, `tests/cli.rs:13126-13129`, `tests/cli.rs:13323-13328` |
| `## Contract notes` in handoff template and `dev.md` / `lead.md` rules | `tests/cli.rs:12973-12999`, `tests/cli.rs:7735-7747` (`dev.md` 339w < 350, `lead.md` 246w < 250) |
| Next audit scope (`contract-audit-prev.md` saved/shown/preserved/cleaned + `contract-audit.md` rules) | `tests/cli.rs:13019-13097`, `tests/cli.rs:7997-8063` |
| Limit of 3 contract audits, refusal of 4th without answer, `one more audit`, and `go to dev` | `tests/cli.rs:12537-12556`, `tests/cli.rs:13160-13433` |
| Architect contract-vs-implementation scope rule | `tests/cli.rs:13006-13012` |

## Checks run

- `sh -n loop/bin/loop` -> exit 0
- `cargo fmt --all -- --check` -> exit 0
- `cargo clippy --locked --all-targets -- -D warnings` -> exit 0
- `cargo test --locked --lib --test cli` -> exit 0 (11 lib passed in 0.14s, 197 cli passed in 27.14s, 0 failed, 0 ignored)
- `cargo +1.89 test --locked` -> exit 0 (11 lib passed in 0.15s, 0 bin, 197 cli passed in 27.59s, 0 doc, 0 failed, 0 ignored)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b73
Branch: b73-let-the-contract-audit-end
Fingerprint: HEAD 5c72041cec9bfbf8c146376a45170956140a3c0e diff 9a84b3ed4161 untracked e69de29bb2d1
