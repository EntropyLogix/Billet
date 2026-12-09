# Audit: B151, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B151`: matches the handoff (HEAD 007678106522ab08af505a9d81697e20ad2ea626 diff a150ed316799 untracked e69de29bb2d1). After the audit, `git status --short` in the worktree shows only the three files of the handoff, and `loop/bin/loop` is equal to the copy I took at the start.

## Findings

### lead-1 (P2) A clean rebase of the same change is still refused

- Where: `loop/bin/loop:1497` (`moved_tree`), `loop/bin/loop:1511` (`same_change`)
- Problem: `moved_tree` uses `git apply --3way --cached` on a diff with 3 lines of context. This also depends on how git draws the diff, so the contract point "does not depend on how git draws the diff" is not met:
  - Forward way: when the plain apply fails, the 3-way fallback of `git apply` merges with the default (myers) algorithm and gives a conflict, but `git rebase` (ort, histogram) has no conflict. Then `same_change` refuses.
  - Back way: the plain apply of BASE..TIP to the Change base tree finds the context of repeated lines at another offset, applies "cleanly" in the wrong place, and the tree is not the accepted tree. Then `same_change` refuses.
- Reproduce: a probe (functions of `loop/bin/loop` taken as they are, a handoff with `Fingerprint:`, `Change:`, `Change base:`, `Change tree:` lines made by `change_of` and `code_tree`) did: commit base `code.txt`; branch `feat` with the change; `main` with its own change; `git rebase main` on `feat` (git 2.43, no conflict); then `same_change NEW_BASE NEW_TIP`. In 4000 random cases (20-40 lines from `{ } esac a b fi "    esac" "    }"`) there were 3 clean rebases where `git diff -U0 --diff-algorithm=histogram | git patch-id --stable` is equal before and after and the `Change:` hash is different (the case of the issue). 2 of these 3 are refused. Files, as JSON line lists (each line ends with "\n"):
  - Case A (forward way: `git apply --3way --cached` prints "Applied patch to 'code.txt' with conflicts", exit 1):
    - base: `["}", "fi", "esac", "    esac", "esac", "{", "a", "b", "fi", "}", "esac", "esac", "    }", "    esac", "b", "    }", "    esac", "    }", "a", "esac", "    }", "{", "esac", "}", "esac", "    }", "    esac", "{"]`
    - main: `["}", "b", "a", "    esac", "fi", "esac", "    esac", "esac", "{", "a", "b", "fi", "}", "esac", "esac", "    }", "    esac", "b", "    }", "    esac", "    }", "a", "esac", "    }", "{", "esac", "b", "fi", "}", "esac", "    }", "    esac", "{"]`
    - change: `["}", "fi", "esac", "    esac", "esac", "b", "    }", "{", "a", "b", "fi", "}", "esac", "esac", "    }", "    esac", "b", "    }", "    esac", "    }", "a", "fi", "esac", "}", "esac", "    }", "{", "esac", "esac", "esac", "    }", "    esac", "{"]`
  - Case B (back way: the apply puts a `    esac` line 5 lines too early):
    - base: `["    }", "fi", "fi", "a", "}", "    }", "}", "a", "    esac", "a", "{", "}", "b", "a", "esac", "a", "esac", "b", "a", "    esac", "}", "b", "a", "    }", "fi", "b"]`
    - main: `["    }", "fi", "a", "}", "    }", "}", "a", "    esac", "a", "{", "}", "b", "a", "esac", "a", "esac", "b", "a", "}", "b", "a", "    }", "fi", "b"]`
    - change: `["    }", "fi", "fi", "a", "}", "    }", "}", "a", "    esac", "a", "{", "}", "b", "a", "esac", "a", "esac", "a", "}", "a", "a", "b", "a", "    esac", "}", "a", "    }", "fi", "b"]`
- Expected: for each of these cases, `git rebase main` is clean and `blt-loop close` after it reports "the accepted change of round NN, committed by the closer"; a test for each case. A wrong change still refuses (lead-2).

### lead-2 (P2) No test fails when the forward check is dropped

