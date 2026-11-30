# Audit: B34, round 07 (lead)

## Verdict

accepted

## Code state

crew reports: matches the handoff (HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0
diff 6b3460ef4c77 untracked 687cca41f9e1). I audited the worktree
/config/workspace/Billet-b34 (branch b34-closer-role). Mutants and probes
ran in a copy in my session scratch directory, outside the repository (no
`.git`, own `target`, so the test binary reads the copy's
`crew/bin/crew` and role files); the copy is deleted. Each mutant changed
one place, ran `cargo test --locked --test cli crew` (all crew tests),
and restored the file. Probes are tests added to the copy's tests/cli.rs
that use the `Closer` fixture and print the crew output.

## Findings

None.

## Verified claims

Gates, run by me in the worktree:

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked` → 11 + 105 passed, 0 failed

Round-06 decision, item by item (I read each new test and its assertion,
and ran the mutants myself):

| Item | Evidence | Result |
| --- | --- | --- |
| D1 | `crew_closer_rejects_main_code_whose_audited_commit_was_reverted` (tests/cli.rs:9704): full refusal text with `Next:`, `Closer::state` and status `review` unchanged. Mutants `accepted_on_main` without `"$HEAD0"` and floor check → `true`: both killed by this test. | done |
| D2 | `crew_closer_rejects_closed_committed_main_code_whose_commit_left_main` (tests/cli.rs:9729) uses `refused_closed_unchanged`. Mutant without `[ "$STATUS" = closed ] && closed_before_integration` before the "branch was rewritten" refusal: killed by this test. | done |
| D3 | `closer_lines` (crew/bin/crew:690) reads only after the last `^Fingerprint:` line; `store_change` (:737) deletes and writes only there. Test tests/cli.rs:9747 asserts the `## Changes` body is unchanged, step 1 names only `code.txt new.txt`, steps 1–3 close the issue. Mutants: read from the whole file; delete in the whole file: both killed by this test. README says it. | done |
| D4 | crew/roles/closer-main.md step 1 ends with `commit -m MESSAGE -- {{FILES}}`. tests/cli.rs:9679 stages `session.txt`; after step 1 the commit holds only `code.txt`, `new.txt`, `session.txt` stays staged, next close starts at step 2. Mutant without `-- {{FILES}}` on the commit: killed (4 tests). Probe: an accepted change that deletes a tracked file `old.txt` in main mode: step 1 names `old.txt`, the commit shows `M code.txt`, `A new.txt`, `D old.txt`, other files stay uncommitted, the next close prints `Start: step 2 of 3` with "the accepted change of round 01, on main (HASH)". | done |
| D5 | tests/cli.rs:9775 full refusal with `WARNING`, `handoff:`, `now:`, `Next:`; state unchanged. Mutant `[ -n "$(accepted_list)" ] ||` → `true ||`: killed by this test. | done |
| D6 | crew/bin/crew `main_code`: own `Next:` with `commit $PROOF`; names from `status --porcelain -z`. tests/cli.rs:9806 asserts `new name.txt` without quotes and the full text with the hash. Mutants: without `-z` (C quotes) → killed; `$PROOF` → `$audited` → killed (2 tests). Branch-mode text unchanged (`changed_refusal`). | done |
| D7 | crew/roles/closer.md:7–9 now "only the files of the accepted change are the accepted work"; longest line 74 (`awk '{print length}'`). | done |

Mutants for the contract points (all in the copy, all crew tests):

| Point | Mutant | Result |
| --- | --- | --- |
| 1 | remove "Never push, unless the person tells you to." from closer.md | killed (`crew_closer`) |
| 1 | `close)` dispatches to `role_status` | killed |
| 2 | decision check `if [ "$decided" != accepted ]` → `if false` | killed (3 tests) |
| 2 | `handoff_code` returns 0 after a fingerprint mismatch | killed (4 tests) |
| 3 | remove `git rebase --abort` from closer-branch.md step 2 | killed |
| 3 | step 3: "run the repository's gates … again" → "do nothing" | killed |
| 3 | `{{BASE}}` rendered as the main branch tip (gates never run again) | killed |
| 3 | `{{BASE}}` rendered as `HEAD0` | survived; equivalent for the contract: with committed branch code it only makes the closer run the gates also when the base did not move (safe direction); with uncommitted code `HEAD0` is `BASE` |
| 4 | `git merge --ff-only` → `git merge` | killed |
| 4 | step 5 `git branch -d` → `true` | killed |
| 4 | registry commit without `{{DOCS}}` | killed |
| 5 | `status` `Next:` for accepted back to "a person closes it" | killed (2 tests) |
| 6 | registry-in-repository check → `true` | killed |
| 6 | BLT_DIR source text swapped | killed |
| 7 | drop `worktree_listed && start=4` | killed |
| 7 | rebased branch starts at step 2 instead of 3 | killed |
| 7 | removed branch: `accepted_on_main ||` → `true ||` | killed |
| 7 | `registry_committed` always false | killed |
| 7 | `check_code` search limit 1 | killed |
| 8 | closed issue in branch mode: step 6 not skipped | killed |
| 8 | closed check without `|| [ "$merged" = no ]` | killed |
| 8 | closed issue in main mode: start not set to 3 | killed |

Other checks:

- `blt-crew flow` and the `status` `Next:` show the closer after an
  accepted decision; SKILL.md and crew/roles/lead.md name `close`.
- crew/README.md describes D3 and D4. Some new README lines are longer
  than 76 characters (for example :8, :218), but `main` already has 13
  such lines and no repository rule asks for a width. Not a finding.

## Not verified

- `cargo +1.89 test --locked` (handoff claim): not run by me. Running it
  with the 1.89 toolchain would confirm it.
- `shellcheck`: not installed, not run (also not run by the developer).
