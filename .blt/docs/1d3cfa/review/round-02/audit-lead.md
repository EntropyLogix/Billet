# Audit: B96, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B96` printed: `Code: matches the handoff (HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 7497e581a5c2 untracked c2b535458c76)`. I read the work as `git diff 438df96` in `/config/workspace/Billet-b96` (the merge base; `main` has one later commit, 32992b2, not part of this work) plus the new file `packaging/notes/v1.4.4.md`. I changed nothing in the worktree. The header had no `Contract notes:` IDs, and the handoff says "None in the header".

## Findings

No new findings. I reproduced both findings of report 2 (see "Verified claims"); they are in the decision.

## Verified claims

Gates (run by me in `/config/workspace/Billet-b96`):

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: no output, exit 0.
- `cargo test --locked -q`: 13 unit, 220 cli passed, exit 0.

Previous decision:

- D1: `packaging/notes/v1.4.4.md` read: "needs `blt` 1.4.4 or later, in every copy", "1.4.3 and older", names `v1.0.0`, `v1.3.1`, `v1.4.3` as probed. `README.md:270-271` names 1.4.3 and 1.4.4. `git diff 438df96 --stat` has no `Cargo.toml` and no `v1.5.0.md`.
- D2: `new_keys_use_all_forty_bits` exists (`src/ident.rs`) and passes. Not complete: see report 2, finding 2-1, reproduced below.
- D3: changed lines in `SPEC.md` and `README.md` read; wrapped near 76 characters.

Report 2 findings, reproduced:

- 2-1: copy of the worktree in `tmp/b96r02-lead/mut`, `0x0f_ffff_ffff` at `src/ident.rs:123`. `cargo test --locked -q --lib new_keys`: `2 passed; 0 failed`. `cargo test --locked -q --test cli new_issues_get_ten`: `1 passed`. So no test catches a 36-bit key space.
- 2-2: built `v1.4.3` from `git archive` with `cargo build --locked`. Registry made by the B96 build (`init`, two `add`, `dep add B2 B1`; files `11046acbeb.md`, `74312dddca.md`). 1.4.3 `check`: for each file `invalid issue key "..."` and `hint: fix the file or restore it from version control`, exit 1. 1.4.3 `list`: skips both with a warning. `md5sum -c`: both files OK. B96 `check`: `registry is clean`, exit 0. The notes do not warn about the hint.

Other contract points:

- Both lengths valid, other lengths invalid: `src/issue.rs:89-90` (read). Tests named in "Done when" exist: `tests/cli.rs:20737` `new_issues_get_ten_character_keys`, `:20769` `registry_with_both_key_lengths_works_in_every_command`, `:20830` `depends_on_takes_both_key_lengths`, `:20860` `keys_of_other_lengths_are_invalid`; all pass in the full run.
- No other six-character rule: `grep -rnE '\.\.6\]|== ?6\b|\{6\}|\bsix\b|len\(\) ?[<>=]+ ?6'` over `src/ loop/ site/ tests/ README.md SPEC.md` finds only `src/issue.rs:90` and lines not about keys (`src/commands.rs:2566` headings, `tests/cli.rs:11762` arguments, `README.md:150` archives).
- Help text: `blt help show` prints the rule for both lengths (lines 4-5).

Mutants:

| Mutant | Command | Result |
| --- | --- | --- |
| `0x0f_ffff_ffff` at `src/ident.rs:123` | `cargo test --locked -q --lib new_keys`; `cargo test --locked -q --test cli new_issues_get_ten` | not caught (2-1) |

Points without my own mutants: key length rule and `depends_on` (report 2 mutants M3-M7 caught; I did not repeat them), release notes, README, SPEC, help text (text; checked by reading and by the 1.4.3 probe).

## Not verified

- Behavior of `v1.0.0` and `v1.3.1`: I probed only `v1.4.3`, like report 2. A build and the same probe of those tags would confirm the handoff's claim.
