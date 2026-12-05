# Audit: B96, round 03 (2)

## Verdict

no findings

## Code state

`blt-loop audit B96 --extra 2` printed `Code: matches the handoff (HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 3659f6725e6b untracked 552a6cbb4b22)`. Read in `/config/workspace/Billet-b96`. `git status --short` at the end is the same as at the start (6 changed files, `packaging/notes/v1.4.4.md` untracked).

## Findings

None.

## Verified claims

- D1 (round 02): read `src/ident.rs` test `new_keys_use_all_forty_bits`: `seen` has ten flags, one per position; a flag is set when the character is not `0`; `assert_eq!(seen, [true; 10])`. Real code: `cargo test --locked -q --lib new_keys`: 2 passed; run 30 times in a copy: 0 failures.
- D1 mutants (copy in `tmp/`, deleted; command `cargo test --locked -q --lib new_keys`), all at `src/ident.rs:123`:
  - `& 0x0f_ffff_ffff`: FAILED, `left: [false, true, true, true, true, true, true, true, true, true]`.
  - `& 0x00ff_ffff`: FAILED, `left: [false, false, false, false, true, true, true, true, true, true]`.
  - `& 0xffff_ffff` (32 bits): FAILED, `left: [false, false, true, ...]`.
  - `(h.finish() & 0xff_ffff) << 16` (my own: last four positions always `0`): FAILED, `left: [..., false, false, false, false]`.
- Mutants of the key rule in `src/issue.rs` (not changed this round; run again past the handoff):
  - `valid_key` with `key.len() >= 6 && key.len() <= 10`: `--test cli keys_of_other_lengths` FAILED; `--lib keys_references` FAILED.
  - `valid_key` with only `key.len() == 10`: `--test cli registry_with_both` FAILED.
  - `src/issue.rs:268` with `!valid_key(dep) || dep.len() != 6`: `--test cli depends_on_takes_both` FAILED.
- D2 (round 02): `packaging/notes/v1.4.4.md`, section "Older blt", has the paragraph the handoff quotes. The hint text is the same as `git show v1.4.3:src/check.rs` line 275 ("fix the file or restore it from version control"), and by that code it is the hint for every file that `read_issue_file` cannot read, so also for a file with a ten-character key. Longest line 78 characters (awk); 1.4.3 notes: 77. Basic English: short sentences, one meaning. No mutant: text only.
- Gates (run by me in the worktree): `cargo fmt --all -- --check`: exit 0; `cargo clippy --locked --all-targets -- -D warnings`: exit 0; `cargo test --locked`: 13 unit, 220 cli passed.
- Contract points without a new mutant this round: SPEC, README and help text (text, read in the diff: they say ten characters for new keys, six stay valid, other lengths invalid); release notes on older `blt` (text, see D2).

## Not verified

- `cargo +1.89 test --locked` and `cargo package --locked`: not run by me (the handoff did not run them either). Running them would confirm the MSRV and release gates.
- Behavior of `v1.0.0` and `v1.3.1` with ten-character keys: I read only the 1.4.3 hint code; a build of those tags with a ten-character key file would confirm the notes.
