# Audit: B96, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B96` printed: `Code: matches the handoff (HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 89cbd5a40862 untracked 618639b583dd)`. I read `git diff main` in `/config/workspace/Billet-b96` and the new file `packaging/notes/v1.5.0.md`.

The header has no `Contract notes:` line; the handoff says "None in the header". No finding for this.

## Findings

No new findings of my own. I reproduced all three findings of report 2 (see `decision.md`):

- 2-1: `blt show B96` has the owner note (18:20:00, before the handoff at 18:24:05): release 1.4.4, notes for 1.4.4. `ls packaging/notes/` in the worktree: `v1.5.0.md`, no `v1.4.4.md`. `.github/workflows/release.yml:132` uses only `packaging/notes/$GITHUB_REF_NAME.md`. `Cargo.toml:3` is `1.4.3`.
- 2-2: mutant reproduced (below).
- 2-3: `git diff -U0 main -- SPEC.md README.md | grep '^+[^+]' | awk ...`: new lines of 90 and 88 characters in `SPEC.md`; main `SPEC.md` has 10 lines over 80, the worktree 12.

## Verified claims

Gates, run by me in the worktree:
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 12 unit, 220 cli passed, exit 0.

Contract points:
- New key of ten characters: `src/ident.rs:123` (`{:010x}`, mask `0xff_ffff_ffff`), `src/issue.rs:89-96` read. Probe: new `blt` in a temporary registry, two `add`: files `354d85c2c2.md`, `8a6095a76c.md`; `dep add B2 B1`, `check` "registry is clean", `list` right. Mutant: mask `0x00ff_ffff` with `{:010x}`: `cargo test -q --lib ident` 1 passed, `cargo test -q --test cli -- new_issues_get_ten_character_keys` 1 passed. Not caught: finding 2-2.
- Six-character keys stay valid, both lengths in one registry and in `depends_on`: mutant `valid_key` accepts only length 10: `registry_with_both_key_lengths_works_in_every_command` and `depends_on_takes_both_key_lengths` failed. Caught.
- Other lengths invalid: report 2 made a mutant (length 11 accepted), caught. I read `src/issue.rs` unit test lists (lengths 5, 7, 8, 9, 11, 10 with all digits, 10 with upper case). No mutant of my own: one condition, covered by the two mutants.
- Only `valid_key` checks key shape: `grep -rnIE '\{6\}|len\(\) ?== ?6|06x|\[0-9a-f\]' src loop` finds only `src/issue.rs:90`. `loop/bin/loop` takes keys from `blt` JSON (`.key`, line 168) and paths (`${archive_path##*/}`), so it takes both lengths.
- No file renamed: no rename in `git diff main --stat`.
- Older blt: `git grep 'fn valid_key'` on every tag: v1.2.0 to v1.4.3 `key.len() == 6`; v1.0.0, v1.1.0 `valid_root_key` with `stem.len() == 6`. So every older version refuses a ten-character key. The behavior (skip with a warning, no change to files) I did not probe; report 2 probed v1.4.3 with `md5sum -c`.
- SPEC, README, help: diffs read; text is Basic English. Version and wrapping: 2-1, 2-3.

## Not verified

- What v1.0.x to v1.3.x do with a file with a ten-character key (skip or stop): a probe with a build of `v1.3.1` and `v1.0.0` confirms. The release notes say "and older", so this matters only if the text stays.
- `cargo +1.89 test --locked` (MSRV): not run by me; the handoff says it passed.
