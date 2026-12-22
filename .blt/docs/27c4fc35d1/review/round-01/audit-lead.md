# Audit: B267, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B267`: matches the handoff (HEAD 65db0df diff 802ff2b2a517 untracked e69de29bb2d1). Audited the worktree `/config/workspace/Billet-b267` as a diff against `main` (65db0df); no commits on the branch, all changes are not committed.

## Findings

### lead-1 (P3) A relative `shared` path of another project is named as it is, so the line points to another directory

- Kind: normal use
- Where: `src/loop/config.rs:732` (`LoopFile::other_shared_notes`), `src/loop/config.rs:1366` (`normalize_shared_dir`); used by `src/loop/navigate.rs:2024` (`shared_not_set_line`)
- Problem: the loop file check (`src/loop/config.rs:618`) takes any non-empty text as `shared`, also a relative path. For a project, `path_of` (`src/loop/navigate.rs:776`) reads a relative path from that project's root. `other_shared_notes` keeps the text of another project as it is, so the line names it as DIR, and running the named command in this project reads it from this project's root: a different directory. The person then gets a new, separate shared notebook, not the one the other project uses. Case group "path of another project not made absolute from that project's root": cases `../x`, `x/y`, `.`.
- Reproduce: probe with the binary of the worktree, `HOME` and project in a new temporary directory `$P`, notes made with `blt-loop navigate make` in `$P/proj`, loop file `{"navigator":{"$P/elsewhere/app":{"shared":"../team"}}}`. `blt-loop navigate` printed `Shared notes: not set; ask the person (blt-loop navigate shared ../team or blt-loop navigate shared --no)`. `blt-loop navigate shared ../team` then printed `Shared notes: $P/team` and wrote `$P/team` to the loop file; the other project's directory is `$P/elsewhere/team`.
- Expected: a relative `shared` path of another project is read from that project's root (its key in `navigator`) before it is shown, normalized and deduplicated; the line then names `$P/elsewhere/team` (shown with `~` when under HOME). A test with one relative path of another project shows it.

## Verified claims

Gates, run by me in the worktree:
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0 (14, 0, 98, 971 + 1 ignored, 23, 0, 0 passed). The Windows clippy run in the handoff was not run by me (no Windows target check needed for this audit; see Not verified).

Contract points, checked by reading code and tests and by mutants (copy of the worktree in a temporary directory; only the tests `loop_navigator_shared_not_set_header_line` and `loop_navigator_shared_setup_refusal_config_and_compatibility` run):
- Line after `Notes:` on `navigate` and `navigate load`: `src/loop/navigate.rs:2293`, in `print_start`, the one function for both (one call at `src/loop/navigate.rs:2017`). Tests: `tests/cli.rs:79410` (`format!("{notes_line}{expected_none}")` for `start` and `load`). Mutant m8 (line put before the header) killed.
- Only when notes exist: mutant m2 (drop `State::Ready`) killed (`tests/cli.rs:79400`, `:79404`).
- Not on an invalid loop file (not in contract, but needed: `navigate shared` refuses then): mutant m3 (drop `problems.is_empty()`) killed (`tests/cli.rs:79437`).
- No line when set or refused: mutant m1 (drop `SharedNotes::Missing`) killed (`tests/cli.rs:79497`, `:79506`, and `:79578` in the old test).
- No other projects: `DIR` in the line (`tests/cli.rs:79398`). One directory: named as DIR (mutant m4, one dir shown as `DIR`, killed); quoted with a space (mutant m10, no quote, killed). Two directories: each one time (mutant m5, no dedup, killed; m6, no normalize of `/` at the end and `~`, killed; m7, only the first one, killed; m11, list dropped, killed).
- Own project key is skipped: mutant m9 (do not skip own key) survived. Not a finding: an equivalent mutant. The line shows only when the own entry has no string `shared` (`shared_notes` returns `Path` for a non-empty string, and an empty string makes the loop file invalid), so the own key never adds a directory.
- Role text: `loop/roles/navigator.md:28` says "When the header says `Shared notes: not set`, offer shared notes in your first reply"; the text about the missing section and `config --show` is gone (read the diff; `grep` for `no shared section` and `off (not set)` in `loop/` and `src/instructions.rs` finds nothing). Text point, no mutant.
- Snapshots: `tests/snapshots/loop/navigate/start/expected.json` and `place/expected.json` have the new line 3 times and the new role text 6 times; they pass in the full suite. Documentation: `loop/README.md:812` names the line, the two commands and the directories of other projects. Text points, no mutants.
- Contract notes: the contract has no `Contract notes:` IDs; the handoff says `none`. Nothing missing.

Cases past the handoff:
- files missing, unreadable, not made by the tool, empty: checked by a probe and by tests. No loop file: line with `DIR` (`tests/cli.rs:79408`). Invalid loop file: no line (`tests/cli.rs:79437`). Hand-written loop file with a relative path: lead-1. Loop file with a path that overlaps this project's notes: probe printed it as DIR, and `navigate shared` then refuses with `shared notes overlap the loop file or project notes.` and a `Next:` line; no harm, not a finding.
- a tool or command failing in the middle of a change: not used here, because the change only prints a line; it writes nothing.
- parallel work: not used here, because the line is made from one read of the loop file at start; another navigator writing the loop file at the same time gives the old or the new state, both right.
- the repository: not used here, because the line reads only the loop file, not git; submodules, renames and history do not change it.
- the system: checked by a probe for a path with a space (`'~/my shared'`): `blt-loop navigate shared '~/my shared'` worked, since `path_of` reads `~/` itself, and the line was gone after it. Another OS: `normalize_shared_dir` has a Windows branch; not run (see Not verified). A file system that ignores letter case: probe with `~/Team` and `~/team` lists both; on such a file system they are one directory (see Not verified).
- a run started again or stopped in the middle: not used here, because the line has no state; a new run prints it again from the loop file.

## Not verified

- Windows branch of `normalize_shared_dir` (`\` to `/`, `C:/` kept): needs a run on Windows or a Windows test; the handoff says the Windows clippy run passed, I did not run it.
- On a file system that ignores letter case, two entries `~/Team` and `~/team` are one directory but are named two times. Confirm on macOS or Windows; small effect (the person picks one of two names for the same directory).
