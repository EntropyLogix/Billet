# Audit: B96, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B96 --extra 2` printed: `Code: matches the handoff (HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 89cbd5a40862 untracked 618639b583dd)`. I read the code in `/config/workspace/Billet-b96` as `git diff` against `main` (438df96), and the new file `packaging/notes/v1.5.0.md`.

## Findings

### 2-1 (P2) Release notes are for 1.5.0, not for 1.4.4

- Where: `packaging/notes/v1.5.0.md` (file name, line 1 of "## Older blt": "1.4.x (1.4.0 to 1.4.3)", last line: "Use `blt` 1.5.0 or later"); `README.md:270-271`.
- Problem: The owner note on B96 (2026-12-05 18:20:00, before the handoff) says: "The release is 1.4.4, not 1.5. Release notes for 1.4.4 must say: a registry with ten-character keys needs blt 1.4.4 or later". The handoff says "The contract names no version" and uses 1.5.0. `.github/workflows/release.yml:132` reads only `packaging/notes/$GITHUB_REF_NAME.md`, so a `v1.4.4` tag does not use `v1.5.0.md`: the release has no note about old versions. The text "1.4.x ... cannot read a ten-character key" is also wrong when 1.4.4 can. `README.md:270` says "`blt` before the release that adds ten-character keys" and names no version.
- Reproduce: `cd /config/workspace/Billet && blt show B96` (Notes); `ls packaging/notes/` in the worktree; `sed -n 130,136p .github/workflows/release.yml`.
- Expected: `packaging/notes/v1.4.4.md`, no `v1.5.0.md`. It says a registry with ten-character keys needs blt 1.4.4 or later, and what 1.4.3 and older do with such a file (as now). README names 1.4.4 or points to the notes without a wrong version.

### 2-2 (P2) No test sees that a new key uses all ten characters

- Where: `src/ident.rs:123`; tests `src/ident.rs:136` (`new_keys_have_ten_characters_and_skip_taken_ones`), `tests/cli.rs` `new_issues_get_ten_character_keys`.
- Problem: Mutant: in a copy, `h.finish() & 0xff_ffff_ffff` changed to `h.finish() & 0x00ff_ffff` (the old mask, new `{:010x}` format). Every key is then `0000` plus six hex digits: ten characters, valid, but 24 bits, the same collision risk that B96 is to remove. The tests do not see it: `cargo test -q --lib ident` 1 passed; `cargo test -q --test cli -- new_issues_get_ten_character_keys registry_with_both depends_on_takes` 3 passed.
- Reproduce: copy the worktree to a temporary directory, make the change above, run the two commands.
- Expected: a test fails when new keys do not use the full ten-character space (for example, among many new keys some first four characters are not `0000`, or the keys have more than 2^24 possible values).

### 2-3 (P3) Lines not wrapped in SPEC and README

- Where: `SPEC.md:136` (88 characters), `SPEC.md:155` (90 characters); `README.md:266` (short line "Behind every handle is a random key that names the").
- Problem: The changed paragraphs were not wrapped again; the rest of the files wrap near 76 characters.
- Reproduce: `git diff -U0 -- SPEC.md README.md | grep '^+' | awk '{print length($0)-1": "$0}' | sort -rn | head`.
- Expected: the changed paragraphs wrapped like the text around them.

## Verified claims

Gates, run by me in the worktree:
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 12 unit and 220 cli tests passed, exit 0. Not run: `cargo +1.89 test`.

Contract points:
- New key of ten characters, lowercase hex, digit first, a letter: `src/ident.rs:123`, `src/issue.rs:89-96` read; test `new_issues_get_ten_character_keys` read (asserts length 10, `valid_key`, digit first, file `.blt/open/KEY.md`, `check`). Probe: new `blt` made keys `27e963e672`, `61b6a44030`. Mutant: see 2-2 (survived).
- Six-character keys stay valid, both lengths in one registry and in `depends_on`: tests `registry_with_both_key_lengths_works_in_every_command` and `depends_on_takes_both_key_lengths` read; the six-character file is closed and moved under its own name; `depends_on` six→ten and ten→six are written and read. `valid_key` is the only key check (`git grep valid_key -- src`: `parse_reference`, issue key and dependency key checks), so all commands take both lengths. No mutant: the change is one length condition, covered by the mutant below.
- Other lengths invalid: mutant `key.len() == 6 || key.len() == 10 || key.len() == 11` in a copy: `keys_references_and_handles` (`src/issue.rs:932`) and `keys_of_other_lengths_are_invalid` (`tests/cli.rs:20871`) failed. Caught.
- No file renamed: no rename in the diff (`git diff --stat`); probe below did not change files.
- Older blt: I built `v1.4.3` (`git archive v1.4.3`) and ran it on a registry made by the new `blt` (two ten-character issues, B2 depends on B1). `list`, `ready`: warning `invalid issue key`, skipped; `check`: reports both, exit 1; `show B1`, `note B1 x`: "issue B1 not found"; `show 27e963e672`: "invalid issue reference"; `add three`: B3; `update B3 --number 1`: "number B1 is already used". `md5sum -c` of both ten-character files: OK after all commands. The handoff claim and the notes text about behavior are right; the version is not (2-1).
- SPEC, README, help: diffs read; `target/debug/blt help show` prints the two new lines. Text is Basic English. Wrapping: 2-3. Version in README: 2-1.
- `blt-loop` reads keys only from paths (`loop/bin/loop:2230` and others: `${archive_path##*/}`), so it takes both lengths.

## Not verified

- `cargo +1.89 test --locked` (MSRV): not run; running it confirms.
- Behavior of blt older than 1.4.0 with ten-character keys: not built; `git grep "len() == 6" v1.3.0 -- src/issue.rs` and a probe with that build confirm.
