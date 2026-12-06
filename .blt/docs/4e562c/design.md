# Design: B95

## Goal

A person who works in a fork sends one closed issue upstream with one
command, and takes new upstream work with one command. Every output says
what changed (numbers, files, pull request) and ends with one `Next:` line.
The site shows the step outside `work`.

## Decisions

- D1. Upstream is the remote `upstream`; the person's fork is the remote
  `origin`; the upstream main branch is `upstream/<main branch>` (the loop's
  main branch name). Reason: `gh repo fork` and `gh repo clone` of a fork
  make these remotes; no new setting.
- D2. The contribute branch is `contribute/<key>` (for example
  `contribute/4e562c`). Reason: the key does not change when the number
  changes, so a rerun finds the same branch and pull request.
- D3. Output is plain `Key: value` lines, as the closer's `--finish`
  output; number changes use the line `B100 (KEY) -> B91` from the issue,
  each block right after the line that names where it happens (`Main:` or
  `Branch:`). Stops use the existing form: `blt-loop: CAUSE` and
  `Next: STEP` on stderr, exit 2. Reason: one look for all blt-loop output.
- D4. After sync, every later line and `Next:` uses the issue's new local
  number. Reason: the old number is no longer valid for `blt` commands.
- D5. On a rebase conflict, sync runs `git rebase --abort`, so `main` stays
  as it was. On a cherry-pick conflict, contribute aborts, goes back to
  `main` and deletes the branch it made (never a pushed one). Reason: no
  command leaves a half-done rebase or a stray branch.
- D6. sync and contribute stop while any blt-loop session runs. Reason: a
  rebase of `main` or a new number under a running role breaks that role.
- D7. The file list uses Git's status letters (`A`, `M`, `D`, `R`) and marks
  each file that looks like a secret with `(looks like a secret)`, also with
  `--force`. Reason: the person sees what is new or removed, and why a file
  stopped the push.
- D8. The closer's `--finish` adds contribute to its `Next:` line only when
  the remote `upstream` exists. Reason: no noise for people who do not work
  in a fork. `blt-loop status` does not change.
- D9. Commit subjects: on the branch `Renumber <issue title>`; on `main`
  after sync `Renumber local issues after sync`. Reason: same form as the
  closer's `Close <issue title>`; no issue number (AGENTS.md).
- D10. Pull request text: title = issue title; `Issue: B96 (4e562c)`;
  `## What changes` = the `## Summary` of the last handoff; `## Why` = the
  issue description up to its first heading; gate items that passed and the
  `blt` item are ticked; the commit-subject item stays empty for the owner.
  Reason: only what contribute proved is ticked.
- D11. A gap is a `blt check` problem (exit 1), reported at the first issue
  after the gap; `list` and `ready` do not warn. Reason: the issue asks for
  `check` and CI only.
- D12. Site: the fork part is its own block, "Work in a fork", between
  `.loop-details` and `.loop-install`, styled as `.loop-install`. In the
  tall diagram, "handoffs stay in .blt/docs/" moves left of Closer, so the
  dashed line has room. Reason: one topic per block; no line crosses text.

## Views and states

### 1. `blt-loop contribute ID [--force]`

Runs in the main checkout on the main branch. Lines print as each step
ends, so the person sees progress during fetch, gates and push.

Success, first run (upstream grew; another local issue B96 moved too):

```
$ blt-loop contribute B97
Upstream: upstream/main at a1b2c3d (4 new commits)
Main: rebased on upstream/main (5 local commits on top)
B96 (8f3a2c) -> B98
B97 (4e562c) -> B99
Committed: 5e6f7a8 Renumber local issues after sync
Branch: contribute/4e562c from upstream/main a1b2c3d
Picked: 9f1e2d3 Add the contribute command
Picked: 4c5b6a7 Close Send issues from a fork with blt-loop contribute and sync
Picked: 0d9e8f7 Archive issue documents
B99 (4e562c) -> B96
Committed: 7a8b9c0 Renumber Send issues from a fork with blt-loop contribute and sync
Files: 4 changed against upstream/main
  A .blt/closed/4e562c.md
  A .blt/docs/4e562c/summary.md
  M loop/bin/loop
  M tests/loop.rs
Gates: running
Gates: passed
Pushed: contribute/4e562c to origin
Pull request: https://github.com/OWNER/REPO/pull/123 (opened)

Next: after the merge, blt-loop sync
```

States:

- **Numbers free.** Upstream did not grow: `Upstream: ... (no new
  commits)`, `Main: up to date with upstream/main`, then `numbers: no
  change`, and no `Committed:` line. On the branch, if the number is already
  the one after the largest upstream number: `numbers: no change` and no
  `Committed:` line.
