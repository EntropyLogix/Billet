# Audit: B95, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B95 --extra 2` printed `Code: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff f6ae9ebd8e00 untracked e69de29bb2d1)`. The work is not committed: HEAD is `main` (f43c1c5), and the change is in the working tree of `/config/workspace/Billet-b95` (14 files, `git diff --stat`). I read it as `git diff` against HEAD.

## Findings

### 2-1 (P2) No test checks that a rerun pushes with a lease

- Where: `tests/cli.rs:24184` (`loop_contribute_again_rebuilds_the_branch_and_updates_the_pull_request`); `loop/bin/loop:5366` (`fork_push`).
- Problem: "Done when", contribute, asks for "a rerun after upstream moved (`rebuilt`, lease push, ...)", and A11 says "never a plain force". The rerun test checks `(replaced)` and the new tip on `origin`. A plain `--force` gives the same result, so the lease is not tested.
- Reproduce: in a copy of the worktree, change `--force-with-lease="refs/heads/$BR:$FORK_REMOTE_OLD"` at `loop/bin/loop:5366` to `--force`. Then run `cargo test --locked --test cli loop_contribute_again`: 1 passed.
- Expected: a test that fails when the push is not a lease. For example, `origin`'s `contribute/KEY` moves after contribute reads it (a gate command pushes another commit there). Then contribute stops with `blt-loop: git push to origin failed:` and its `Next:` line, and `origin` keeps that commit.

### 2-2 (P2) The test for "a second `--finish` adds no second note" never reaches the check

- Where: `tests/cli.rs:15385` (`loop_closer_finish_failed_commit_keeps_index_and_reports_in_session`, assertion at line 15416); `loop/bin/loop:1778`.
- Problem: in this test, the first `--finish` prints `Closed: ...`, and only the commit fails. So the second `--finish` finds the issue closed, and skips the whole `if [ "$STATUS" != closed ]` block with the note. The check at `loop/bin/loop:1778` (do not add the note when the issue already has one) is not tested. The case it is for is: the note is added, then `blt close` fails, and the closer runs `--finish` again.
- Reproduce: in a copy, change line 1778 `printf '%s\n' "$NOTES" | grep -q ' UTC closer: code commits: ' ||` to `false ||`. Then run `cargo test --locked --test cli loop_closer_finish_failed_commit` (1 passed) and `loop_closer_records` (3 passed).
- Expected: a test where the first `--finish` adds the `code commits:` note and stops before the issue is closed (for example, `blt close` fails), and the second `--finish` closes it with one `code commits:` note.

### 2-3 (P2) The site is not checked at 320 px, 760 px and 1280 px

- Where: `site/index.html`, `site/styles.css`; "Done when": "The site is checked at 320 px, 760 px and 1280 px wide, in both layouts"; V12.
- Problem: the handoff says this check was not done (Disputed: no browser). I could not do it either: `~/.cache/ms-playwright/chromium_headless_shell-1243/chrome-headless-shell-linux64/chrome-headless-shell --version` fails with `libnspr4.so: cannot open shared object file`, and `ldd` lists 9 more missing libraries. The coordinates match design section 7 (I compared each `rect`, `path` and `text` in the diff). In the tall diagram, the new labels at x 28 (y 944, 966, 1044, 1066) do not meet a path: the left paths end at y 844. This is not the check the contract asks for.
- Reproduce: read the handoff, "Disputed"; run the command above.
- Expected: a person, or a machine with a browser, checks the page at the three widths in both layouts. The result goes in the handoff.

### 2-4 (P3) No test checks the `updated_at` rule of A4

- Where: `loop/bin/loop:4579` (`later`); `tests/cli.rs` `loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream`, `loop_sync_merges_each_commit_of_an_issue_open_upstream`.
- Problem: A4 says that when both sides changed `updated_at`, the merge takes the later time. Both mutants survive: `return o` (always upstream's value) and `return t` (always the fork's value). No test reads the merged `updated_at`. A probe showed that the code itself is right: the owner's note was at 11:33:30 and the fork's claim at 11:33:32, and after `blt-loop sync` the file had `updated_at: "2026-12-06T11:33:32Z"`.
- Reproduce: in a copy, change line 4579 to `return o`, then to `return t`. Each time, run `cargo test --locked --test cli loop_sync_takes_the_owner_s` and `loop_sync_merges_each_commit`: all pass.
- Expected: a test that checks the merged `updated_at` is the later of the two times. It has a case where the fork's change is later, and a case where the owner's change is later.

