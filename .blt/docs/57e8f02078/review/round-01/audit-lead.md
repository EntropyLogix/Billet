# Audit: B169, round 01 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 8c59caa, diff c28996245fa5, untracked e69de29bb2d1). Worktree: `/config/workspace/Billet-b169`. No other auditor reports.

## Findings

None.

## Verified claims

- Gates: `cargo fmt --all -- --check` pass; `cargo clippy --locked --all-targets -- -D warnings` pass; `cargo test --locked` pass (all result lines ok, 0 failed).
- Diff read with `git diff HEAD` (`src/loop/fingerprint.rs`, `tests/cli.rs`). Untracked symlinks are listed by `git ls-files --others --exclude-standard`; the target is read with `fs::read_link` and hashed with `git hash-object --stdin`, the same blob Git stores. The old `dangling_link` fallback is removed. The fingerprint line form is unchanged (`src/loop/fingerprint.rs` end of `fingerprint_in`). The diff hash path is untouched, so tracked files and links keep their results.
- Probe (new repo in project `tmp/`, deleted after): link `l -> ../dep-a` gives untracked `bdc404b1661a`; `../dep-b` gives `c0e6bb6d4d88`; restore gives `bdc404b1661a` again. Names with LF (file and link), a link in a subdirectory, a 3000-byte target, and a dangling target all give a fingerprint without error. A link in `.git/info/exclude` is not counted.
- Mutant 1 (target hash replaced by empty input): `loop_fingerprint_warns_about_untracked_code` and `loop_closer_main_rejects_changed_code_despite_a_forward_move` both fail. Caught.
- Mutant 2 (symlink branch disabled): the same two tests fail. Caught.
- Contract point "close refuses, restore lets close finish, link on main is `../dep-a`": covered by the second test above; shown by mutants.
- Contract notes: handoff says `None`; the issue has none.
- First-round cases:
  - files missing, unreadable, empty, not made by the tool: checked by a probe (dangling link, long target); a link that cannot be read returns `None` in checked mode (read at the `Err(_) if checked` arm); not forced.
  - tool failing in the middle: not used here, because the function builds one value and writes nothing; checked mode returns `None` when `git hash-object` fails.
  - parallel work: not used here, because the code is read-only and uses `GIT_OPTIONAL_LOCKS=0` in checked mode.
  - submodules, renames, long histories: not used here, because the change touches only untracked symlink entries from `ls-files`.
  - other OS, case-insensitive file system: not used here, because `read_link` and `path_bytes` are the existing cross-platform helpers; no Windows run was made.
  - run started again or stopped: checked by a probe (the same fingerprint on repeat runs).

## Not verified

- Handoffs recorded before this change that have an untracked symlink get a different fingerprint after upgrade. Confirm only if such an open handoff exists; the result would be a `Code:` change shown, not a wrong accept.
- Windows behavior of `path_bytes` for a link target was not run.
