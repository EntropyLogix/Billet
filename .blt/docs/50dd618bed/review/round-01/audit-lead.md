# Audit: B121, round 01 (lead)

## Verdict

changes needed

4 findings (P2 x4), no P1. Gates pass; code matches the handoff.

## Code state

`blt-loop status B121`: matches the handoff (HEAD c4b13672eaf0 diff 28cc85ff7b29). Work is not committed in the worktree; I read `git diff`.

## Findings

### lead-1 (P2) Test does not hold the base-gitlink condition

- Kind: normal use
- Where: `src/loop/close/git.rs` `gitlink_proof`, condition `tip == oid && base != oid`.
- Problem: mutant that drops `&& base.get(path) != Some(oid)` passes all 104 `loop_closer*` tests. No test has a merged gitlink that equals the audited base value (not changed by the audited diff) and differs from main.
- Reproduce: copy of the repo, remove the condition, run `cargo test --locked -q --test cli -- loop_closer`: ok.
- Expected: a test (for example a conflict fix that sets a gitlink back to its base value while main moved it) is refused, or the contract says it is allowed and the condition goes.

### lead-2 (P2) Test does not hold the skip-worktree guard in receive

- Kind: normal use
- Where: `src/loop/receive/take.rs` `set_nested_skip`.
- Problem: mutant that makes `set_nested_skip` return `Ok(true)` without running git passes `loop_receive_takes*` (3 tests). The handoff names this guard as what keeps the nested checkout unchanged, but no test needs it.
- Reproduce: add `if true { return Ok(true); }` at the start of `set_nested_skip`; run `-- loop_receive_takes`: ok.
- Expected: a test fails without the guard, or the guard is shown to be needless.

### lead-3 (P2) Test does not hold the overlap refusal in receive preflight

- Kind: normal use
- Where: `src/loop/receive/preflight.rs` nested branch (`overlap && !all_paths.iter().all(... path_inside_root)`).
- Problem: with the condition replaced by `false`, all 67 `loop_receive*` tests pass. No test has a pull request path that overlaps a nested root but is not inside it (for example a file with the name of the root); it must stop as in 1.5.0.
- Expected: a test for that refusal.

### lead-4 (P2) Test does not hold the issue-key guard for a nested root

- Kind: normal use
- Where: `src/loop/receive/preflight.rs` `if key ... pr_keys.contains(key)` in the nested branch.
- Problem: with the condition replaced by `false`, all `loop_receive*` tests pass.
- Expected: a test where a nested root with an issue key of the pull request stops, or removal of the guard with a reason.

## Verified claims

- Gates: `cargo fmt --check`, `cargo clippy --locked -q --all-targets -D warnings`, `cargo test --locked -q`: all pass (14, 60, 635 + 1 ignored, 23).
- Mutants (copy in project tmp, deleted after):
  - gitlink proof never refuses (git.rs): caught by `loop_closer_conflict_fix_that_adds_a_gitlink_hands_off_to_person`.
  - no gate run on a main move with a submodule: caught by `loop_closer_main_runs_the_gates_on_a_forward_move_with_a_submodule`.
  - `main_moved_gitlinks` always true: caught by `loop_closer_main_refuses_a_forward_move_with_an_unproved_gitlink`.
  - proof ignores main: caught (3 tests).
  - proof ignores the audited tip: caught (2 tests).
  - base condition dropped: NOT caught (lead-1).
  - roots empty in receive: caught (3 tests).
  - skip-worktree off: NOT caught (lead-2).
  - overlap refusal off: NOT caught (lead-3).
  - key guard off: NOT caught (lead-4).
  - fingerprint nested off: caught by `loop_accept_lists_an_untracked_nested_repository`.
- First-round cases:
  - files missing/unreadable/empty: not used here, because the diff reads git objects only; `gitlinks` returns `Failed` on a git error and close refuses (read in code, not probed).
  - failing in the middle: not used here, because I could not stop a run between seed and merge; see Not verified.
  - parallel work (main moved): checked by the `loop_closer_main_*` tests and mutants 2 and 3.
  - submodules, nested checkouts: checked by the mutants above and the real-repository tests.
  - other OS, case-insensitive file system, long paths: not used here, because Linux only.
  - run started again: not used here, because the diff adds no state file.

## Not verified

- Run stopped between `seed_nested_for_merge` and `set_nested_skip(false)` in `receive`: the index would keep seeded entries with skip-worktree. Confirm by killing `blt-loop receive` there and reading `git ls-files -v` in main.
- `clean_seeded_paths` runs `update-index --force-remove` on seeded paths when the merge fails; if main already tracked such a path, its index entry is removed. Confirm with a nested root whose files are also tracked in main.
- Other git versions: the handoff shows Rust 1.89 only.
