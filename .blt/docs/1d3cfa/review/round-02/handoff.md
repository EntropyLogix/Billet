# Handoff: B96, round 02

## Summary

Fixes for D1, D2, D3 of round 01. Release notes are for 1.4.4. A new test
checks that new keys use all 40 bits. Changed text is wrapped.

## Changes

- D1: `packaging/notes/v1.5.0.md` renamed to `packaging/notes/v1.4.4.md` (no `v1.5.0.md` left). Text: a registry with ten-character keys needs `blt` 1.4.4 or later, in every copy; "1.4.3 and older" skip such files, lose no data. Names the versions probed. `README.md` key paragraph names 1.4.3 and 1.4.4.
- D2: `src/ident.rs` new unit test `new_keys_use_all_forty_bits`.
- D3: `SPEC.md` (key rule, command forms) and `README.md` (key paragraph) wrapped.
- `Cargo.toml` not changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 file name | `ls packaging/notes/`: `v1.4.0.md v1.4.1.md v1.4.2.md v1.4.3.md v1.4.4.md`; no `v1.5.0.md` |
| D1 no 1.5 text | `grep -rn '1\.5' packaging/notes/v1.4.4.md README.md SPEC.md`: no output |
| D1 versions probed | Built `v1.0.0`, `v1.3.1`, `v1.4.3` from `git archive` in `tmp/`. In each, a registry with a ten-character issue file, a six-character issue that has the ten-character key in `depends_on`, and a plain six-character issue. In all three: `list` and `ready` skip both files with a warning (`invalid issue key`, `invalid dependency key`); `check` exits 1 and reports both; `show`, `claim`, `note`, `update`, `close` of the ten-character issue say "issue B3 not found"; `show 5a3f35c9e1` says `invalid issue reference`; the plain issue shows fine; `add` gives B6 after B5 (skipped files counted). md5 of the two files was the same before and after all commands. Same result in all three. Other versions not probed; the notes say so. Probe files deleted. |
| D2 test | `src/ident.rs` `new_keys_use_all_forty_bits`: 200 keys; each of the 5 bytes of the key is non-zero in at least one key. Passes on the real code. |
| D2 mutant | Copy in `tmp/mut`: `h.finish() & 0x00ff_ffff` at `src/ident.rs:123` (with `{:010x}`). Command `cargo test --locked -q --lib new_keys` in the copy. Result: `new_keys_use_all_forty_bits` FAILED, `left: [false, false, true, true, true]`, the other test passed. Copy deleted. |
| D3 width | `git diff -U0 main -- SPEC.md README.md \| grep '^+[^+]' \| awk '{print length($0)-1}' \| sort -rn \| head -1` prints 74 |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --locked`: 13 unit, 220 cli tests passed
- `cargo +1.89 test --locked`: same, passed
- Not run: `cargo package --locked` (release gate, not in the Development section)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b96
Branch: b96-use-ten-character-keys-for-new-issues
Fingerprint: HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 7497e581a5c2 untracked c2b535458c76