- Where: `loop/bin/loop:1519`; `tests/cli.rs` `loop_closer_refuses_a_rebase_that_adds_or_drops_a_line`
- Problem: mutant M2 (only the back way `moved_tree "$sc_new" "$sc_tip" "$sc_old"` is kept) passes all 85 `loop_closer_` tests. A probe found wrong tips that only the forward check refuses: 3 of 1390 one-line edits of a rebased tip had a different `Change:` hash, a wrong forward tree and a correct back tree. Example: after a clean rebase, the rebased tip with one `esac` line changed to `    esac` (line 41 of `code.txt`). With M2 the closer accepts it.
- Reproduce: in a copy of the repository, replace lines 1519-1520 of `loop/bin/loop` with the back check only; `touch tests/cli.rs`; `cargo test --locked -q --test cli loop_closer_`: 85 passed.
- Expected: a test where only the forward check refuses a wrong change (for example a changed line, not an added or dropped one) fails with mutant M2.

### lead-3 (P3) No test for `.blt` left out of the new trees

- Where: `loop/bin/loop:1489` (`code_tree`, the `git rm ... '**/.blt'` step)
- Problem: mutant M5 (the `git rm` step removed, so `.blt` stays in all trees) passes all 85 `loop_closer_` tests. `closer_with_repeated_lines` uses `blt_dir = false`, so no new test has `.blt` changes between the handoff and the close. The handoff says ".blt is left out of all trees".
- Reproduce: in a copy, delete the `git rm -r -q -f --cached ...` line of `code_tree`; `touch tests/cli.rs`; `cargo test --locked -q --test cli loop_closer_`: 85 passed.
- Expected: a test where the `Change:` hash differs (the diff is drawn differently), `.blt` changes between the handoff and the close, and the closer still accepts; it fails with mutant M5.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q`: all test results ok, 404 passed in the cli test.
- `loop_closer_accepts_a_clean_rebase_that_draws_the_diff_differently` passes (full suite above). Its assertion checks "the accepted change of round 01, committed by the closer (". Mutant M3 (no `Change tree:` line written by `store_change`): this test fails. Caught.
- `loop_closer_refuses_a_rebase_that_adds_or_drops_a_line` passes. Mutant M4 (`same_change` returns 0 when the hash differs): 11 tests fail, this test among them. Caught.
- Back check ("a shorter range that holds only part of the change does not match"): mutant M1 (back check dropped): `loop_closer_records_the_commits_of_a_branch_oldest_first` fails. Caught.
- Forward check: mutant M2 not caught (lead-2).
- `.blt` left out: probe: `code_tree` of a commit with `.blt/r.md` and `sub/.blt/z` gives a tree without both. Mutant M5 not caught (lead-3).
- A handoff without `Change tree:` works as before: read in code: `same_change` returns 1 after the hash check when `Change base:` or `Change tree:` is empty (`loop/bin/loop:1515`). No mutant: same result as the old code.
- `store_change` callers (`grep`): `loop/bin/loop:1621` writes the tree; `loop/bin/loop:1837` (main checkout) writes no `Change base:` and no `Change tree:`, see "Not verified".
- `loop/README.md`: text matches the code; Basic English is fine. Text point: no mutant.
- Fuzz probe (my own, 1500 + 4000 random cases): no clean rebase that the old code accepted is refused now; all 4530 clean rebases with an added line on the tip are refused.
- `Contract notes`: empty in the handoff, and `blt-loop audit` printed no `Contract notes:` IDs.

## Not verified

- Main checkout mode: `loop/bin/loop:1837` stores only `Change:` and `File:`, so `same_change` falls back to the hash there. If the closer's commit on the main branch can be rebased (for example `git pull --rebase`) before the closer checks again, the issue's refusal stays in that mode. A closer test in main checkout mode with such a rebase would confirm it.
- Older git: `git apply --3way --cached` was run only with git 2.43. Running the two new tests with the oldest git the loop supports would confirm it.
- Not part of this issue, seen in the probe: the old hash check (`change_of` with `-U0` and `@@` lines removed) does not see the place of a line. In 1 of 1390 wrong tips the `Change:` hash was equal, so the closer accepts it now and before. A test with the same added line at another place would show it.
