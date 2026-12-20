# Handoff: B235, round 01

## Summary

Added 3 short Basic English sentences next to the brainstorm rule in
`loop/roles/navigator.md` so the navigator proposes a brainstorm in one line
for a new project or unclear idea and starts it only after a yes. Updated the
two snapshot files that embed `loop/roles/navigator.md`.

## Changes

- `loop/roles/navigator.md`: added 3 sentences to the brainstorm bullet under
  `## In the talk` (lines 50-54).
- `tests/snapshots/loop/navigate/place/expected.json`: updated the embedded
  navigator role text (1 occurrence).
- `tests/snapshots/loop/navigate/start/expected.json`: updated the embedded
  navigator role text (5 occurrences).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| At most 3 short sentences next to the present brainstorm rule in `loop/roles/navigator.md` only | `git diff --stat`: `loop/roles/navigator.md`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json` only; `git diff loop/roles/navigator.md` adds 3 sentences under `## In the talk` right after the `navigate brainstorm` sentence. |
| Propose in one line, start only after a yes, when project is new (no notes and no issues yet; topic: project goal) or idea has unclear problem, goal or choice | `loop/roles/navigator.md` lines 50-54: "Propose a brainstorm in one line when the project is new (no notes and no issues yet; topic: the project goal), or when the person brings an idea whose problem, goal or choice is not clear. Start it only after a yes." |
| Do not propose for a clear, small task, or again for the same idea after a no | `loop/roles/navigator.md` lines 53-54: "Do not propose it for a clear, small task, or again for the same idea after a no." |
| Fixed questions of the work contract unchanged; out of scope untouched (no code, new commands, or `loop/roles/brainstorm.md` changes) | `git diff --stat` lists no code files and no `loop/roles/brainstorm.md`; `loop_navigator_role_text_and_docs` passed in `cargo test --locked --quiet`. |
| Basic English; snapshots updated; README gates pass | `cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked --quiet`: exit 0 (14 + 0 + 78 + 874 + 23 passed, 1 ignored, 0 failed). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --quiet`: passed (exit 0; 14 + 0 + 78 + 874 + 23 passed, 1 ignored, 0 failed).
- `cargo +1.89 test --locked`: not run (not checked if toolchain 1.89 is installed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b235
Branch: b235-let-the-navigator-propose-a-brainstorm-when-an-idea-is-not-clear
Fingerprint: HEAD 3c0c65605432a8c2bb513c36dbdb1a6d5254eacb diff 403ad1616a25 untracked e69de29bb2d1
Change: 8ecef931feba9a6ae5bb3a9304a006d830158e18
Change base: 3c0c65605432a8c2bb513c36dbdb1a6d5254eacb
Change tree: b9a9571cd5cac9b0a5ce425c8db7d134763c57f7
