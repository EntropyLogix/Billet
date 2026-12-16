# Handoff: B169, round 01

## Summary

The untracked part of the fingerprint now hashes the target of each untracked symlink as Git stores it. A target change changes the fingerprint, and `close` refuses it.

## Changes

- `src/loop/fingerprint.rs`: Git still lists untracked paths. When an untracked path is a symlink, read its target from the working tree and hash the target bytes with `git hash-object --stdin`. Remove the old empty-blob fallback for symlinks.
- `tests/cli.rs`: update `fp_expected` to hash symlink targets. Add a target change check to `loop_fingerprint_warns_about_untracked_code`. Add the accept, refused close, restore, and finished close case to `loop_closer_main_rejects_changed_code_despite_a_forward_move`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| The untracked part counts the target of each untracked symlink as Git stores it. | `src/loop/fingerprint.rs:140-168` uses `symlink_metadata`, `fs::read_link`, and `git hash-object --stdin` on `path_bytes(&target)`. `tests/cli.rs:45099-45114` does the same in `fp_expected`. |
| A change of symlink target changes the fingerprint. | `tests/cli.rs:45191-45205`: change `node_modules` target from `deps` to `other`; `assert_ne!(o.stdout, first_link_fp)` and fingerprint equals `fp_expected`. |
| Use Git commands to list untracked paths; read the link target from the working tree. | `src/loop/fingerprint.rs:115-130` keeps `git ls-files -z --others --exclude-standard`; `src/loop/fingerprint.rs:140-145` reads the target with `fs::read_link`. |
| The fingerprint line keeps its form. | `src/loop/fingerprint.rs:230-237` builds `HEAD ... diff ... untracked ...` as before. Existing full-line checks pass, for example `tests/cli.rs:45191-45205` and `tests/cli.rs:44891`. |
| Accept a round with an untracked symlink to `../dep-a`; change it to `../dep-b`; fingerprint changes; `close` refuses with the usual `Next:`. | `tests/cli.rs:19146-19179`: `accept` creates round 02 with `dep-link -> ../dep-a`; after the target changes to `../dep-b`, `assert_ne!(changed, recorded)` and `close` refuses with `Next: a person runs blt-loop accept ... --reason TEXT or blt rework ... --reason TEXT`. |
| Restoring `../dep-a` lets `close` finish; the link on main points to `../dep-a`. | `tests/cli.rs:19187-19238`: fingerprint matches `recorded` again; close steps finish; issue is `closed`; `read_link` is `../dep-a`; `ls-tree` mode is `120000`; `show main:dep-link` is `../dep-a`. |
| Tracked symlinks and files keep their fingerprint results. | The diff hash path at `src/loop/fingerprint.rs:105-130` is unchanged; existing tests pass: `tests/cli.rs:44891`, `tests/cli.rs:44934`, `tests/cli.rs:45454`, `tests/cli.rs:45490`, `tests/cli.rs:45556`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass; 662 passed, 1 ignored, 0 failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b169
Branch: b169-count-the-target-of-untracked-symlinks-in-the-fingerprint
Fingerprint: HEAD 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e diff c28996245fa5 untracked e69de29bb2d1
Change: 80bf0193601c6343575bb39a8e66399f8f97229b
Change base: 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e
Change tree: d3ca4a4034b127b7ebb224d33e0d2b494bb1b4fe
