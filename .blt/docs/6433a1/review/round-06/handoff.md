# Handoff: B34, round 06

## Summary

Round 06 fixes D1–D3 of the round-05 decision, all in main mode (code in
the main checkout). crew now counts the code as on main only when the
audited commit (`HEAD0`) is an ancestor of the main branch, and never
takes a commit with no code change as proof of a non-empty change (D1).
A new test covers the point-8 refusal for a closed issue whose code is
not on main (D2). On its first run crew records the files of the accepted
change (`File:` lines under `Change:`); the closer's step-1 commit takes
only these files, other sessions' commits and changes in other files do
not block, and a change in an accepted file gives a true refusal that
names the files (D3).

## Changes

- D1 + D3: crew/bin/crew `main_code` (line 814) is new. On a run where
  the fingerprint matches, it stores `Change:` (relative to `HEAD0`) and
  one `File:` line for each changed path outside `.blt`
  (`store_change`, line 730). Then, for every run:
  1. `HEAD0` must be an ancestor of the main branch (line 827); if not:
     closed issue → `closed_before_integration`; open issue → refusal
     "the audited commit of ID (SHORT) is not on BRANCH: the branch was
     rewritten after the handoff." with a `Next:` line.
  2. An empty `Change:` needs no commit: start at step 2 (step 3 for a
     closed issue).
  3. Otherwise, `accepted_on_main "$HEAD0"` (line 787) looks for a commit
     after `HEAD0` whose change is the recorded one; the new `floor`
     argument (line 798) makes the base of that change a descendant of
     `HEAD0`. Found → step 2; if the accepted files then have uncommitted
     changes, the refusal "changed after the closer committed it" names
     them (line 843). This is the only place where main mode uses that
     message.
  4. Not found: a closed issue gets `closed_before_integration`. For an
     open issue, a commit after `HEAD0` that changed an accepted file
     gives the refusal "files of the accepted change of ID were changed
     by commits on BRANCH after the handoff: FILES." (line 850).
     Otherwise the uncommitted changes in the accepted files (diff of the
     current HEAD against the working tree, only those files, through
     `files_git` with `--literal-pathspecs`, line 694) must give
     `Change:`; if not, the refusal "the uncommitted changes in the files
     of the accepted change of ID (FILES) are not the accepted change of
     round NN: they changed after the handoff." (line 853). Both have
     `Next: a person restores the accepted change of round NN in these
     files and runs blt-crew close ID again, or returns it with blt
     rework ID --reason TEXT`. If they match → step 1.
  `role_close` main mode (line 951) only calls `main_code`; the old
  `dirty "$MAIN"` checks are gone, so changes in other files block
  neither the open nor the closed case. `worktree_tree` (line 712) is the
  old index code of `worktree_change`, now with a base argument.
- D3 step 1: crew/roles/closer-main.md line 11 is now
  `cd MAIN && git --literal-pathspecs add -A -- FILES && git commit`,
  where crew fills `{{FILES}}` with the quoted `File:` paths
  (crew/bin/crew lines 179, 956). Before the commit,
  `git diff --cached --name-only` must show only these files; other files
  stay out of the commit. crew/roles/closer.md says that in the main
  checkout only the accepted files are the accepted work.
- D3 README: crew/README.md lines 194–196 and 225–244 describe main mode
  (base `HEAD0`, `File:` lines, ancestor proof, empty change, the
  refusals).
- Test changes (expected messages updated only where this change makes
  them true):
  - `Closer::state` also ignores `File:` lines (like `Change:`);
    `Closer::expected(1)` for main mode is the new step-1 command.
  - `crew_closer` main-mode part: the refusal after step 1 with a changed
    `code.txt` now names the file (tests/cli.rs:9261); after the amend,
    the refusal is now "files of the accepted change … were changed by
    commits on main after the handoff: code.txt, new.txt." (the amended
    commit changes both files after `HEAD0`).
  - `crew_closer_rejects_main_code_whose_commit_left_main` (round 05):
    after `reset --keep HEAD~1` the accepted code is gone from the files,
    so the refusal is now the "uncommitted changes in the files …"
    message (tests/cli.rs:9515).
  - `crew_review_loop`: the old check "not the code of the last handoff"
    now runs before the first `blt-crew close` (no `Change:` yet, so that
    message is still true and still tested); after the first close, the
    same edit of `code.txt` gives the new D3 message (tests/cli.rs:8021).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (a) | `crew_closer_closes_committed_main_code_after_main_moved` (tests/cli.rs:9525), `new_with_committed_code(.., linked = false, .., true)`: first close `Start: step 2 of 3`; commit `later.txt`; close again `Start: step 2 of 3` (9537), only steps 2 and 3 printed; after them the issue is closed, log `Close the issue / later / Add new file / Add code / init` (9552), status only the other issue's file, then "nothing left to do". |