- **No archive commit.** Only two `Picked:` lines.
- **Rerun after upstream moved.** `Branch: contribute/4e562c rebuilt from
  upstream/main b2c3d4e`; `Pushed: contribute/4e562c to origin
  (replaced)`; `Pull request: URL (updated)`. A new number also changes the
  `Issue:` line of the pull request.
- **`--force`.** The same list, with the mark on each such file; no stop.
- **Already upstream** (the key is in the upstream `.blt`):
  `B96 is already upstream as B96.` then `Next: none`, exit 0.

Stops (stderr, exit 2, nothing pushed). `B97` below is the number after
sync (D4).

| Cause | `blt-loop:` line | `Next:` line |
| --- | --- | --- |
| no remote `upstream` | `there is no remote upstream.` | `git remote add upstream URL (the repository you forked), then run blt-loop contribute B97 again` |
| no remote `origin` | `there is no remote origin for your fork.` | `git remote add origin URL (your fork), then run blt-loop contribute B97 again` |
| `origin` has the same URL as `upstream` | `origin is the upstream repository, not your fork.` | `point origin to your fork (git remote set-url origin URL), then run blt-loop contribute B97 again` |
| `gh` missing | `gh is required but not installed` | `install gh and run gh auth login, then run blt-loop contribute B97 again` |
| not the main checkout, or not on the main branch | `contribute runs in the main checkout PATH, on main.` | `cd PATH && git switch main, then run blt-loop contribute B97 again` |
| changes not committed | `main has changes that are not committed.` | `commit or stash them, then run blt-loop contribute B97 again` |
| a blt-loop session runs | `a blt-loop session runs for B98: main must not change under it.` | `wait for it (blt-loop session wait B98), then run blt-loop contribute B97 again` |
| rebase conflict (in sync) | as in sync, below | as in sync, below |
| issue not closed | `B97 is review: only a closed issue goes upstream.` | the step from `blt-loop status B97`, for example `blt-loop close B97 (the closer integrates and closes it)` |
| no recorded code commit | `B97 has no recorded code commit (it was closed before blt-loop recorded it).` | `a person sends B97 by hand (see CONTRIBUTING.md, Send a change)` |
| depends on a local issue | `B97 depends on B96, which is not upstream.` (all such issues, comma-separated) | `blt-loop contribute B96 first; after its merge, blt-loop sync, then blt-loop contribute B97` |
| cherry-pick conflict | `commit 9f1e2d3 (Add the contribute command) of B97 does not apply to upstream/main: conflict in loop/bin/loop. Main is unchanged.` | `find the local change that B97 builds on; if it is another issue, run blt-loop contribute with that issue first` |
| a file looks like a secret | `the branch has files that look like secrets: .env, deploy/id_rsa` (after the `Files:` list) | `blt-loop contribute B97 --force (only if these files hold no secrets)` |
| gates fail | `the gates fail on contribute/4e562c:` then the failing gate and its last output lines | `fix the cause on main as a new issue, then run blt-loop contribute B97 again` |
| push or `gh pr create` fails | `git push to origin failed:` or `gh pr create failed:` then its output | `fix the cause (access to origin, gh auth login), then run blt-loop contribute B97 again` |

### 2. `blt-loop sync`

Success with changes:

```
$ blt-loop sync
Upstream: upstream/main at a1b2c3d (4 new commits)
Main: rebased on upstream/main (5 local commits on top)
B96 (8f3a2c) -> B98
B97 (4e562c) -> B99
Committed: 5e6f7a8 Renumber local issues after sync

Next: none
```

No change: `Upstream: upstream/main at a1b2c3d (no new commits)`,
`Main: up to date with upstream/main`, `numbers: no change`, blank line,
`Next: none`.

Stops: the same rows as contribute for `upstream`, the main checkout,
changes not committed and a running session, with `blt-loop sync` in
place of `blt-loop contribute B97`. Rebase conflict:

```
blt-loop: the rebase of main on upstream/main stopped at a conflict in: src/check.rs, README.md. Main is unchanged.
Next: rebase by hand (git rebase upstream/main), fix the conflict, then run blt-loop sync again
```

### 3. Closer: last output of `blt-loop close ID --finish`

Only when the remote `upstream` exists (D8), the `Next:` line gets the
contribute step:

```
Next: optional: blt-loop archive B97, then optional: blt-loop contribute B97 (a pull request to upstream)
```

When the archive step is not offered: `Next: optional: blt-loop contribute
B97 (a pull request to upstream)`. Without `upstream`, the line is as now.

### 4. `blt check`: a gap

At the first issue after the gap, in the form of the duplicate problem:

```
.blt/open/9c1d2e.md: number B97 comes after B95; B96 is not used
  hint: a person should give this issue the number B96: `blt update 9c1d2e --number 96`
```

