# Audit: B113, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `d97bec0eabdaeea82a34183a5707f2438f367aa4`,
diff `ef849e0ac8c6`, untracked `ba48eb785a2e`.

## Findings

### lead-1 (P1) Start reads topics and writes the index

- Where: `loop/bin/loop:5602-5617,5769-5775`.
- Problem: Start rebuilds the index from the topic files before it prints
  it. It even replaces an unchanged index. The Git check runs before the
  write, so it can miss the new change to the index.
- Reproduce: Run `navigator make` and `navigator topic api`, then commit
  the notes in a test Git tree. Run `navigator`; `stat` shows a new inode
  for `index.md`. Add a `topics/web.md` by hand and run `navigator` again.
  Start lists `web`, Git shows `index.md` changed, and the start warning
  names only `topics/web.md`.
- Expected: Start reads the saved index and the open threads. It does not
  read topics or write notes. A note change command keeps the index up to
  date.

### lead-2 (P1) An existing empty notes directory does not work at start

- Where: `loop/bin/loop:5620-5629,5661-5669,5757-5762`.
- Problem: Start treats an existing empty directory as ready, but the
  first topic fails because there is no `topics/` directory.
- Reproduce: Set `loop.navigator` to an empty directory that already
  exists. Run `navigator`; it shows the directory without a setup hint.
  Run `navigator topic api`; it exits 2 with `cannot write`.
- Expected: The navigator can start using an existing empty directory, or
  it tells the person what setup is needed. It does not show it as ready
  when it is not.

### lead-3 (P1) A failed place command saves the bad path

- Where: `loop/bin/loop:5643-5652`.
- Problem: `place` saves the path and prints success text before it can
  make the notes directory. If setup fails, later starts use the bad path
  instead of the last working one.
- Reproduce: Run `navigator place` with a new directory path, then run
  `navigator place` with the path of a regular file. The second command
  exits 2, but the loop file holds the file path and the next start uses
  it.
- Expected: A failed `place` does not save the bad path or say the
  directory was made. Start still uses the last working path.

### lead-4 (P1) The index counts lines outside Decisions

- Where: `loop/bin/loop:5606-5612`, `loop/README.md:509-514`.
- Problem: A dated list item in any part of a topic counts as a decision.
- Reproduce: Add one decision to `api`, then add `## References` and
  `- 2026-12-06: Meeting minutes` below it by hand. Run
  `navigator open api "Add references"`. The index says `2 decisions`.
- Expected: The index says `1 decisions`: only the dated item in
  `## Decisions` counts.

### lead-5 (P2) The Git message lists files that are not notes

- Where: `loop/bin/loop:5594-5599,5769-5777`, `loop/README.md:537-540`.
- Problem: The Git check lists all changes in the chosen directory. On
  start it also puts the message before the index and rules, not at the
  end as the README says.
- Reproduce: In a test Git tree, run `navigator place .`, make a change to
  `source.txt`, and run `navigator topic cli`. `Not committed:` includes
  `source.txt`. Run `navigator`; its `Not committed:` line is before
  `--- index ---`.
- Expected: Name only uncommitted notes for this navigator. Put the line
  at the end as shown in the README.

### lead-6 (P2) Invoke tells the agent to ask for an issue ID

- Where: `loop/roles/invoke.md:10-12,22-30`.
- Problem: The text says `navigator` always runs here, but also says to
  ask for an issue and to run `ROLE ID`. `navigator` is for the project
  and accepts no issue ID.
- Reproduce: With `{"invoke":"here"}` or `{"invoke":"session"}` in a test
  loop file, run `blt-loop invoke`. Read the output for a request to start
  the navigator: it gives both rules, with no exception from `ROLE ID`.
- Expected: When allowed and asked, run `blt-loop navigator` here without
  an issue ID. With `invoke` off, do not start it from words.

### lead-7 (P2) The linked worktree path test misses the wrong base

- Where: `tests/cli.rs:25133-25158`.
- Problem: The main and linked checkouts are siblings. `../notes` reaches
  the same directory from either, so the test cannot prove that the path
  is resolved from the main checkout.
- Reproduce: In a copy, make the configured path relative to `CODE` when
  it is set, else `ROOT`. Run `cargo test --locked --test cli
  loop_navigator_finds_the_notes_directory -- --exact`. The test passes.
- Expected: Test a path that differs between the two bases, such as
  `nav-notes`. The test fails when the code uses the linked worktree.

## Verified claims

- `loop_navigator_keeps_topics_threads_and_an_index`: checked the index,
  done date, preservation of the done line, open thread output and the
  Git warning before and after commit. Mutants for a wrong per-topic
  count, a missing done date, a missing Git warning and a wrong default
  directory failed at `tests/cli.rs:25078,25099,25039,25018`. Start
  output shows only open threads, but the probe found the extra reads
  and write in `lead-1`.
- `loop_navigator_finds_the_notes_directory`: checked the set path,
  path refusals, the personal override, `~`, `place` and the bad loop file
  warning. Mutants for an ignored override and a Git warning outside Git
  failed at `tests/cli.rs:25198,25145`. The wrong linked worktree base
  mutant passed (`lead-7`); a separate `nav-notes` probe confirmed the
  current code uses the main checkout. Ignored notes made no Git warning
  in that probe.
- `loop_navigator_asks_the_language_at_the_first_start_only`: checked the
  first prompt, stored answer, no prompt after the answer and a prompt in
  another project. A mutant that ignores the saved answer failed at
  `tests/cli.rs:25261`.
- `loop_shows_people_only_the_usage_forms` checks the internal forms and
  compares the person forms with the skill hint (`tests/cli.rs:16070-16193`).
  `loop_report_states_and_refusals` checks the help text at
  `tests/cli.rs:22727`. No mutant: text.
- Compared `loop/roles/navigator.md` with the draft named in the contract.
  It keeps the draft rules, including `--if-hash` (B110 is in the base).
  Read the role and config text changes. No mutant: text and config.
  The probe of the rendered invoke rules found `lead-6`.
- Ran start, make, place, language, topic, decide, open, done and show in
  new test directories. Probes and mutant copies were removed. Git
  status did not change in either checkout during these checks.
- README gates passed: `cargo fmt --all -- --check`, `cargo clippy --quiet
  --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`
  and `cargo +1.89 test --quiet --locked`. Both suites passed 13 lib and
  292 CLI tests. Test files were outside the checkouts as `TESTING.md`
  says, on a temp path without `work` (`tests/cli.rs:12464` checks that
  word in output).

## Not verified

The checks cover the tool output and role text, not what an agent would
say in a live navigator session.
