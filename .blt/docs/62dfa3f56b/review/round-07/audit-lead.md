# Audit: B159, round 07 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `0c47542f2395`, untracked `8d2db03267eb`. Checked the work
against the base, including new files. Probes used new dirs in `tmp/`.
The dirs were removed and Git status did not change.

## Findings

### lead-1 (P1) Remove can delete notes when Git reports a bare main repository

- Kind: normal use
- Where: `src/loop/issue.rs:174-187,328-340,741-761`.
- Problem: The Git-free lookup treats a whole path part of three
  stars as one star. Git treats it like two stars, which can match
  across slashes. `remove` can miss a bare setting and delete a note
  even though Git reports the common repo as bare.
- Reproduce: Make `ROOT/main` with decision 1 in `api` and a linked
  worktree `ROOT/linked`. Add `[includeIf "gitdir:ROOT/***/worktrees/linked"]`
  and `path = bare` to the common `.git/config`, using the absolute
  path for `ROOT`. Put `[core]` and `bare = true` in `.git/bare`.
  In the linked checkout, `git config --bool core.bare` says `true`
  and `git worktree list --porcelain` marks the first row `bare`.
  Run `navigate remove decision api 1` there with a Git shim that
  records calls and fails. It exits 0 and deletes the main note, with
  no Git call. Changing only `***` to `**` makes it refuse.
- Expected: Both patterns load the include. In both cases, refuse
  with exit 2, no success text, no Git call and no changes to notes,
  registries or indexes.

### lead-2 (P2) Removal tests do not prove absence from history and search for each kind

- Kind: normal use
- Where: `tests/cli.rs:41419-41504,42468-42503`.
- Problem: Done when 3 requires tests for removal from open views,
  history and search, and equal output with and without a commit.
  The first test checks a topic's history and one child search hit
  after topic removal, but it removes open leaves and does not check
  their own history or search results. The old closed-thread test
  checks the next number, not the removed row in history or search.
  The committed and uncommitted checks use different removal forms.
- Reproduce: Read the assertions at the cited lines. A separate probe
  removed a closed decision, thread, topic and chapter, including
  hidden child notes. Open views, history and search no longer showed
  them. The same four commands gave equal output in committed and
  uncommitted copies.
- Expected: Keep those checks in the CLI tests. Check the exact remove
  rows and last line, and that note text and the Git footer are absent.

## Verified claims

- Round 06 D1: checked by a probe and the CLI test at
  `tests/cli.rs:42638`. A read error on `current.md` made close,
  remove and rename exit 2 with no success text or notes changes.
  After access came back, `zed` was still current and open. Each edit
  worked with a readable or missing marker and chose the right chapter.
- Round 06 D2: checked by a probe and the CLI test at
  `tests/cli.rs:43804`. A linked worktree that names its own path
  reads and removes the main note. A linked setting that names
  main refuses without changes. No Git calls or changes to the
  branch notes, registries or indexes.
- Round 06 D3: checked by a probe and the CLI test at
  `tests/cli.rs:43944-43970`. A nonmatching `[[:digit:]]` include
  did not block removal. A matching `[[:alpha:]]` include made it
  refuse as bare. Git agreed on both match results. No Git calls or
  changes to the branch notes, registries or indexes.
- Done when 1 and 2: checked CLI assertions at
  `tests/cli.rs:40915,41215,41376,42558,43250` for views, close
  and reopen, dates and numbers, scope rules, summaries, search,
  literal `--replaces` and one open decision per chain.
- Done when 3: checked CLI assertions at
  `tests/cli.rs:41419,41509,41542,41764,41861,42952,43044,43552,43804`,
  including no Git, `BLT_DIR`, linked and main notes, and foreign
  files. See `lead-1` and `lead-2` for the gaps.
- Done when 4 to 6: checked CLI assertions at
  `tests/cli.rs:38791,41938,42088,42468,42508,42599,43141,43211,
  43280,43431` for moves, renames, old links, pause and number limits.
- Done when 7 to 9: checked CLI assertions at
  `tests/cli.rs:42715,42889` for late write errors and recovery;
  `tests/cli.rs:42212,42378,43250,43280,43338` for 1.5.x files;
  and `tests/cli.rs:19739,39489` for usage and docs. Read
  `loop/roles/navigator.md`, `loop/README.md` and the navigator
  snapshot changes.
- Done when 10: `cargo fmt --all -- --check`, `git diff --check`,
  and `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  passed. `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet` each passed 597 tests
  with 1 ignored. Each had 518 passing CLI tests.
- No mutants: probes checked all three behavior changes in this round.
  The other behavior tests were not new in this round. Text and
  snapshots need no mutant. No `Contract notes:` IDs were listed.

## Not verified

- Windows, file systems that ignore case, and Git versions other than
  2.43.0. Run the linked checkout, rename and recovery tests there.
- Other Git config forms were not checked in full. Compare Git results
  on more local configs before treating the matcher as complete.
- `cargo fmt --all` without `--check` was not run in this read-only
  audit. The format gate did not write.