| D1 (b) | `crew_closer_rejects_committed_main_code_after_main_was_rewritten` (tests/cli.rs:9566): close, `git reset -q --keep HEAD~2`, commit of only the other issue's `.blt/open/*.md`, then exit 2 with the full refusal and `Next:` (assert_eq at 9576–9583); `Closer::state` unchanged (9584), status `review`. |
| D1 mutants | Check (1) replaced by `if false` (crew/bin/crew:827): D1 (b) FAILED. Old main mode restored (`main_code() { handoff_code \|\| accepted_on_main; }` and the round-05 `role_close` block): D1 (a) FAILED and D1 (b) FAILED. Run by me with a script that mutates, runs `cargo test --locked --test cli NAME -- --exact`, and restores. |
| D2 | `crew_closer_rejects_closed_main_code_whose_commit_left_main` (tests/cli.rs:9590): close, step 1, `git reset -q --keep HEAD~1`, commit `later.txt`, `blt close`, then `refused_closed_unchanged` (9599: full point-8 refusal with `Next:`, assert_eq on `Closer::state` before and after). M23 equivalent (delete the closed-issue `closed_before_integration` after the commit search in `main_code`): this test FAILED (run by me). |
| D3 (a) | `crew_closer_commits_only_accepted_files_after_main_moved` (tests/cli.rs:9605): close, a commit of `later.txt`, plus an uncommitted `draft.txt` of the other session; close again exits 0 with `Start: step 1 of 3` (9614); steps 1–3 run; issue closed; log `Close the issue / Add code / later / init` (9627); the code commit holds only `code.txt`, `new.txt` (9630); `draft.txt` still untracked (9635). Mutant: step 1 back to `git add -A -- . ':(glob,exclude)**/.blt/**'`: FAILED (run by me). I added `draft.txt` because without an uncommitted other file the `git add -A` mutant commits the same files and would pass. |
| D3 (b) | `crew_closer_rejects_main_code_whose_files_changed_on_main` (tests/cli.rs:9641): close, a commit on main that changes `code.txt`, then exit 2 with the full refusal naming `code.txt` and `Next:` (assert_eq at 9651–9657, it does not say "after the closer committed it"); `Closer::state` unchanged (9658), status `review`. Mutant: the commit check of the accepted files disabled (`true \|\|` at crew/bin/crew:849): FAILED (run by me). |
| D3 (c) | `crew_closer_leaves_other_uncommitted_files_in_main` (tests/cli.rs:9664): close, uncommitted `session.txt`, close again `Start: step 1 of 3`; after step 1 the commit holds only `code.txt`, `new.txt` and `session.txt` is still untracked (9677); then close shows `Start: step 2 of 3`. |
| D3 docs | crew/roles/closer-main.md:9–14, crew/roles/closer.md:4–9, crew/README.md:194–196, 225–244; prose checked in `crew_closer` (rules list after the main-mode close). |
| Existing closer tests | `cargo test --locked --test cli crew_closer` → 24 passed (run by me). |

## Checks run

Run by me in /config/workspace/Billet-b34 after the last edit, each with
exit code 0:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked` (lib 11 passed, cli 100 passed)
- `cargo +1.89 test --locked` (lib 11 passed, cli 100 passed)

## Disputed

None.

Notes for the lead (no change made):

- The `File:` lines are line-based: a path with a newline in its name is
  not stored correctly. crew then cannot prove the change and refuses
  (safe), with a message that names the wrong files.
- Branch mode after the branch is removed still uses `accepted_on_main`
  without the `HEAD0` floor and with no special case for an empty
  change, as the decision asks only for main mode.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b34
Branch: b34-closer-role
Fingerprint: HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0 diff 5910dab7e271 untracked 123405cc8c39
