# Handoff: B106, round 01

## Summary

`blt-loop receive N` reviews the exact fork candidate and uses GitHub CI
to take it. It does not run pull request code here. The person chose to
go on without a designer and asked for short messages like the other
commands.

## Changes

- Add `receive N` to the installed loop, with separate code for Git and
  GitHub checks, worktree repair, diff audits, and merge.
- Add trusted receive audit rules and both ways to start the role.
- Explain the owner step in the loop guide, README, contributing guide,
  and site text. Leave the site diagram and CI workflow unchanged.
- Test with local Git remotes, fake GitHub, and fake audit sessions.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Main, login, and exact checkout | `tests/cli.rs:26401` checks missing `gh`, login before PR reads, dirty main, local commits not on origin, running sessions, and a second receive lock. `loop/bin/receive.py:360,626` checks the default branch and pins origin, base, and the detached head. |
| 2. Contract by changed paths | `tests/cli.rs:25911,25994` checks a move to `closed`, title and text, other keys and files, documents only, removal, and protected files including rename. `loop/bin/receive.py:654,816` counts a rename by both paths. |
| 3. Repair and author comment | `tests/cli.rs:26216` checks a rebase, a separate renumber commit with one path, a known issue, no edit access, and consent with an unchanged or moved head. `tests/cli.rs:26156,26205` checks a key added on both sides and B5 chosen after a base with B1, B2 and B4. The real `blt check` stops the gapped candidate. A Git rebase conflict was not tested on its own. |
| 4. Diff only and fresh reports | `tests/cli.rs:25683` checks extra auditors before the lead, the exact base and head, no GitHub token in the audit sessions, no Git hook or filter, and fresh untracked reports beside a report planted in the PR. No fresh report reaches main. `tests/cli.rs:25994` checks a workflow change and a rename away: audit, then no approval or merge. Read `loop/bin/receive.py:1109,1186,1230` for the no-tool launch and report writes. |
| 5. Lease push after acceptance | `tests/cli.rs:26216` checks the accepted, pushed, and merged head and the full `Pushed:` line. `tests/cli.rs:26782` checks that a failed real Git lease keeps the new author tip and does not allow a merge. `tests/cli.rs:25911` checks a change to the title and text contract. |
| 6. CI for this PR and head | `tests/cli.rs:26546` checks approval for the waiting run, no approval for wrong or stale runs, a moved base, failed or missing CI, and an unclear run next to green CI. `tests/cli.rs:26216` checks the order: accepted, pushed, approved, green CI, then merge. `loop/bin/receive.py:124,1477` uses one ten-minute budget; expiry and slow GitHub head updates were not tested. |
| 7. Rebase merge and main | `tests/cli.rs:25683,26546` checks the head match flag, strict protection, no merge queue, local fast-forward after confirmation, and `Verdict: merged` with a local next step if main cannot move. |
| 8. Verdict and next step | `tests/cli.rs:25762,26216,26401,26546` checks the success, changes needed, and refusal outcomes, the GitHub install and login steps, and effects reported before a later stop. |
| 9. Entry and help | `tests/cli.rs:20166,26807` checks the installed helper, usage, skill form, and the `here`, `session`, and `off` word rules. `loop/README.md`, `CONTRIBUTING.md`, and `site/index.html` describe the owner step. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `sh -n loop/bin/loop && sh -n loop/install.sh && git diff --check`: pass.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass.
- `TMPDIR=/config/tmp/b106-gate cargo +1.89 test --locked --quiet`: pass,
  297 CLI tests and 13 other tests. No test reached GitHub or a model.
- `git status --short`: only the B106 code, tests, and guide changes in
  the worktree. No commit or push.

## Disputed

None. GitHub and model behavior live was not verified. The fake audit
tests use Claude and Codex, not Antigravity. The merge gate needs classic
strict protection that applies to admins; when GitHub does not give
enough proof, receive stops.

## Unrelated problems recorded

- B114: the full test suite cannot use a temp directory under the checkout.
  The parent registry and Git checkout change how some fixtures work. The
  passing full run used a fresh local temp path outside the checkout.

Worktree: /config/workspace/Billet-b106
Branch: b106-receive-a-pull-request-from-a-fork-with-blt-loop-receive
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 1aed2c677412 untracked a6668f79b9ad
