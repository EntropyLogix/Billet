# Handoff: B96, round 03

## Summary

Fixes for D1 and D2 of round 02. The key test now checks all ten hex
positions. The 1.4.4 notes warn about the hint of an older `blt check`.

## Changes

- D1: `src/ident.rs` test `new_keys_use_all_forty_bits`: `seen` has ten flags, one per hex position; each must be not `0` in at least one of 200 keys.
- D2: `packaging/notes/v1.4.4.md`, section "Older blt": new paragraph on the hint of `blt check` 1.4.3 and older.
- No contract point changed. Product code not changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 real code | `cargo test --locked -q --lib new_keys`: 2 passed |
| D1 mutant `0x0f_ffff_ffff` | Copy in `tmp/`, line `src/ident.rs:123` is `format!("{:010x}", h.finish() & 0x0f_ffff_ffff)`. Same command: `new_keys_use_all_forty_bits` FAILED, `left: [false, true, true, true, true, true, true, true, true, true]` |
| D1 mutant `0x00ff_ffff` | Same way. FAILED, `left: [false, false, false, false, true, true, true, true, true, true]` |
| D1 round-01 type mutant `0xffff_ffff` (32 bits) | Same way. FAILED, `left: [false, false, true, ...]` (the round-01 mutant itself is not known to me; this is the 32-bit mask) |
| D2 text | `packaging/notes/v1.4.4.md`: "`blt check` of 1.4.3 and older gives the hint "fix the file or restore it from / version control". This hint is wrong for such a file. Do not edit or restore / it. Install `blt` 1.4.4 or later." Longest line is 78 characters. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --locked`: 13 unit, 220 cli tests passed
- Not run: `cargo +1.89 test --locked` (only a test and a notes file changed since round 02, where it passed); `cargo package --locked` (release gate)
- Copies and target dir of the mutants in `tmp/` deleted.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b96
Branch: b96-use-ten-character-keys-for-new-issues
Fingerprint: HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 3659f6725e6b untracked 552a6cbb4b22
Change: 0499518429ca8ea0eddbf68011d559714a97ef75
