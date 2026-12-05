# Audit: B96, round 02 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B96 --extra 2` printed: `Code: matches the handoff (HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 7497e581a5c2 untracked c2b535458c76)`. I read the work as `git diff main` in `/config/workspace/Billet-b96` (merge base is `main` HEAD 438df96) plus the new file `packaging/notes/v1.4.4.md`. I changed nothing in the worktree.

## Findings

### 2-1 (P2) The 40-bit test does not catch a 36-bit key space

- Where: `src/ident.rs:155-167` (`new_keys_use_all_forty_bits`), product line `src/ident.rs:123`.
- Problem: The test checks each byte (two hex characters) for a value other than `00`. A key space that loses the top four bits still passes, because the first byte is then `0X`, not `00`. D2 asks for a test that fails when new keys do not use the full 40-bit space; a 36-bit space has 16 times more collisions, which is the risk the contract is about.
- Reproduce: In a copy of the worktree, change `0xff_ffff_ffff` to `0x0f_ffff_ffff` at `src/ident.rs:123` (format stays `{:010x}`). Run `cargo test --locked -q --lib new_keys`. Result: `test result: ok. 2 passed; 0 failed`. Every new key then starts with `0`.
- Expected: A test that fails for this mutant: for example, each of the ten hex positions is not `0` in at least one of the generated keys. The decision's mutant (`0x00ff_ffff`) must still fail it.

### 2-2 (P3) Release notes do not warn about the hint of an older `blt check`

- Where: `packaging/notes/v1.4.4.md:8-13`.
- Problem: The notes say 1.4.3 and older lose no data and do not change the file. That is true of the program, but its `check` tells the person to change or revert the file: `hint: fix the file or restore it from version control`. A person who follows the hint on a ten-character key file loses that issue, or its `depends_on` entry. The contract asks that an older `blt` "must not lose data" and that the notes say what 1.4.x does with such a file; the hint is part of what it does.
- Reproduce: Build `v1.4.3` (`git archive v1.4.3`, `cargo build --locked`). In a registry made by the B96 build, with a ten-character issue file and a six-character file whose `depends_on` has a ten-character key, run the 1.4.3 `blt check`. Output for each file: `invalid issue key "347058b51e"` or `invalid dependency key "347058b51e"`, then `hint: fix the file or restore it from version control`, exit 1.
- Expected: The notes say that this hint of 1.4.3 and older is wrong for ten-character keys: do not edit or restore such a file; install 1.4.4 or later.

## Verified claims

Gates (run by me in `/config/workspace/Billet-b96`):

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 13 unit, 220 cli passed, exit 0.
- `cargo +1.89 test --locked -q`: 13 unit, 220 cli passed, exit 0.

Previous decision:

- D1: `ls packaging/notes/` shows `v1.4.0.md` to `v1.4.4.md`, no `v1.5.0.md`. `grep -rn '1\.5' packaging/notes/v1.4.4.md README.md SPEC.md`: no output. The notes say "needs `blt` 1.4.4 or later, in every copy", "1.4.3 and older", and name the versions probed (`v1.0.0`, `v1.3.1`, `v1.4.3`). `README.md:266-272` names 1.4.3 and 1.4.4. `Cargo.toml` is not in `git diff --stat main`. I built `v1.4.3` and probed it (only that version): `list --status all`, `ready` skip ten-character files with a warning; `check` exits 1 with `invalid issue key`; `show`/`update B1` say `issue B1 not found`; `update KEY`, `dep add B4 KEY` say `invalid issue reference`; `release 9.9` skips the closed ten-character issue (`nothing sealed`); `add` gives B4 after B1-B3; a six-character file with a ten-character `depends_on` is skipped with `invalid dependency key`. `md5sum -c` of all files: OK after every command. So the notes are right, except 2-2.
- D2: test exists and passes; decision mutant confirmed (M2 below). Not complete: see 2-1.
- D3: the width command from the decision prints 74 (≤ 80).

Other contract points:

- Six-character keys valid everywhere, other lengths invalid: `src/issue.rs:89-90`; `parse_reference` and `reference_syntax` (`src/issue.rs:111-123`) use `valid_key`; `depends_on` check at `src/issue.rs:268`. Probe with the B96 build: `check` is clean with a six- and a ten-character issue and a docs directory for each; orphan `.blt/docs/9abcdef012` and `.blt/docs/9abcdef01` are both reported; `dep add` with a ten-character key works; MCP `show` with a ten-character key returns the issue.
- `blt-loop` takes the key from `blt show --json` (`loop/bin/loop:168`) and has no length rule; `grep` of `loop/`, `site/`, `src/` finds no other six-character rule.
- SPEC (`SPEC.md:131-139`, `156-159`), README and `blt help show` (`src/commands.rs:1410-1412`) say the new rule, in Basic English.
- Tests named in "Done when": `new_issues_get_ten_character_keys`, `registry_with_both_key_lengths_works_in_every_command`, `depends_on_takes_both_key_lengths`, `keys_of_other_lengths_are_invalid` (`tests/cli.rs:20736-20919`), and the unit test `keys_references_and_handles`.

Mutants (copy of the worktree in a temporary directory, own target directory):

| Mutant | Command | Result |
| --- | --- | --- |
| M1 `0x0f_ffff_ffff` at `src/ident.rs:123` | `cargo test --locked -q --lib new_keys` | not caught: 2-1 |
| M2 `0x00ff_ffff` at `src/ident.rs:123` | same | caught: `new_keys_use_all_forty_bits`, `left: [false, false, true, true, true]` |
| M2b `0xffff_ffff` at `src/ident.rs:123` | same | caught: `left: [false, true, true, true, true]` |
| M3 `{:06x}` with `0x00ff_ffff` | `cargo test --locked -q --test cli new_issues_get_ten_character_keys` | caught: `left: 6` |
| M4 `valid_key` takes only 10 | `cargo test --locked -q --test cli -- registry_with_both depends_on_takes` | caught: both failed |
| M5 `valid_key` takes 6 to 10 | `cargo test --locked -q --test cli keys_of_other_lengths` | caught |
| M6 `depends_on` takes only 6 (`src/issue.rs:268`) | `cargo test --locked -q --test cli -- depends_on_takes registry_with_both` | caught: both failed |
| M7 issue key takes only 10 (`src/issue.rs:242`) | same | caught: both failed |

No mutants for: release notes, README, SPEC, help text (text; checked by reading and by the 1.4.3 probe).

## Not verified

- Behavior of `v1.0.0` and `v1.3.1` with ten-character keys: I probed only `v1.4.3`. A build and the same probe of those tags would confirm the handoff's claim.
- Uppercase ten-character keys (`show 50A8FB8696`) are refused as `invalid issue reference`. Six-character keys in uppercase were refused before too (`1ABCDE` in `keys_references_and_handles`), so I count this as no change; the contract does not say.
