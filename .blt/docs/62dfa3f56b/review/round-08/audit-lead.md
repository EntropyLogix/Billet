# Audit: B159, round 08 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `cb1b54e83e78`, untracked `8d2db03267eb`. Checked the diff and
new files. Probes wrote only to new dirs in `tmp/`. The dirs were
removed, and the code worktree's Git status did not change.

## Findings

For the linked checkout cases, make `ROOT/Main` with a registry and
decision 1 in `api`. Add `ROOT/linked` with Git. Put `[core]` and
`bare = true` in `ROOT/Main/.git/bare`. Put the stated condition
and `path = bare` in `ROOT/Main/.git/config`. Run `git config
--bool core.bare` and `git worktree list --porcelain` in `linked` to
check the setup. Run `blt-loop navigate remove decision api 1` there
with a Git shim that logs any call and fails.

### lead-1 (P1) An escaped slash after a star run can let remove delete a note

- Kind: normal use
- Where: `src/loop/issue.rs:741-764`
- Problem: A whole run of two or more stars can only cross slashes
  if the next byte is `/` or the run ends the pattern. Git also
  lets it cross slashes when the next two bytes are `\/`.
- Reproduce: Use `[includeIf "gitdir:ROOT/***\\/worktrees/linked"]`,
  with the absolute `ROOT` and two backslashes in the config file.
  Git loads `bare` and lists the first checkout as bare. `remove`
  exits 0 and deletes the main note. The same happens with two stars,
  and with `[includeIf "onbranch:**\\/linked"]` on `a/b/c/linked`.
  The Git shim gets no call.
- Expected: Refuse with exit 2 and empty stdout. Do not call Git or
  change either notes tree, registry or index. Do not treat the
  escaped slash as optional: Git did not match
  `ROOT/**\/Main/.git/worktrees/linked` without an extra slash.

### lead-2 (P1) A descending range can let remove delete a note

- Kind: normal use
- Where: `src/loop/issue.rs:802-849`
- Problem: The matcher drops the first byte of a descending range.
  Git still matches that byte. A negated class gets the opposite
  wrong result.
- Reproduce: On branch `z/b`, use `[includeIf "onbranch:[z-a]/b"]`.
  Git loads `bare`; `remove` exits 0 and deletes the main note.
  With `[!z-a]/b` instead, Git finds a non-bare main checkout but
  `remove` exits 2 and says it is bare.
- Expected: Refuse the first command with exit 2, empty stdout and
  no file change. In the second case remove only the main note, with
  the usual rows and final notice. Neither command calls Git.

### lead-3 (P1) Some classes that do not match block remove

- Kind: normal use
- Where: `src/loop/issue.rs:788-823,1044-1061`
- Problem: Git does not match these classes. The lookup treats the
  result as unknown, reads a file Git did not load, and refuses.
- Reproduce: On branch `z/b`, use `onbranch:` with
  `[[:bad:]]/b`, `[[=z=]]/b`, `[[.z.]]/b` or `[a-[:digit:]]/b`
  as the pattern. Git reports `core.bare` as `false` in each case.
  `remove` exits 2 and says the config does not show a main
  checkout. It does not call Git.
- Expected: In these cases, skip the include and remove only the
  main note, with the usual rows and final notice.

### lead-4 (P1) A false include condition can block remove

- Kind: normal use
- Where: `src/loop/issue.rs:600-690,1044-1061`
- Problem: The lookup does not tell a known false condition from
  one it cannot check. It can refuse based on a file Git does not
  load.
- Reproduce: Use
  `[includeIf "hasconfig:remote.*.url:https://example.invalid/**"]`
  with no matching remote URL, or an unknown key such as
  `[includeIf "unknown-condition:x"]`. `ONBRANCH:z/**` is also
  unknown to Git. Git reports `core.bare` as `false` and lists a
  main checkout. `remove` exits 2 with no Git call.
- Expected: Skip these nonmatching includes and remove only the
  main note. If a condition makes the repo bare, do not remove
  notes.

### lead-5 (P1) Numeric false values can block remove

- Kind: normal use
- Where: `src/loop/issue.rs:375-430`
- Problem: The number reader rejects quoted leading space before
  a number that Git accepts. It also rejects binary zero on the
  Git and C library used for this audit.
- Reproduce: With no include, set the last `core.bare` value to
  `" 0"` or `0b0` in the common config. Git reports `false` and
  lists a main checkout. `remove` exits 2 and says the config
  does not show a main checkout. It does not call Git.
- Expected: For a false value accepted by the platform's Git,
  remove only the main note, with the usual rows and final notice.
  Keep the refusal on invalid values.

## Verified claims

- Round 07 D1: a CLI probe checked `**`, `***` and `****` in the
  middle and at the end. All six loaded the bare include and
  refused with exit 2, empty stdout, no Git call and no changes
  to either notes tree, registry or index. A single `*` stayed
  in one part. The named class checks also pass in `tests/cli.rs:44047-44104`.
- Round 07 D2: a CLI probe and `tests/cli.rs:41509-41605` checked
  all four closed note kinds and children hidden by their parent.
  The rows were gone from open views, history and `find`. The
  same commands in both copies gave the same rows and one fixed
  last line, with no note text, Git call or Git footer.
- Done when 1 and 2: checked `tests/cli.rs:40915,41215,41376,42659,43351`
  for states, views, dates, numbers, refusals, summaries, read-only
  calls, search and replace chains.
- Done when 3: checked the removal probes and assertions at
  `tests/cli.rs:41419,41610,41643,41865,41962,43053,43145,43653,43905`.
  These cover removal rows, no Git, `BLT_DIR`, linked and main
  notes, the current chapter and keeping foreign files. The new
  findings cover more linked checkout cases.
- Done when 4 to 6: checked `tests/cli.rs:38791,42039,42189,42569,42609,42700,42816,43242,43312,43381,43532`
  for move, rename, old links, pause and number limits.
- Done when 7 to 9: checked `tests/cli.rs:42816,42990` for
  failure and recovery, `tests/cli.rs:42313,42479,43351,43381,43439`
  for 1.5.x files, and `tests/cli.rs:19739,39489` for usage and
  docs. Read the role, guide, help and snapshot diffs.
- Done when 10: `cargo fmt --all -- --check`, `git diff --check`
  and `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  passed. `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet` each passed 598
  tests, 519 of them CLI tests, with 1 ignored.
- Beyond the handoff: compared the code's `wildmatch` with Git
  2.43.0 for 13,850 pattern and target pairs, including paths,
  branch names, case, stars, escapes and classes. Ran 53 more
  full CLI cases for local config and include rules. Confirmed
  the findings with CLI probes. Both sets of probes kept source
  files unchanged. No Git shim call occurred.
- No mutants: probes checked both behavior changes in this round.
  Other behavior tests did not change. No `Contract notes:` IDs
  were listed.

## Not verified

- Windows, file systems that ignore case, and other Git or C
  library versions. Run the same path, config and recovery tests
  there. The pattern set is not a proof of full Git support.
- The writing form `cargo fmt --all` was not run in this read-only
  audit. The format check passed.
