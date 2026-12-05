# Audit: B96, round 03 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B96` printed: `Code: matches the handoff (HEAD 438df963a7530a18ab00e9e700e7194ac4a716b5 diff 3659f6725e6b untracked 552a6cbb4b22)`. I read the work as `git diff 438df96` in `/config/workspace/Billet-b96` plus the new file `packaging/notes/v1.4.4.md`. `git status --short` at the end is the same as at the start (6 changed files, 1 untracked). The header had no `Contract notes:` IDs, and the handoff says "None in the header".

## Findings

None.

## Verified claims

Gates (run by me in `/config/workspace/Billet-b96`):

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: no output, exit 0.
- `cargo test --locked -q`: 13 unit, 220 cli passed, exit 0.

Previous decision:

- D1: read `src/ident.rs` test `new_keys_use_all_forty_bits` in the diff: `seen` has ten flags, a flag is set when its position is not `0` in one of 200 keys, then `assert_eq!(seen, [true; 10])`. It passes on the real code (full run). My own mutant (see below) is caught. The handoff mutants `0x0f_ffff_ffff`, `0x00ff_ffff` and `0xffff_ffff` were also run by report 2 with the same results; I did not repeat them.
- D2: `packaging/notes/v1.4.4.md`, section "Older blt", has the paragraph the handoff quotes. The hint text is the same as `git show v1.4.3:src/check.rs` line 275 ("fix the file or restore it from version control"). Longest line 78 characters (awk). Basic English: short sentences, one meaning. No mutant: text only.

Mutants (copy of the worktree in `/config/workspace/Billet/tmp/b96r03-lead`, deleted at the end):

| Mutant | Command | Result |
| --- | --- | --- |
| `h.finish() & 0xff_ff00_ffff` at `src/ident.rs:123` (positions 5 and 6 always `0`) | `cargo test --locked -q --lib new_keys` | caught: `new_keys_use_all_forty_bits` FAILED, `left: [true, true, true, true, false, false, true, true, true, true]` |

Points without my own mutants this round: key length rule and `depends_on` (product code not changed since round 02; report 2 ran mutants again this round, all caught); SPEC, README, help text and release notes (text; read in the diff in round 02, not changed since then except the D2 paragraph).

## Not verified

- `cargo +1.89 test --locked` and `cargo package --locked`: not run by me, the handoff or report 2. Running them would confirm the MSRV and release gates; only a test and a notes file changed since round 02, where the MSRV run passed by the handoff.
- Behavior of `v1.0.0` and `v1.3.1` with ten-character keys: only `v1.4.3` was probed by auditors (round 02). A build of those tags with a ten-character key file would confirm the notes.
