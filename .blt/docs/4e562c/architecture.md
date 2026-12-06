# Architecture: B95

## Goal

`blt-loop contribute ID` sends one closed issue from a fork to upstream
as a pull request; `blt-loop sync` takes new upstream work into `main` and
gives new numbers to local issues. Both are tools in `loop/bin/loop`, not
agent roles: they ask nothing, and an agent that runs them only shows the
output. `blt check` reports gaps in the numbers, and CI runs it. Docs and
site follow the design.

## Decisions

- Design D1-D12 stand, with the changes A1, A2, A13 and A14 (person's answer in
  `questions/02-architect.md`: 1A, 2A).
- A1. contribute cherry-picks only the code commits. Then it makes the
  issue files on the branch (`.blt/open/KEY.md`, `.blt/closed/KEY.md`,
  `.blt/docs/KEY/`) the same as on `main`, in one commit `Close <issue
  title>`: a file that `main` does not have is removed (for example
  `.blt/open/KEY.md` that upstream has). Output: `Picked:` lines only for
  code commits, then `Committed: HASH Close <issue title>`. The design's
  `Picked:` lines for the close and archive commits go. Reason: a probe
  showed that a cherry-pick of the close commit conflicts
  (`DU .blt/closed/KEY.md`) for every issue made in the fork.
- A2. An issue is "upstream" when its key is in upstream `.blt/closed/`.
  An issue open upstream goes on, and keeps its upstream number: neither
  sync nor contribute renumbers it (contract audit CA4).
  "Already upstream" (exit 0) and the dependency stop use the same rule:
  a dependency that is not closed upstream stops contribute. Reason:
  the owner can make an issue upstream that a contributor does in the
  fork.
- A3. sync does not run `git rebase`; it replays the local commits
  (`main` minus upstream, oldest first, merge commits left out, as
  `git rebase` does) one at a time on `upstream/<main>`, in a temporary
  linked worktree in the Git directory. In each commit, the files of
  issues closed upstream are left as upstream has them; a commit that is
  then empty is dropped (this also drops code commits that upstream
  already has). A commit that changes files of more than one issue keeps
  the files of the other issues. Issue files of issues open upstream are
  merged by A4. A conflict in any other file, or one that A4 does not
  resolve, stops sync: the temporary worktree goes, and `main` and its
  files are as before. Only at the end does `main` move to the new
  commits. Reason: a probe showed that a plain rebase after the merge
  conflicts (`AA .blt/closed/KEY.md`) every time; the person asked that a
  commit with files of more issues keeps the rest.
- A4. Upstream changes to an issue open upstream (for example the owner's
  notes) reach `main` through the replay of A3. Where Git merges the
  issue file with no conflict, its result stays. Where it conflicts (the
  normal case: a fork that sends the issue has claimed and closed it, and
  every `blt` change rewrites the front matter and adds lines at the end
  of `## Notes`), blt-loop merges the file itself from its three versions
  (the base, upstream, local), found by key, not by path (the fork may
  have moved it from `open/` to `closed/`). The result is at the local
  path:
  - front matter: each field three-way: a field that one side changed
    takes that side's value; a field that both sides changed to the
    same value takes it; `updated_at` that both sides changed takes the
    later time;
  - body (from the front matter to `## History`): three-way in the same
    way, as one block;
  - `## History` and `## Notes`: the local lines, then each upstream line
    that the local side does not have, all in time order (lines with the
    same time keep the local ones first).
  It stops (the conflict stop of design section 2, which names the file)
  when both sides changed any other field to different values (for
  example the owner claimed or closed the issue upstream, or changed its
  title), when both changed the body differently, or when a version is
  not a readable issue file. A conflict in `.blt/docs/KEY/` of such an
  issue stops too. contribute runs sync first, so the `Close` commit of
  A1 carries the merged file. Reason: the person's answer, case 2 ("keep
  notes that the owner added upstream after the fork took the issue"),
  and contract audit CA1: a plain Git merge of that file always
  conflicts.
