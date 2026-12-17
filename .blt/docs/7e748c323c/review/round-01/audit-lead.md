# Audit lead: B167, round 01

Code: matches the handoff (HEAD b0fdab17, diff 221556f4d623).

## Findings

None.

## Verified claims

- Git commands, not files: the diff against the merge base removes the `config.worktree` copy from `commit_apply` and adds `worktree_config_args` (`src/loop/archive.rs:1204`). Read.
- Same settings, same result: `cargo test --locked --quiet --test cli loop_archive` ran 39 tests, all passed. This includes `loop_archive_commit_uses_linked_worktree_config` (author, committer, hook marker, subject, parent, tree, blob, main unchanged).
- Gates: not rerun; the handoff reports fmt, clippy and the full suite at exit 0. The archive tests I ran pass.
- Mutants, in a copy under `tmp/`, run only the linked-worktree test. All were caught:
  - M1: empty config args. Test failed.
  - M2: no config args on `git commit`. Test failed.
  - M3: extension flag always treated as off. Test failed.
- Probe, format of `git config --worktree --includes -z --get-regexp '^'`: scratch repo with a value containing `=`, a multi-line value, a valueless key and an include. Output is `key\nvalue\0` and `key\0`, and the include is listed. This matches the parser, which skips `include` and `includeif`.
- Case list (first round):
  - files missing/unreadable/empty: not used here, because the code no longer reads the file. Git reads it. A probe with an empty config output returns no args (code path exit 1).
  - tool failing in the middle: not used here, because `candidate` returns `None` on any config read failure before any change; the temporary directory is the only state.
  - parallel work: not used here, because the config is read per run from the worktree and nothing is shared.
  - submodules, renames, long histories: not used here, because the change does not touch the history or the tree.
  - another OS, case-insensitive file system: not used here, because section names are compared with `eq_ignore_ascii_case` and the code uses no paths. Windows is not probed.
  - run started again or stopped: not used here, because the config read happens before the temporary Git directory change.
- Contract notes: the handoff has none, so no finding.

## Not verified

- Another git version than 2.43.0, and Windows. A run on them would confirm.
