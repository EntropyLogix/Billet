# Handoff: B162, round 01

## Summary

Changed `.blt/.gitattributes` from `* text eol=lf` to `* text=auto eol=lf` so Git keeps binary files under `.blt/` unchanged while text files still check out with LF. `blt init` writes `* text=auto eol=lf`, replaces the exact old line `* text eol=lf` in place (or drops it when the new line is also present), and keeps all other lines. `blt check` accepts `* text=auto eol=lf` and reports the old line or a missing rule with a `blt init` hint.

Note: `main` still has `.blt/.gitattributes` with `* text eol=lf` (the branch leaves `.blt/` untouched). After B162 is merged, run `blt init` on `main` so `cargo run --locked -- check` in CI passes.

## Changes

- `src/store.rs`: added `GITATTRIBUTES_RULE`, `GITATTRIBUTES_LEGACY_RULE`, `split_line_ending`, `gitattributes_has`, and `update_gitattributes`; updated `init` to write `* text=auto eol=lf` and replace `* text eol=lf` in place while keeping other lines; added `gitattributes_update_and_matching_rules` unit test.
- `src/check.rs`: updated `.blt/.gitattributes` check to accept `* text=auto eol=lf`, report `* text eol=lf` (`old line ...`), report a missing rule, and point to `blt init`.
- `src/commands.rs`: added `"init"` entry in `command_details` naming `* text=auto eol=lf` and `* text eol=lf`.
- `SPEC.md` and `README.md`: updated `.blt/.gitattributes`, `blt init`, and `blt check` documentation for `* text=auto eol=lf`.
- `tests/cli.rs`: expanded `crlf_and_gitattributes_are_reported_and_repaired` and added cross-platform `gitattributes_preserves_binary_docs_and_normalizes_text`.
- `tests/snapshots/loop/`: updated `.blt/.gitattributes` file expectations and resulting `report-owner` blob OIDs in `receive/take-accepted/expected.json`, `receive-audit/accepted-and-cache/expected.json`, and `receive-audit/workflow/expected.json`, plus deterministic init commit SHAs in `archive/lifecycle/recipe.json`, `close/branch/recipe.json`, `close/branch-gates/recipe.json`, `close/main/recipe.json`, and `close/main-gates/recipe.json`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Rule becomes `* text=auto eol=lf` (text gets LF, binary unchanged) | `src/store.rs:59-61`; `tests/cli.rs:395-475` (`gitattributes_preserves_binary_docs_and_normalizes_text` passes) |
| `blt init` writes new line, replaces `* text eol=lf` in place, keeps other lines | `src/store.rs:76-109,641-652`; `src/store.rs:1245-1321` (`gitattributes_update_and_matching_rules` passes); `tests/cli.rs:226-380` (`crlf_and_gitattributes_are_reported_and_repaired` passes) |
| `blt check` accepts new line and reports old line with `blt init` fix | `src/check.rs:742-774`; `tests/cli.rs:305-380` (`crlf_and_gitattributes_are_reported_and_repaired` passes) |
| Help, `SPEC.md`, and `README.md` name the new rule | `src/commands.rs:1437-1439`; `SPEC.md:645-652`; `README.md:434-436`; `tests/cli.rs:381-392` and `tests/cli.rs:7367` (`every_command_contract` passes) |
| Done when 1: commit and check out binary file with CR LF and NUL bytes in `.blt/docs/` byte for byte after `blt init` | `tests/cli.rs:395-475` (`gitattributes_preserves_binary_docs_and_normalizes_text` commits `.blt/docs/{key}/shot.jpg` with NUL, CR LF, lone LF, and non-UTF8 bytes plus `note.txt` with CR LF under `core.autocrlf=true`, verifies `git cat-file` and `git checkout` byte-for-byte for binary and LF for text/issue, and shows `* text eol=lf` breaks `legacy.jpg`) |
| Done when 2: tests for `blt init` changing old line, keeping other lines, and `blt check` on old and new files | `src/store.rs:1245-1321`; `tests/cli.rs:305-380` (passes) |
| Done when 3 (Linux): README gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked -q` (571 passed, 0 failed, 1 ignored), and `cargo +1.89 test --locked -q` (571 passed, 0 failed, 1 ignored) all pass on Linux |
| Done when 3 (Windows): README gates pass on Windows | Not verified locally (Linux host). Cross-checked compile with `cargo check --locked --tests --target x86_64-pc-windows-msvc` and `cargo check --locked --target aarch64-pc-windows-msvc` (both pass); full Windows runtime gates need CI or a Windows host |

## Contract notes

(none)

## Checks run

In `/config/workspace/Billet-b162`:

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo check --locked --tests --target x86_64-pc-windows-msvc`: exit 0
- `cargo check --locked --target aarch64-pc-windows-msvc`: exit 0
- `cargo test --locked -q`: exit 0, wall time `74.99s` (14 lib, 45 `blt-loop` bin, 490 `tests/cli.rs` + 1 pre-existing ignored `loop_fixture_json`, 22 `tests/loop_prompts.rs`; 571 passed, 0 failed, 1 ignored)
- `cargo +1.89 test --locked -q`: exit 0, wall time `94.12s` (14 lib, 45 `blt-loop` bin, 490 `tests/cli.rs` + 1 pre-existing ignored `loop_fixture_json`, 22 `tests/loop_prompts.rs`; 571 passed, 0 failed, 1 ignored)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b162
Branch: b162-keep-binary-files-in-blt-from-line-end-changes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 4fa97f307e98 untracked e69de29bb2d1