### 2-5 (P3) No test for a dependency that is open upstream

- Where: `loop/bin/loop:5182` (`fork_dependencies`); `tests/cli.rs` `loop_contribute_stops_for_an_issue_that_cannot_go_upstream`.
- Problem: A2 says "a dependency that is not closed upstream stops contribute". An issue that is open upstream counts as not upstream. The test has only a local dependency. A mutant that also takes a dependency that is open upstream as upstream survives.
- Reproduce: in a copy, change line 5182 to `{ [ -f "$UPDIR/closed/$fd_key.md" ] || [ -f "$UPDIR/open/$fd_key.md" ]; } && continue`. Then run `cargo test --locked --test cli loop_contribute_stops_for_an_issue`: 1 passed.
- Expected: the dependency stop is also tested with a dependency that is open upstream: `blt-loop: B97 depends on B95, which is not upstream.` and its `Next:` line.

### 2-6 (P3) Only two of the eleven A10 patterns are tested

- Where: `loop/bin/loop:5136` (`fork_secret`); `tests/cli.rs:24094` (`loop_contribute_lists_the_files_and_stops_for_secrets`, files `.env` and `deploy/id_rsa`).
- Problem: A10 names `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `*.pfx`, `id_rsa`, `id_dsa`, `id_ecdsa`, `id_ed25519`, `credentials.json`. A file that looks like a secret is pushed to a public fork, so a missing pattern costs much. A mutant that drops `*.pem` survives.
- Reproduce: in a copy, remove `*.pem | ` from line 5136. Then run `cargo test --locked --test cli loop_contribute_lists_the_files`: 1 passed.
- Expected: the test marks a file for each A10 pattern (for example `.env.local`, `a.pem`, `a.key`, `a.p12`, `a.pfx`, `id_dsa`, `id_ecdsa`, `id_ed25519`, `credentials.json`). It also has a name that is not marked (for example `env.txt`).

### 2-7 (P3) A second run removes the temporary worktree of a run that is still going

- Where: `loop/bin/loop:4735` (`fork_setup` calls `fork_cleanup`, line 4745, before any check); `loop/bin/loop:5353`.
- Problem: every `sync` and `contribute` removes `.git/blt-loop-fork` when it starts, before its checks. A run that is still going is not a blt-loop session, so the session check does not see it. When the person runs `blt-loop sync` while contribute runs its gates (they take minutes), sync removes the gates' worktree. Contribute then prints a shell error, still prints `Gates: passed`, and stops with a cause that does not say what happened. Nothing is pushed.
- Reproduce (probe in a new temporary directory, with local bare `upstream` and `origin` and a `gh` shim; the template has one gate, `sleep 8`): `blt-loop contribute B2 &`. When it prints `Gates: running`, run `blt-loop sync`: exit 0. Contribute then prints `blt-loop: 5353: cannot create .../.git/blt-loop-fork/passed: Directory nonexistent`, `Gates: passed`, `fatal: cannot change to '.../.git/blt-loop-fork/work'`, `blt-loop: cannot make the branch contribute/5098646c5b.` and exits 2.
- Expected: a run does not remove the temporary worktree of a run that is still going. The second command stops with a `blt-loop:` line that names the running command, and a `Next:` line. Contribute never prints `Gates: passed` when the gates did not pass in their worktree.

## Verified claims

Gates (run by me in `/config/workspace/Billet-b95`):

- `cargo fmt --all -- --check`: exit 0. `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0. `cargo test --locked --lib --test cli`: 13 + 276 passed. `cargo +1.89 test --locked`: 13 + 276 passed.
- `./target/debug/blt check`: `registry is clean`, exit 0.
- No new code comments in the diff (`git diff ... | grep '^+\s*#'` and `'^+\s*//'`: none).

