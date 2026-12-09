# Audit: B135, round 07 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 71e6310, diff c52771bf8f21, untracked e69de29bb2d1). The work is not committed; I read it as `git diff` against `main` (71e6310) in `/config/workspace/Billet-b135`.

## Findings

### lead-1 (P2) A report-only worktree is never removed after receive rebased the PR

- Where: `loop/bin/loop:5632-5646` (`receive_prune_reflog_clear`), called from `:5679`.
- Problem: When main moved after the PR was opened, receive checks out the PR head from `FETCH_HEAD` and rebases it. The HEAD reflog of the report worktree then holds the old PR head. That commit is not an ancestor of the new candidate and is in no ref, so the check calls it local work. The next `receive N` removes the reports but keeps the worktree, for every rebased PR. Round 06 D2 says: "A report-only worktree can still be removed". The handoff tests removal only without a rebase.
- Reproduce: probe test in a copy of the worktree: `receive_changes_fork(..)`, then `f.owner_issue("Owner later")`, `receive 7` with no `yes`. Reflog: `rebase (pick)`, `rebase (start)`, `checkout: moving from 32a3637 to FETCH_HEAD` (6757739), base. Refs: only `main`, `origin/HEAD`, `origin/main` (all 32a3637). Then close PR 7 and run `receive 7` again. Result: `WT EXISTS AFTER: true`, `REPORT EXISTS AFTER: false`.
- Expected: Commits that receive itself checked out or made in the worktree (the fetched PR head and its rebase steps) do not count as local work. A clean report-only worktree is removed after a rebase too. A test covers a rebased candidate.

### lead-2 (P2) A commit kept only by a per-worktree ref is lost when the worktree is removed

- Where: `loop/bin/loop:5640-5643` (`for-each-ref --contains` in `receive_prune_reflog_clear`).
- Problem: `for-each-ref` run in the old worktree also lists its own refs (`refs/worktree/*`). `git worktree remove` deletes those refs and the worktree's reflog. A local commit that only such a ref holds counts as "in a ref", so the worktree is removed and no ref or reflog keeps the commit. This breaks round 06 D2 ("do not remove a worktree when its HEAD reflog keeps local commits alive").
- Reproduce: probe test in a copy: as in `loop_receive_keeps_a_worktree_whose_reflog_holds_local_commits`, but after the local commit run `git update-ref refs/worktree/keep <local>` in the old worktree, then `checkout --detach <old head>`, close PR 7, `receive 7`. Result: `WT EXISTS AFTER: false`; the local commit fb9b19d is in no ref and no reflog.
- Expected: Only refs that stay after the worktree is removed (refs shared by all worktrees) make a reflog commit safe. In this case the worktree is kept and the commit stays in its reflog.

## Verified claims

- Gates (command): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test -q`: 13 + 358 passed, 0 failed.
- D1 (code + mutant): `receive_recheck` (`:4388-4396`) runs `receive_check_remote` (origin, remote base) before the PR read, then the head check. `receive_changes_needed` (`:5809-5811`) runs `receive_fork_remote_ok` before it. Mutant: PR read moved before `receive_check_remote` → `loop_receive_reads_the_head_after_the_remote_base_for_the_comment` fails. Killed.
- D2 (code + mutants + probes): Mutant `receive_prune_reflog_clear` returns 0 → `loop_receive_keeps_a_worktree_whose_reflog_holds_local_commits` fails. Killed. Mutant "any non-ancestor reflog commit keeps the worktree" (no ref check) → all 32 `loop_receive_` tests pass; the ref case has no test. See lead-1 and lead-2.
- D3 (code + mutant): `receive_extract_findings` (`:5695-5746`) marks a bad `Finding:` as an object; `receive_changes_needed` (`:5783-5788`) stops before `Comment:`. Mutant: bad findings dropped and no stop → `loop_receive_refuses_a_comment_with_a_bad_finding` fails. Killed.
- D4 (code + mutant): `rm -rf "$ra_scratch"` (`:5430`) runs after every agent run, before the exit-code checks. Mutant: the line removed → `loop_receive_leaves_no_copy_of_a_codex_reply` fails. Killed.
- Contract points from earlier rounds (comment preview, no post without `yes`, one post on `yes`, note per finding, kept reports with printed path): covered by `loop_receive_changes_needed_comment_and_reports` and the tests above, all passing. No new mutants: no change in this round.
- `loop/README.md` sentence about the D3 stop: read; Basic English, correct.
- `Contract notes`: none in the header and none in the handoff. No finding.

Note on method: the first mutant run used a test binary that pointed at the real worktree (cargo `CARGO_MANIFEST_DIR` from a copied `target`). I discarded those results and ran all mutants again after a clean build in the copy.

## Not verified

- An `agy` run leaves `agy-settings.json` in the workspace, so `rmdir` of the workspace after the worktree is removed fails and an empty-of-reports directory stays. Read in code (`:5388-5392`, `:5681-5682`), not run. A probe with an `agy` lead would confirm it. It is not a report copy.
- A `Finding:` line inside an indented (four-space) code block counts as a finding (`strip_fences` handles only fenced blocks). Read in code, not run; the role text says not to use a code block, and a bad line stops safely.
