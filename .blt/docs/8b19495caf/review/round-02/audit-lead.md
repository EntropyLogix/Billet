# Audit: B151, round 02 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B151`: matches the handoff (HEAD 007678106522ab08af505a9d81697e20ad2ea626 diff 06213ff0dc67 untracked e69de29bb2d1). After the audit, `git status --short` in the worktree shows only the three files of the handoff, and `loop/bin/loop` is equal (`cmp`) to the copy I took before the mutants.

## Findings

### lead-1 (P3) The README names the wrong Git version for the merge

- Where: `loop/README.md:1003` ("This needs Git 2.38 or newer"); `loop/bin/loop:1507` (`git merge-tree --write-tree --merge-base=...`)
- Problem: `moved_tree` uses the `--merge-base` option of `git merge-tree`. Git 2.38 added `--write-tree`, but `--merge-base` came in Git 2.40 (Git 2.40.0 release notes, "UI, Workflows & Features": "merge-tree" learns a new `--merge-base` option; https://www.kernel.org/pub/software/scm/git/docs/RelNotes/2.40.0.adoc). With Git 2.38 and 2.39 the option is unknown, `moved_tree` fails, and only the hash counts. The behavior is safe (the closer refuses, as before B151), but the text says such a Git uses the merge.
- Reproduce: read `loop/README.md:1003` and `loop/bin/loop:1507`; read the Git 2.40.0 release notes above. I did not run Git 2.38 or 2.39 (only Git 2.43 is on this machine).
- Expected: the README names Git 2.40 or newer as the Git that the merge needs; with an older Git only the hash counts.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q`: all test results ok, 408 passed in the cli test.
- Previous decision D1 (lead-1 of round 01): `loop_closer_accepts_a_clean_rebase_when_the_apply_has_a_conflict` and `loop_closer_accepts_a_clean_rebase_when_the_context_repeats_at_another_offset` pass (full suite). A script compared their line lists with the JSON lists of cases A and B in round-01 `audit-lead.md`: equal (base, change, main). In round 01 I reproduced that the code of round 01 refuses these cases. I did not run the round-01 code again: it is not kept. Both tests assert "the accepted change of round 01, committed by the closer (" (`assert_accepted`). `moved_tree` now uses `git merge-tree --write-tree` and no `git apply` (diff read).
- Previous decision D2: mutant M2 (only the back check kept) in a copy: `cargo test --locked -q --test cli loop_closer_`: 1 failed of 89, `loop_closer_refuses_a_rebase_that_undoes_the_change_of_main`. Caught. The test asserts the code after the rebase (`A...G`) before the undo commit, so it is a real clean rebase.
- Previous decision D3: mutant M5 (the `git rm` step of `code_tree` replaced by `true`): 1 failed of 89, `loop_closer_leaves_the_registry_out_of_the_rebased_trees`. Caught.
- Back check ("a shorter range that holds only part of the change does not match"): mutant M6 (only the forward check kept): 1 failed of 89, `loop_closer_records_the_commits_of_a_branch_oldest_first`. Caught.
- `Change tree:` is written and used: mutant M3 (`store_change` writes no `Change tree:` line): 4 failed of 89, the three accept tests and the registry test. Caught.
- Hash check first: mutant M7 (the `Change:` hash check removed from `same_change`): 19 failed of 89. I traced the tree check in 13 of these tests: in all 30 calls where the hash was equal and a `Change tree:` was stored, the tree check also said "same"; the other calls had no `Change tree:` (main checkout mode or no `Change base:`). So the tree check does not refuse a change that the hash accepts in these tests.
- A different change still refuses: `loop_closer_refuses_a_rebase_that_adds_or_drops_a_line` and the undo test pass (full suite); mutants above.
- Fuzz probe (mine, Git 2.43, seeds 7 and 8, 1500 cases each, random edits and random blocks of lines from `{ } esac "    esac" "    }" a b fi`): 2391 clean rebases, 26 with a different `Change:` hash. Accepted: 3. Refused by the forward check: 0. Refused by the back check: 23; in all 23 the histogram diff of new base to tip is smaller than the diff of the accepted change. In the one I printed, main made the same edit (deleted the same first line). This matches the handoff claim and the README limit ("a rebase over a main that already holds a part of the change is refused"); the code before B151 refused these too (hash differs).
- `loop/README.md`: the rule matches the code, except lead-1. Basic English is fine. Text point: no mutant.
- Callers: the four `change_of ... = "$accepted"` checks of the loop now call `same_change` (diff read: `check_code` line 1645, `accepted_on_main` line 1669, `main_gate_history` line 1743, `code_commits` line 2611).
- `Contract notes`: empty in the handoff, and `blt-loop audit` printed no `Contract notes:` IDs.

## Not verified

- Old Git: Git 2.38-2.39 (unknown `--merge-base`) and Git older than 2.38 were not run. By reading the code: `moved_tree` returns 1, the compare is false, `same_change` returns 1, so the closer refuses as before B151. A run with Git 2.39 would confirm it.
- Speed: in a clone of this repository, 10 `change_of` calls took 0.65 s, and 10 tree checks (3 `code_tree` and 2 `moved_tree`) took 2.8 s. `same_change` does the tree check for every base where the hash differs: `accepted_on_main` checks every commit of main after the base, up to `limit` bases each, and `code_commits` up to 200 bases. So these loops can be about 4 times slower when main has many commits after the base. I did not time a full `blt-loop close` or `report` with a long main; that would show if it matters.
- Main checkout mode stores no `Change tree:` (rejected in round 01, not changed).
