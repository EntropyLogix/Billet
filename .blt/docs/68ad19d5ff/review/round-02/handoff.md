# Handoff: B277, round 02

## Summary

Updated the Navigator README rule to cover project and shared notes on two
machines.

## Changes

Changed `loop/README.md` so one machine writes either project or shared
navigator notes at a time. The handover now applies to both kinds of notes,
and the one-machine scope of note locks and `blt-loop navigate inbox --wait`
is explicit.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Lead finding lead-1, two machines writing project or shared notes | Before the fix, the paragraph at `loop/README.md:810-814` named only project notes, reproducing the finding from the round-01 decision. After the fix, `nl -ba loop/README.md` shows project and shared notes, the stop/commit/push/pull/start handover, and the one-machine lock and inbox scope. |
| Documentation case group: project and shared navigator notes | Read the paragraph to check both cases. This change only affects prose, so a runtime regression test would not cover the finding. `git diff main --check` passed. |

## Contract notes

No contract notes were listed in the role header.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked` passed: 972 CLI tests, 14 library tests, 100 loop tests, 23 prompt tests, and 1 ignored CLI test.
- The first full run failed in `loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs` because `navigate cruise stop` found no active run. The test passed on its own and in the second full run.
- `cargo test --locked --test cli readme_documents` passed: 2 tests.
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b277
Branch: b277-document-navigator-notes-on-two-machines
Fingerprint: HEAD bb6f64159225a51519c5a4b91ea305720879226f diff 1a2376ffd84d untracked e69de29bb2d1
Change: fd997192a3387b03c6cffa9c46c534802a445aba
Change base: bb6f64159225a51519c5a4b91ea305720879226f
Change tree: 5b0221d90bdc5432d0c9802084c966bb26458f2e
