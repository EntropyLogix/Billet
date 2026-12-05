# Handoff: B96, round 01

## Summary

New issues get a ten-character key. Keys of six characters stay valid. Keys of
any other length are invalid. Docs, help and release notes say it.

## Changes

- `src/issue.rs`: `valid_key` accepts length 6 or 10. The other rules are the same.
- `src/ident.rs`: `new_issue_id` makes 40 bits (`{:010x}`), retries values of the wrong shape and local collisions. New unit test.
- `src/commands.rs`: `blt help show` has details on the key forms.
- `SPEC.md`, `README.md`: the key rule, six-character keys stay, other lengths invalid.
- `packaging/notes/v1.5.0.md`: new. What 1.4.x does with a ten-character key.
- `tests/cli.rs`, unit tests in `src/issue.rs` and `src/ident.rs`.
- The contract names no version for the release notes. I used `v1.5.0` (new feature); if the release is another version, rename the file.
- Help text: `blt help show` only. Other commands show `ID` with no details; I did not repeat it.
- No file is renamed. `Cargo.toml` version is not changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| New issue gets a ten-character key | `tests/cli.rs:20737` `new_issues_get_ten_character_keys`: 24 adds, each key has length 10, `valid_key`, digit first, a letter, lowercase hex, unique, file `.blt/open/KEY.md`, `check` passes. Unit: `src/ident.rs:136` |
| Registry with both lengths | `tests/cli.rs:20769` `registry_with_both_key_lengths_works_in_every_command`: `check`, `list`, `show` by key and by handle, `ready`, `add`, `claim`, `note`, `unclaim`, `close` on both lengths |
| `depends_on` with both lengths | `tests/cli.rs:20830` `depends_on_takes_both_key_lengths`: `dep add`/`dep rm` both ways, file content, readiness; also the dependencies in the mixed test |
| Key of wrong length | `tests/cli.rs:20860` `keys_of_other_lengths_are_invalid`: lengths 5, 7, 8, 9, 11, 13 refused by `show`; file with a bad key, and bad `depends_on` key, reported by `check` (`invalid issue key`, `invalid dependency key`). Unit: `src/issue.rs:903` |
| No existing file renamed | No code renames. The mixed test keeps the six-character file names. |
| Older blt (1.4.x) | Built `v1.4.3` in a temporary directory and ran it on a registry with ten-character files. `valid_key` is `len() == 6` in v1.4.0 to v1.4.3 (`git grep`). Result: `list`, `ready`, `check` skip such a file with a warning (`invalid issue key`); a six-character issue that depends on a ten-character key is skipped too (`invalid dependency key`); `show`/`claim`/`note`/`update` of it say "not found" or "invalid issue reference"; `add` gives a fresh number (B4 after B3, unreadable files counted); `release` seals nothing from them. md5 of every ten-character file was the same before and after every old command. No data lost. Written in the release notes. |
| Needed version | Notes say 1.5.0 or later. This is my assumption of the next version; a person sets it at release. |
| SPEC, README, help | `SPEC.md` key rule and the command-forms rule; `README.md` key paragraph; `blt help show` (run with the built binary: shows the new lines) |
| Gates | See Checks run |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --locked`: 12 unit, 220 cli tests passed
- `cargo +1.89 test --locked`: same, passed
- Not run: `cargo package --locked` (release gate, not in the Development section)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b96
Branch: b96-use-ten-character-keys-for-new-issues
Fingerprint: HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 89cbd5a40862 untracked 618639b583dd