- A5. The closer's `--finish` records the code commits in the issue, as a
  note by `closer`, before `blt close`, in both `FINISH_MODE` values
  (`finish` and `session`), and only if the issue has no `code commits:`
  note yet: `code commits: HASH CHANGE[, HASH CHANGE...]`, or
  `code commits: none`. The code commits are the commits of the accepted
  change on the main branch as the closer already finds it (from the
  base to the tip of `accepted_on_main`), oldest first, merge commits
  left out, each that changes a file outside `.blt`. With code in the
  main checkout (`closer-main.md`) this is the closer's commit; with code
  on its own branch (`closer-branch.md`) it is the developer's commits of
  each round and the closer's commit, after the rebase and the
  `--ff-only` merge. HASH is the full hash; CHANGE is the change ID of
  that one commit: `change_of HASH^ HASH` (the diff from its parent, no
  context lines, no line numbers, outside `.blt`). A commit that changes
  only `.blt` files is not listed. An empty accepted change, or no
  listed commit, gives `code commits: none`. contribute finds each code
  commit in `upstream/<main>..<main>`: by HASH, else as the one commit
  there whose own change ID is CHANGE. When there is none, or more than
  one, it stops (contract V4). From each code commit it applies only the
  files outside `.blt`; the issue's `.blt` files come only from the
  `Close` commit (A1), and files of other issues never reach the branch.
  `code commits: none` gives a branch with only the `Close` (and
  `Renumber`) commits. Reason: a note stays after the archive (handoffs
  go); a change ID stays the same after a replay, a hash does not. The
  handoff's `Change:` ID is for the whole change, so it does not name one
  commit (contract audit CA3).
- A6. Numbers: the targets are the numbers after the largest number in
  upstream `.blt` (`open/` and `closed/`), in the old order of the local
  issues. blt-loop changes one issue at a time with
  `blt update KEY --number N`, each only when its target is free. Such an
  order always exists, because the change keeps the order (no cycles).
  Each issue gets one history line. Reason: `blt update --number` refuses
  a used number (`src/commands.rs`, `cmd_update`).
- A7. The main branch is upstream's default branch
  (`git ls-remote --symref upstream HEAD`). contribute and sync stop when
  the main checkout is not on a branch of that name. Reason: blt-loop has
  no main branch setting; the closer uses whatever the main checkout has.
- A8. Gates are the items of `.github/pull_request_template.md` whose text
  is one command in backticks, run in order in the temporary worktree of
  the branch, until one fails. In this repository: the four cargo items.
  Without such items: `Gates: none (no commands in
  .github/pull_request_template.md)`, and no gate item is ticked. Reason:
  blt-loop is a tool for any project, and D10 ticks only what contribute
  proved.
- A9. "What changes" is the `## Summary` of the last handoff; after an
  archive (no handoff), the `## Work` of `summary.md`.