Points with mutants (each in a copy of the worktree in `tmp/`, each run only the tests for that point):

| Point | Mutant | Result |
| --- | --- | --- |
| A4 notes: upstream lines are kept | skip the upstream lines in `mergelines` | caught |
| A4: both sides changed another field: stop | take the fork's value | caught |
| A3: files of issues closed upstream stay as upstream has them | replay without the filter | caught |
| A6: numbers in the old order | `sort -rn` | caught |
| A5: more than one commit with the change ID: stop | `-ge 1` in place of `-eq 1` | caught |
| A1/A5: code commits without `.blt` files | pick without the filter | caught |
| A13: no stop for a branch already on main | drop the `merge-base --is-ancestor` check | caught |
| A13: no stop for `contribute/*` | drop the `contribute/*` case | caught |
| A11: lease | `--force` | survived (2-1) |
| A5 closer: a commit with only `.blt` files is not listed | list it | caught |
| A5 closer: note only once | check removed | survived (2-2) |
| A10: `*.pem` | pattern removed | survived (2-6) |
| A8: gate fail stops | stop removed | caught |
| A2: no `Renumber` on the branch for an issue open upstream | drop the open check | caught |
| A2: an issue open upstream is not local in sync | drop the open check | caught |
| A2: a dependency open upstream stops | take it as upstream | survived (2-5) |
| A14: `gh auth status` stop | check removed | caught |
| A4: `updated_at` takes the later time | `return o`, and `return t` | both survived (2-4) |
| D8: closer `Next:` only with `upstream` | always offer contribute | caught |
| D6: stop while a session runs | `fork_sessions` not called | caught |
| A11: `gh pr edit` on a rerun | always `gh pr create` | caught |
| `blt check`: gap before the first issue | `previous > 0` added | caught |

Points without mutants, and why:

- Text points (V2 output lines, V4 stop texts, V9-V11, usage, `loop/SKILL.md`, `loop/README.md` row 9, PR template, SPEC, README, CONTRIBUTING, `install.sh` text): I read the diff against design sections 1-6, A9, A13 and A14. The texts match. The usage column (34) matches the design.
- CI step `cargo run --locked -- check`: read in `.github/workflows/ci.yml`.
- Interrupt (CA1): probe. `setsid` contribute with gate `sleep 20`, SIGINT to the group while `Gates: running` prints. The run ends, `.git/blt-loop-fork` is gone, no worktree, no `contribute/*` branch, and nothing is on `origin`. (A first probe sent SIGINT to a background job, which ignores SIGINT. That run went on and pushed. That is the probe's own error, not a finding.)
- Issue open upstream from end to end: probe. The owner makes the issue and adds a note. The fork claims and closes it, and contribute builds `Picked: Work`, `Committed: Close Owner issue`, `numbers: no change`, `Files:` with `D .blt/open/KEY.md`. The owner cherry-picks the branch. Then `blt-loop sync` exits 0 with `Main: rebased on upstream/main (no local commits on top)`: one copy in `.blt/closed/`, and `blt check` is clean. `blt-loop contribute B2` prints `B2 is already upstream as B2.` and `Next: none`.
- `gh` arguments: the probe's shim log has `pr list --repo ... --head contribute/KEY --state open`, then `pr create --repo ... --base main --head contribute/KEY --title ... --body-file ...`.
- Handoff tests named in "Evidence": each exists in `tests/cli.rs` (lines 22823-24392), and each passes in the full run above.

## Not verified

- The real `gh`: `gh pr list --head`, `gh pr create --head OWNER:BRANCH` and `gh pr edit URL --body-file` against GitHub. Only the shim was run. A run against a test repository on GitHub would confirm them.
- The lease value is what `git ls-remote origin` returns in the same run (`fork_branch`). It is not the tip that blt-loop pushed the last time. So a commit that another person pushed to `origin`'s `contribute/KEY` between two runs (for example, a maintainer's edit to the pull request) is replaced, with `(replaced)` and no stop. This matches the words of A11 ("a lease on the old origin value"), so I did not make it a finding. A person decides if the lease must be on the last pushed tip.
- The site at 320 px, 760 px and 1280 px (2-3).
