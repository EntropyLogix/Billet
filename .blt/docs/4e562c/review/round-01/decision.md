# Decision: B95, round 01

## Verdict

changes needed

## Changes

### D1 (P2) A rerun leases on the local `contribute/KEY`, with a test (2-1, Q2)

- Change: `fork_push` uses the local `contribute/KEY` (the tip this fork pushed the last time) as the lease, not the value that `git ls-remote origin` gives in the same run. When `origin`'s `contribute/KEY` has a commit that is not that tip (with no local `contribute/KEY`: any commit), contribute stops before its gates: `blt-loop: origin has a commit on contribute/KEY that blt-loop did not push: HASH.` and `Next: take it into main, or delete the branch on origin, then run blt-loop contribute B97 again`; exit 2, nothing pushed, the local `contribute/KEY` as before. Tests: (a) another commit on `origin`'s `contribute/KEY` between two runs: the stop, and `origin` keeps that commit; (b) `origin` moves during the run (for example a gate pushes there): the push fails with `git push to origin failed:` and `origin` keeps that commit. Docs that say "lease" (`loop/README.md`, "Work in a fork") say what is leased.
- Where: `loop/bin/loop` `fork_branch` (`FORK_REMOTE_OLD`), `fork_push`; `tests/cli.rs`, near `loop_contribute_again_rebuilds_the_branch_and_updates_the_pull_request`; contract Change 2, V4 and "Done when" (changed, Q2).
- Done when: the mutant `--force-with-lease=...` -> `--force`, and the mutant that takes the lease from `git ls-remote`, each fail a test; the handoff names the tests.

### D2 (P2) Test that a second `--finish` adds no second `code commits:` note (2-2)

- Change: a test where the first `--finish` adds the note and stops before the issue is closed (for example `blt close` fails), and the second `--finish` closes it with one `code commits:` note.
- Where: `tests/cli.rs`; `loop/bin/loop:1778`.
- Done when: the mutant `false ||` at the note check fails the test.

### D3 (P3) Test the `updated_at` rule of A4 (2-4)

- Change: a sync test that reads the merged `updated_at`: one case where the fork's change is later, one where the owner's change is later; each gives the later time.
- Where: `tests/cli.rs`; `loop/bin/loop` `later`.
- Done when: the mutants `return o` and `return t` each fail a test.

### D4 (P3) Test a dependency that is open upstream (2-5)

- Change: the dependency stop is also tested with a dependency that is open upstream: `blt-loop: B97 depends on B95, which is not upstream.` and its `Next:` line.
- Where: `tests/cli.rs` `loop_contribute_stops_for_an_issue_that_cannot_go_upstream`; `loop/bin/loop` `fork_dependencies`.
- Done when: the mutant that takes `open/KEY.md` upstream as upstream fails the test.

### D5 (P3) Test every A10 pattern and a renamed-to file (2-6, lead-2)

- Change: the `Files:` test marks a file for each A10 pattern (`.env`, `.env.local`, `a.pem`, `a.key`, `a.p12`, `a.pfx`, `id_rsa`, `id_dsa`, `id_ecdsa`, `id_ed25519`, `credentials.json`), does not mark a near name (for example `env.txt`), and marks a file renamed to a secret-like name (`R config.txt -> config.pem (looks like a secret)`).
- Where: `tests/cli.rs:24094`; `loop/bin/loop` `fork_secret`, `fork_files`.
- Done when: removing any one pattern, or checking the old name of a rename, fails the test.

### D6 (P3) A run does not remove the temporary worktree of a run that is still going (2-7)

- Change: sync and contribute do not remove `.git/blt-loop-fork` while another sync or contribute that made it still runs; the second command stops with a `blt-loop:` line that names the running command and a `Next:` line (Q3 A): `blt-loop: blt-loop contribute B97 runs in this repository (process PID).` (or `blt-loop sync`) and `Next: wait for it, then run blt-loop sync again` (`blt-loop contribute B97` for contribute). A temporary worktree of a run that no longer runs is still removed (CA1). contribute never prints `Gates: passed` when its gates did not pass in their worktree.
- Where: `loop/bin/loop` `fork_setup`, `fork_cleanup`, `fork_tmp_begin`, `fork_gates`.
- Done when: a test starts contribute with a slow gate, runs sync meanwhile (sync stops with the new text, exit 2), and contribute then goes on as normal; the stale-worktree case of `loop_sync_with_nothing_new_changes_nothing` still passes.

### D7 (P3) Test the time order of merged notes (lead-1)

- Change: a sync test where an upstream note is between two fork notes in time; the merged file has the notes in time order.
- Where: `tests/cli.rs`; `loop/bin/loop` `mergelines`.
- Done when: the mutant with no sort fails the test.

### D8 (P3) Test the closer's `Next:` with `upstream` and no archive step (lead-3)

- Change: the test also reads `Next: optional: blt-loop contribute ID (a pull request to upstream)` for an issue where the archive step is not offered.
- Where: `tests/cli.rs:22995`; `loop/bin/loop:1810`.
- Done when: the mutant that prints the old step fails the test.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

Answers in `.blt/docs/4e562c/questions/09-lead.md`:

- Q1 A (2-3): the person checked the site with Playwright at 320, 760 and 1280 px: no page overflow, and in both layouts Contribute comes after the Closer with a dashed line and "pull request". The "Done when" site point is done; the next handoff cites this answer. The contract does not change.
- Q2 A, with yes to the contract change: Change 2 (rerun item), V4 (new stop) and "Done when" (contribute) of B95 were updated (note by lead). This replaces A11's "old `origin` value". Work: D1.
- Q3 A: the stop text of D6. The person gave no yes for a contract change, so B95's V4 was not changed; this decision holds the text, and D6 is the work.
- Outside B95 (the person's notes, no change in this round): at 760 px the narrow diagram fills the full width, so its text is much bigger than the page text; in the install text, "--no-loop" breaks as "Add --" / "no-loop". A person decides if these become issues.

## Sources

- `review/round-01/audit-2.md` (report 2, finished): 2-1 to 2-7, each with a verdict above (2-3 is Q1).
- `review/round-01/audit-lead.md`: lead-1 to lead-3.
- `blt-loop status B95`: report 2 finished; no other report.
- `blt show B95` (Version 83afa56faef6f8ba before the update) and the update of Change 2, V4 and "Done when".