- A10. A secret-like file is an added, changed or renamed-to file whose
  base name is `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `*.pfx`,
  `id_rsa`, `id_dsa`, `id_ecdsa`, `id_ed25519`, or `credentials.json`.
- A11. contribute pushes only `contribute/KEY` to `origin`. A rerun
  replaces it with a lease on the old `origin` value, never a plain force.
  The pull request goes to upstream with `gh pr create --repo`; when an
  open pull request has that head, `gh pr edit` updates its title and
  text. It never pushes to `upstream`.
- A12. CI runs `cargo run --locked -- check` after the tests. Reason:
  `.github/workflows/ci.yml` has no `blt check` now. On 2026-12-06 the
  registry has numbers 1 to 109 with no gap (counted from the `number:`
  lines), so CI passes.
- A13. sync stops before it changes anything while work could stay on
  the old `main`: a linked worktree of the main checkout (other than its
  own temporary worktree), or a local branch other than the main branch
  and `contribute/*` whose tip is not on the main branch. Text:
  `blt-loop: main moves in sync, and these would stay on the old main:
  worktree ../Billet-b96 (branch b96-add-x), branch b98-fix-y.` (all of
  them, comma-separated) and `Next: finish them (blt-loop close ID) or
  remove them, then run blt-loop sync again` (with `blt-loop contribute
  B97` in place of `blt-loop sync` for contribute). It does not move or
  remove them. Reason: contract audit CA2: the replay of A3 changes the
  local commits under such a branch, so the closer's `git rebase main`
  conflicts or brings old issue files back, and new numbers can make an
  old worktree name (`Billet-b96`) belong to another issue. `contribute/*`
  branches are built on `upstream/<main>`, not on `main`, and a branch
  already on `main` holds no work.

- A14. contribute needs `gh` (owner's note of 2026-12-06 07:23:33). Its
  check of `gh` (after the remotes, before sync) has two stops: `gh` not
  on `PATH` (the design's row: `gh is required but not installed`), and
  `gh auth status` fails: `blt-loop: gh is not logged in (gh auth status
  failed).` with `Next: gh auth login, then run blt-loop contribute B97
  again`. sync does not need `gh`. `loop/install.sh` prints a warning when
  `gh` is not on `PATH`, after its other lines, and its exit status does
  not change: `blt-loop contribute and receive need gh: see
  https://cli.github.com, then run gh auth login`.

## Approach

**sync.** Checks in this order: remotes (`upstream`, and for contribute
`origin`, with a URL that is not upstream's), `gh` (contribute only, A14), main
checkout on the main branch (A7), no uncommitted changes, no running
blt-loop session of this registry (any issue), no worktree or branch of
A13. Then `git fetch upstream`, the replay of A3 with the merge of A4,
and the renumbering of A6 with one commit
`Renumber local issues after sync` of the changed issue files.
"N new commits" counts upstream commits that `main` did not have before;
"N local commits on top" counts the commits kept by the replay.

**contribute.** Resolve ID to its key first; after sync, show the issue's
new number (D4). Then: already upstream (A2) ends with exit 0; status not
closed, no `code commits:` note, dependency not closed upstream: stops. In
a temporary linked worktree on `upstream/<main>`: cherry-pick each code
commit found by A5 (oldest first, only its files outside `.blt`), the
`Close` commit of A1, then the renumber commit `Renumber <issue title>`
only for a local issue whose number is not already the one after the
largest upstream number. An issue open upstream keeps its number and gets
no `Renumber` commit. Print `Files:`, stop on
secret-like files unless `--force`, run the gates (A8). Only after all
this does the local branch `contribute/KEY` move to the new commits; a
stop leaves it as it was and deletes it only when this run made it. Then
push (A11), open or update the pull request, and remove the temporary
worktree.

**Pull request text.** Title = issue title. Body = the template with
`Issue: B96 (KEY)`, What changes (A9), Why (description up to its first
heading), the passed gate items and the `blt` item ticked, the commit
subject item not ticked. Without the template: only these three parts.

**blt check.** A new problem kind next to `DuplicateNumber`, with the
text and hint of design section 4. Used numbers: readable issues and the
stray `number:` of unreadable files (as `next_number`). Exit 1.

**Tests.** In `tests/cli.rs`, as the other loop tests (`loop_script()`):
temporary repositories with local bare repositories as `upstream` and
`origin`, and a `gh` shim on `PATH` that records its arguments and prints
a URL. No test reaches a network. Gate commands in the test template are
short shell commands, so the tests do not run cargo.

## Affected code

- `loop/install.sh`: the `gh` warning (A14).
- `loop/bin/loop`: `contribute`, `sync`, usage, dispatch; `finish_run`
  (note A5 before `blt close`; `Next:` of design section 3).
- `src/check.rs`: the gap problem.
- `.github/workflows/ci.yml`, `.github/pull_request_template.md`.
- `tests/cli.rs`.
- `SPEC.md` (lines 136-148 and 160-164 on renumbering), `README.md`,
  `loop/README.md`, `loop/SKILL.md`, `CONTRIBUTING.md`, `site/index.html`,
  `site/styles.css`.

## Steps

1. `blt check` gap (`src/check.rs`), its tests, CI step, README text on
   `check`.
2. Closer: the `code commits:` note (A5) and the `Next:` line with and
   without `upstream`; tests.
3. `blt-loop sync`: checks (with A13), fetch, replay (A3), the issue
   file merge (A4), renumbering (A6), output, stops; tests.
4. `blt-loop contribute ID [--force]`: `gh` checks (A14), step 3, then checks, branch
   (A1), files and secrets (A10), gates (A8), push and pull request
   (A11), rerun; tests. The `gh` warning of `loop/install.sh`.
5. Usage, `loop/SKILL.md`, `loop/README.md` row 9, `.github/
   pull_request_template.md`, `SPEC.md`, `README.md`, `CONTRIBUTING.md`.
6. Site: diagram in both layouts, `<desc>`, "Work in a fork" block; check
   at 320 px, 760 px and 1280 px.
7. Gates from the README.

## Risks and open questions

- Contract audit (`contract-audit.md`): CA1 is answered by A4, CA2 by
  A13, CA3 by A5, CA4 by A2 and the Approach (contribute), CA5 by the
  contract ("Done when", closer: code in the main checkout and on its own
  branch).
- Probes (temporary repositories, plain files in place of `blt`): a
  cherry-pick of the close commit onto `upstream/main` conflicts
  (`DU .blt/closed/KEY.md`); a plain rebase of the fork's `main` after the
  merge conflicts (`AA .blt/closed/KEY.md`). A1 and A3 avoid both; the
  tests must cover both cases.
- The stop for uncommitted changes also counts registry files. Between
  sessions blt-loop commits them, but while issues are in work, sync
  stops; this is the design (D6 and its table).
- A code commit that a person changed by hand in a conflict after the
  close has a new change ID: contribute stops with the stop of A5. This
  is safe (no guess).
- A4 merges History and Notes by lines. A line that one side removed by
  hand comes back from the other side; `blt` never removes such lines,
  so this happens only after hand edits.
- A13 makes sync and contribute wait while any issue is in work on its
  own branch. In checkout mode the stop for uncommitted changes does the
  same. Moving such branches in the replay is possible later, as its own
  issue.
- Gates in a new worktree build from nothing, so they are slow; `Gates:
  running` prints first (design).
- Push and `gh`: tests use only local remotes and the shim.
- Older registries with gaps fail `blt check` after this change; README
  says how to close a gap.
