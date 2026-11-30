# Handoff: B34, round 01

## Summary

New crew role `blt-crew close ID` (the closer). crew checks the issue is in
review, the last decision is accepted, the code fingerprint matches the last
handoff, and the recorded checkout is on the recorded branch. Then it prints
the closer's steps. There are two modes, by where the handoff says the code is:

- linked worktree on its own branch: commit the code on the branch (without
  `.blt`), `git rebase MAIN_BRANCH` (gates again if HEAD changed), `git merge
  --ff-only` in the main checkout, `git worktree remove` + `git branch -d`,
  `blt close`, one commit of the issue's `.blt` files on the main branch;
- main checkout: commit the code (without `.blt`), `blt close`, one commit of
  the issue's `.blt` files; no rebase, merge or removal.

Decisions the person made in this session (also in `blt note` on B34), where
the contract was not complete:

1. Audited code is often not committed in the worktree (B24 and B26 handoffs
   have a non-empty `diff` in the fingerprint). The closer first commits it,
   without `.blt`, as one commit on the issue branch.
2. Order: commit on the branch, rebase, ff-merge, remove worktree and branch,
   then `blt close` and the `.blt` commit, so the issue is closed on `main`.
   This is a change from the order in contract point 4 (commit before close).
3. When the handoff names the main checkout, the closer does not refuse and
   does not ask the person: the fingerprint check makes every change outside
   `.blt` the accepted work. It commits it on the checked-out branch.

## Changes

- `crew/bin/crew`: `close` command and usage line; `role_close` (refusals,
  mode choice, header with `Main:` and `Mode:` lines); `load` reads `KEY`;
  `render` fills `{{BRANCH}}`, `{{MAIN}}`, `{{MAIN_BRANCH}}`, `{{KEY}}`;
  `next_step` for an accepted decision is now
  `blt-crew close ID (the closer integrates and closes it)`.
- `crew/roles/closer.md` (permission for this issue only, no push, stop rule,
  commit messages), `crew/roles/closer-branch.md` and
  `crew/roles/closer-main.md` (the steps of each mode, with exact commands).
- `crew/roles/lead.md`: after "accepted" the person starts the closer.
- `crew/README.md`: intro, step 5 of the loop, the sentence after the table,
  the Worktrees section, a closer paragraph in Role details, Layout.
- `crew/SKILL.md`: `close ID` in description and argument-hint; `close` in
  the list of roles an agent never starts on its own.
- `tests/cli.rs`: new test `crew_closer`; `crew_review_loop` checks the close
  refusals, the new `Next:` line, the new flow text, and the main checkout mode.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `blt-crew close ID` starts the closer; permission for this issue only; no push | usage: tests/cli.rs:7516; header and role: tests/cli.rs:8728; prose "Never push, unless the person tells you to." tests/cli.rs:8755; only `cd ROOT && blt` commands: loop after tests/cli.rs:8728; usage forms in SKILL.md and README: `crew_shows_people_only_the_usage_forms` passes |
| 2. refuse when the last decision is not accepted | missing: tests/cli.rs:7727; in progress: tests/cli.rs:8689; changes needed and unrecognized: tests/cli.rs:7966; not in review (open/closed): tests/cli.rs:7522, tests/cli.rs:8842 |
| 2. refuse when the fingerprint differs from the last handoff | tests/cli.rs:7988 (code changed after the handoff) |
| 3. rebase on main; gates again if the rebase changed the code; stop on conflict or failed gate | text in `crew/roles/closer-branch.md` step 2 and stop rule in `closer.md`; prose check "run the repository's gates" tests/cli.rs:8757; rebase really changes HEAD in the test: tests/cli.rs:8801 |
| 4. ff-merge, commit `.blt` on main, `blt close`, remove worktree and branch | command order checked: tests/cli.rs:8795; the printed commands run as-is: worktree gone tests/cli.rs:8804, log "Close the issue / Add code / other" tests/cli.rs:8830, other registry changes stay uncommitted tests/cli.rs:8835 |
| 4. (person's decision) code in the main checkout | tests/cli.rs:7976 (mode line, no rebase/merge/remove); full run: tests/cli.rs:8910 and tests/cli.rs:8915 |
| other refusals | wrong branch: tests/cli.rs:8702; detached main checkout: tests/cli.rs:8713 |
| 5. `status` and `flow` show the closer after an accepted decision | status: tests/cli.rs:8694 and the verdict table in `crew_review_loop` (tests/cli.rs:7931 area); flow: tests/cli.rs:7547 |
| 5. SKILL.md, crew/README.md, tests updated | see Changes; `crew_shows_people_only_the_usage_forms`, `crew_install_and_uninstall` pass |

## Checks run

- `cargo fmt --all -- --check`: OK
- `cargo test --locked --lib --test cli`: 11 passed (lib), 77 passed (cli)
- `cargo clippy --locked --all-targets -- -D warnings`: OK, no warnings
- `shellcheck` is not installed here; not run.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b34
Branch: b34-closer-role
Fingerprint: HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0 diff d18ca69a3640 untracked 3c9aa2fa9626
