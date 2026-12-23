# Handoff: B281, round 01

## Summary

Added the compaction rule to `loop/roles/navigator.md` in section `In the talk` next to the low-context point, using the exact contract text wrapped to line width. Added one sentence for it in `loop/README.md` under `## Navigator`, updated the two navigator snapshots, and added assertions in `tests/cli.rs`.

## Changes

- `loop/roles/navigator.md`: added the compaction point in `## In the talk` directly after the low-context point (5 lines, exact contract wording wrapped to match neighboring bullets).
- `loop/README.md`: added one sentence describing the compaction rule at the end of the opening paragraph of `## Navigator`.
- `tests/snapshots/loop/navigate/place/expected.json`: updated the navigator output snapshot (1 entry, call 4).
- `tests/snapshots/loop/navigate/start/expected.json`: updated the navigator output snapshots (5 entries, calls 0, 1, 3, 7, 8).
- `tests/cli.rs`: in `loop_navigator_role_text_and_docs`, asserted the new point in `loop/roles/navigator.md` and live `blt-loop navigate` output, asserted no other file in `loop/roles/`, `loop/templates/`, or `loop/SKILL.md` contains `After a compaction`, and asserted the new sentence in `loop/README.md`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Exact compaction point in `loop/roles/navigator.md` under `In the talk`, next to the low-context point | `loop/roles/navigator.md:62-66`; asserted by `tests/cli.rs:57346-57349` (`loop_navigator_role_text_and_docs`, passed). |
| Navigator start output has the point | `tests/cli.rs:57472-57475` asserts it in `blt-loop navigate` stdout; `tests/snapshots/loop/navigate/start/expected.json` and `tests/snapshots/loop/navigate/place/expected.json` updated and passed in `loop_prompts` (23/23 passed). |
| No other role text, template, or `SKILL.md` has it; no hook or new command | `tests/cli.rs:57476-57491` checks all other files in `loop/roles/`, `loop/templates/`, and `loop/SKILL.md`; `git grep -il "compaction" -- loop/ tests/snapshots/loop/` returned only `loop/README.md`, `loop/roles/navigator.md`, `tests/snapshots/loop/navigate/place/expected.json`, and `tests/snapshots/loop/navigate/start/expected.json`. Only those 4 files plus `tests/cli.rs` changed (`git status --short`). |
| `dev`, `audit`, `lead`, and `closer` outputs do not have it | `git grep -il "compaction" -- tests/snapshots/loop/dev tests/snapshots/loop/audit tests/snapshots/loop/close` exited 1 (no matches). All 23 `loop_prompts` snapshot tests passed against the compiled binary (`dev/checkout` call 7, `audit/review-checkout` calls 2, 4, 11, `close/branch` call 0). |
| Snapshots updated | `tests/snapshots/loop/navigate/place/expected.json` (1 replacement) and `tests/snapshots/loop/navigate/start/expected.json` (5 replacements); `loop_prompts` passed (23 passed, 0 failed). |
| `loop/README.md` says it in one sentence where it describes the navigator | `loop/README.md:816-820` under `## Navigator`; asserted by `tests/cli.rs:57604` (`loop_navigator_role_text_and_docs`, passed). |
| Navigator note: only line-width wrapping changed from contract text | Flattened diff of `loop/roles/navigator.md:62-66` matches the contract bullet word for word, asserted verbatim in `tests/cli.rs:57346-57349`. |
| README gates pass | See `Checks run` below. |

## Contract notes

None.

## Checks run

- `cargo fmt --check` — exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` — exit 0.
- `cargo test --locked --quiet` — exit 0 (14 passed; 0 passed; 117 passed; 1015 passed, 1 ignored; 23 passed in `loop_prompts`; 0 failed).
- `cargo run --locked -- check` — exit 0 (`Registry: /config/workspace/Billet/.blt`, `registry is clean`).
- `git grep -il "compaction" -- loop/ tests/snapshots/loop/` — exit 0, matched only `loop/README.md`, `loop/roles/navigator.md`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`.
- `git grep -il "compaction" -- tests/snapshots/loop/dev tests/snapshots/loop/audit tests/snapshots/loop/close` — exit 1 (no matches).
- `git grep -il "After a compaction" -- ':!.blt'` — exit 0, matched only `loop/roles/navigator.md`, `tests/cli.rs`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b281
Branch: b281-tell-the-navigator-to-start-again-after-a-compaction
Fingerprint: HEAD e5f6f502eaedd8825f9005f1cf57278662be4a50 diff c5e15eebe7b3 untracked e69de29bb2d1
Change: 7ea5c9282221aa0df637fd64fee79faa97e86cb3
Change base: e5f6f502eaedd8825f9005f1cf57278662be4a50
Change tree: 17a71d068faf4d1d1064720190f116851174824c
