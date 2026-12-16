# Audit: B159, round 09 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `1abae51752ae`, untracked `8d2db03267eb`. Read the changes from
the branch base, including the new files. Probes wrote only in fresh
dirs under the ignored `tmp/` in the main checkout. Git status in both
checkouts stayed the same after each probe.

## Findings

### lead-1 (P1) Remove can delete a branch note when the main checkout is missing

- Kind: normal use
- Where: `src/loop/issue.rs:156-161,264-265`, reached from
  `src/loop/navigate.rs:1498-1504`.
- Problem: A failed Git lookup takes the same path as being outside
  Git. It can select the linked checkout's `.blt` and delete a different
  note with the same number.
- Reproduce: Commit `.blt` in a test repo and add a linked worktree.
  Put a different decision at `api 1` in each notes dir; use
  `BLT_DIR=.blt` to set up the branch copy. Without `BLT_DIR`, `find`
  selects the main copy. Move the main checkout to a new path without
  repairing the worktree link. In the linked checkout, Git
  `rev-parse --show-toplevel` exits 128, but
  `navigate remove decision api 1` exits 0 and deletes the branch
  decision. The moved main note and Git index stay the same. A Git
  shim that fails just `rev-parse --show-toplevel` gives the same
  result without moving the checkout.
- Expected: Refuse without changing notes, registries or indexes when
  a linked checkout's main checkout cannot be found and `BLT_DIR`
  is not set. Keep shared lookup and removal outside Git.

### lead-2 (P1) Remove can delete notes beside a bare repository

- Kind: rare system
- Where: `src/loop/issue.rs:107-122,187-203,245-253`.
- Problem: Shared lookup trusts the first row of `git worktree list`.
  When the linked checkout has `core.bare=false`, Git can omit `bare`
  from that row even if the common repo is bare. `remove` then uses
  the folder above the bare `.git` as a main checkout.
- Reproduce: Use a bare clone at `PARENT/.git`, valid notes and `.blt`
  in `PARENT`, and a linked worktree with its own notes. Give each
  notes dir a different `api 1`. First check that `navigate remove
  decision api 1` from the linked worktree refuses. Enable
  `extensions.worktreeConfig` in the bare repo and set
  `git config --worktree core.bare false` in the linked checkout.
  Common `core.bare` is still `true`. The first `git worktree list
  --porcelain -z` row has no `bare` field. The same remove command
  now exits 0, deletes the decision in `PARENT` and leaves the
  branch copy alone.
- Expected: Refuse without changing either set of notes, both
  registries or the Git indexes when there is no main checkout. Keep
  the `BLT_DIR` override and use Git commands, not a Git file reader.

### lead-3 (P1) Chapter removal can delete a new foreign file

- Kind: forced failure
- Where: `src/loop/navigate/edits.rs:717,748-763`;
  `src/loop/navigate/model.rs:1115-1144`.
- Problem: Chapter load checks each topic file. Remove then lists
  the dir again and stages every `.md` path it finds. That second
  list may contain a file the model never checked.
- Reproduce: Make `zed.api` and add a decision. Run `navigate remove
  chapter zed` with a Linux read shim that adds `foreign.md` beside
  `api.md` on the first successful read of `api.md`. Give the new
  file plain text with no format mark. Remove exits 0 and deletes
  `foreign.md` without a removal row for it. As a control, the same
  file placed there before the command makes it refuse and keep
  both files.
- Expected: Do not stage any path that was not checked as a notes
  file. Leave `foreign.md` alone.

### lead-4 (P2) The guide gives two Git rules for remove

- Kind: normal use
- Where: `loop/README.md:679-680,708-715`.
- Problem: The first passage says `without Git` and the general
  footer rule says `each change`. The next passage correctly says
  that `remove` uses Git for lookup only and never gives the footer.
- Reproduce: Read both passages in `## Navigator` and compare them
  with `navigate` at `src/loop/navigate.rs:1498-1504` and the Git-call
  and output assertions at `tests/cli.rs:41647-41740`.
- Expected: State one rule in the guide: `remove` uses shared lookup
  and makes no Git calls after it. Exclude `remove` from the general
  `Not committed:` rule.

## Verified claims

- Contract 1: `tests/cli.rs:40916,42449,43030` check the four close
  and reopen forms, hidden rows, history hints, `general`, refused
  edits and note bytes after reads.
- Contract 2: `tests/cli.rs:41216,41377` check changed summaries,
  decision numbers, literal `--replaces`, exact search hits and
  reopening a chain with an open member under a closed parent.
- Contract 3: The six `loop_navigator_remove` tests pass. The linked
  test checks Git calls against `find`, both registries, both Git
  indexes and the other notes dir, with and without `BLT_DIR`.
  Tests also pass for closed and open notes, exact output, files
  not made by the tool, use outside Git, a submodule and a separate
  Git dir. `tests/cli.rs:41072-41075` checks the `general` refusal.
  `git diff HEAD -- src/loop/issue.rs src/store.rs`
  is empty, and `navigate` calls `issue::locate` for every command.
  The new probes show three cases these tests do not catch
  (`lead-1` to `lead-3`).
- Contract 4: `tests/cli.rs:38791,41829,42606,42921` check whole-topic
  links, moved notes, refusals and the current chapter on rename.
- Contract 5: `tests/cli.rs:41979,42991` check the pause in separate
  calls, all allowed forms, the resume hint before target checks,
  and no note or settings change on refusal.
- Contracts 6 and 8: `tests/cli.rs:42103,42269,42359,42399,42490,
  42921,43030,43060,43118,43211` check the number limits, stale index,
  old done and moved threads, and old text and dates across edits.
- Contract 7: `tests/cli.rs:42606,42780` stop or fail a write after
  a path change. They check empty success output, old files, and
  cleanup. A failure after commit keeps the removal.
- Contract 9: The usage test, the role and guide test, and the loop
  prompt snapshots pass. The guide still needs `lead-4`.
- Contract 10: `cargo fmt --all -- --check`, `git diff --check`,
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  and both full `cargo test --offline --locked --quiet` runs passed.
  Rust 1.100.0 and 1.89.0 each had 594 passes and one ignored test.
  Linux, Git 2.43.0. Did not run `cargo fmt` in write mode.
- Round 08 D1-D5: The 2026-12-16 contract and navigator note set aside
  all five Git reader changes. The reader is gone. No `Contract notes:`
  IDs were listed for this round.
- Mutants: None. The changed high-cost tests are for contract 3;
  checked that point by probes of Git lookup failure, a missing
  main checkout, a bare repo and a foreign file during removal.
  Other behavior tests did not change this round. Text needs no
  mutant.

## Not verified

- Windows, macOS, older Git, and file systems that ignore letter case.
  Run the same probes and gates there to check those cases.