More missing numbers: `B98 comes after B95; B96 to B97 are not used`, and
the hint names the first free number. Numbers must start at 1: a first
issue with a higher number is a gap after B0 (`B3 comes after B0; B1 to B2
are not used`). Exit 1.

### 5. Help, skill and README

`blt-loop` usage, after the `close ID...` lines:

```
  blt-loop contribute ID [--force]
                                  contributor: send a closed issue from a
                                  fork to upstream as a pull request;
                                  --force: do not stop for files that
                                  look like secrets
  blt-loop sync                   take new upstream work into main; give
                                  new numbers to issues only in this fork
```

`loop/SKILL.md` syntax list gets `contribute ID [--force] | sync`.
`loop/README.md`, table "The loop", new row after step 8:

| 9 | optional, in a fork: `/blt-loop contribute ID` on a closed issue; after the merge, `blt-loop sync` | a pull request to upstream with the issue's commits and a new number; sync takes upstream work and gives new numbers to local issues |

### 6. Pull request template and text

`.github/pull_request_template.md`:

```
Issue:

## What changes

## Why

## Gates

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo test --locked --lib --test cli`
- [ ] `cargo +1.89 test --locked`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`
- [ ] The commit subject follows [CONTRIBUTING.md](https://github.com/EntropyLogix/Billet/blob/main/CONTRIBUTING.md#commits)
- [ ] With `blt`: the pull request has the issue file and its documents
```

A person without `blt` leaves `Issue:` and the last item empty. contribute
fills it as in D10, for example `Issue: B96 (4e562c)`.

### 7. Site, `#blt-loop`

Wide diagram (`.loop-wide`), viewBox `0 0 1124 728`; `.loop-diagram`
aspect ratio `1124 / 728`:

```
            ...  Lead  ->  [ Closer ]          x 920..1120, y 428..500
                               :
            in a fork,         :  dashed, M1020 500V584
            after work    [ Contribute ]       rect x 920 y 588 w 200 h 72
                          [ (optional) ]       text y 619 and 645
                               :  dashed arrow, M1020 660V692
                          pull request         text x 1020 y 716, middle
```

Labels "in a fork," (y 619) and "after work" (y 645) at x 900,
`text-anchor="end"`.

Tall diagram (`.loop-tall`), viewBox `0 0 400 1152`; aspect ratio
`400 / 1152` in the 760 px media rule:

- dashed `M274 980V1012`; rect x 176 y 1016 w 196 h 64; texts y 1044
  "Contribute" and y 1066 "(optional)";
- dashed arrow `M274 1080V1112`; "pull request" at x 274 y 1136, middle;
- labels "in a fork," (y 1044) and "after work" (y 1066) at x 28;
- "handoffs stay" (y 944) and "in .blt/docs/" (y 966) at x 28, in place of
  the old label at y 1012.

Dashed paths are in a group `class="loop-path loop-optional"` with the
same arrow marker; CSS: `.loop-optional path { stroke-dasharray: 10 8; }`.

`<desc>` gets at its end: "After the Closer, outside work, the person can
run the optional Contribute step from a fork: it sends one closed issue to
the upstream repository as a pull request."

New block after `.loop-details`:

```
WORK IN A FORK                                   (eyebrow)
Keep your work in your fork. An issue that is only in your fork has a
temporary number: it changes when you take new upstream work.
`blt-loop contribute ID` sends one closed issue to the upstream
repository as a pull request.
`blt-loop sync` takes new upstream work and gives new numbers to the
issues that are only in your fork.
```

Three `<p>`; the commands in `<code>` with the `.loop-details code` style.

## Texts

All texts are in the views above. Words: "upstream" for the repository
the fork came from, "your fork" for `origin`, "local issue" for an issue
only in the fork. No other words for these.

## Interactions

- contribute and sync ask nothing; the command is the consent to push.
  The file list prints before each push.
- Each line prints when its step ends; `Gates: running` prints before the
  gates, as they take minutes.
- After a stop, the person fixes the cause and runs the same command
  again; it starts from the beginning and is safe to repeat (D5).
- When an agent runs contribute as a role, its last message gives the
  number changes, the `Files:` list, the pull request URL and the `Next:`
  line, as printed.

## Accessibility

- CLI: plain text, no colour, no tables; every stop starts with
  `blt-loop:`; one `Next:` line; exit 0 on success, 2 on a stop.
- Site: the optional step is shown by its text "(optional)" and the labels,
  not only by the dashed line; `<desc>` says it in words; same colours and
  contrast as the other nodes. From 320 px the diagram scales in its box,
  and `blt-loop contribute ID` (22 characters at 15 px) fits the 280 px
  column; nothing passes the edge of the window.

## Open questions

None.
