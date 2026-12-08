# Audit: B115, round 02 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B115 --extra` reported a match with the handoff: HEAD
`10beaa0c7cc2ccc02d249145d860144674104808`, diff `10997e71ba79`,
untracked `e69de29bb2d1`. I read the diff from the merge base with `main`,
including worktree changes. `git status --short --untracked-files=all`
showed the same four changed files after the probes.

## Findings

### 2-1 (P1) Move reports success with a broken index

- Where: `loop/bin/loop:9590-9601`, `loop/bin/loop:9966-9980`.
- Problem: `nav_index_text` does not check if it could read a topic. It
  writes a row with no decision count and returns success. `move` puts
  that index in place after moving the topic and threads. The next start
  refuses the index, even after the read error is gone.
- Reproduce: In new notes, add `general.api` with a decision and an open
  thread, and add chapter `zed`. Put an `awk` shim first on `PATH` that
  exits 2 without output only when its last argument ends in
  `/chapters/zed/topics/api.md`. Run `blt-loop navigator move general.api zed`.
  It exits 0 and prints `Moved topic general.api to zed.api`. The target
  index contains `- api: decisions , open threads 1`. Run start without
  the shim; it exits 2 and says the index was not made by blt-loop.
- Expected: Refuse the move on a read error while making either index.
  Leave the topic, threads and both valid indexes as they were.

### 2-2 (P1) A failed undo removes the backup it could not put back

- Where: `loop/bin/loop:9986-10010`.
- Problem: `nav_move_undo` calls `nav_move_clean` even when a backup could
  not be put back. This removes the saved copy while the live notes are
  still out of sync.
- Reproduce: Add `general.api` with one open thread and `zed.db` with one
  open thread. Run `blt-loop navigator move general.api zed` with an `mv`
  shim that fails on target `chapters/zed/index.md` and on target
  `chapters/zed/open.md` only when the source is a `*.bak.*` file. The move
  exits 2 and says it cannot undo the change. The topic is back in
  `general`, but `zed/open.md` still has the copied `api` thread and no
  backup remains.
- Expected: A failed move leaves both chapters as they were. If a second
  file error blocks undo, keep the saved copies that are still needed and
  name them in the refusal.

### 2-3 (P2) Undo changes note file permissions

- Where: `loop/bin/loop:9957-9965`, `loop/bin/loop:9993-10010`;
  `tests/cli.rs:31939-31953`, `tests/cli.rs:31996`.
- Problem: `mktemp` makes backups with mode `0600`. Plain `cp` into an
  existing backup does not keep the old mode. Undo replaces the originals
  with those backups, then says the notes did not change. The test checks
  bytes and paths, not modes.
- Reproduce: Set root `open.md` to `0640`, root `index.md` and
  `chapters/zed/open.md` to `0644`. Move a topic with an open thread from
  `general` to `zed`, with an `mv` shim that fails only on the target
  `chapters/zed/index.md`. The files have the same bytes after the refusal,
  but all three modes are now `0600`.
- Expected: A refused move leaves the original access to each file in
  place. The write failure test also checks the modes.

### 2-4 (P3) The README says every command needs a prefix

- Where: `loop/README.md:605-615`.
- Problem: The README says each command needs `CHAPTER.TOPIC` or
  `CHAPTER.T3`. Start takes no name; `use` and `chapter` take a chapter
  name without a prefix.
- Reproduce: With a chapter `zed`, run `blt-loop navigator` and
  `blt-loop navigator use general`. Both work without a prefix, as the
  command forms in the same README section say.
- Expected: Name the five commands that need a full topic or thread ID.
  Give `move` its own rule for the source topic.

## Verified claims

- Gates passed: `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `cargo clippy --quiet --locked --all-targets -- -D warnings`,
  `cargo test --quiet --locked`, and `cargo +1.89 test --quiet --locked`.
  Both test runs passed 13 unit and 355 CLI tests.
- D1: `tests/cli.rs:31981-32010` checks bytes, paths, start and both
  `show` calls after a failed rename at each of five steps. Skipping undo
  in a copy failed at line 31996. The extra fault probes found 2-1 to
  2-3. In contrast to the handoff, `loop/bin/loop:9966-9976` makes the
  indexes after the first live file changes.
- D2: `tests/cli.rs:31574-31590,32047-32062` checks start and a named
  command with another chapter's files unreadable. Two mutants, reading
  root `open.md` in `nav_layout` or checking all of `general` in
  `nav_start`, each failed at line 32054. In a probe, `start` with `zed`
  current also worked with both the root topic and `open.md` unreadable,
  and printed the correct count and order `general`, `1`, `zed`.
- D3: `tests/cli.rs:32064-32102,32190-32206` checks an unreadable current
  file, bad names, the missing mark and repair with `use general`.
  Reading `current.md` in `nav_layout` failed at line 32069. A probe
  checked that a well-formed but missing chapter name gives the repair
  line and works after `use general`. The README has the D3 rule.
- D4 and old notes: `tests/cli.rs:32110-32127` checks the name error
  before the missing notes error. Swapping the checks failed at line
  32110. The existing foreign-file tests at line 31235 and bare thread
  tests at lines 30935-30942 passed. A probe with an empty `chapters/` and
  `current.md` kept the old start view, and `show general.api` worked.
- Chapter views and scope: `tests/cli.rs:31474-31648` checks chapter
  updates, `Chapter: CHAPTER (TEXT)` in start and `use`, kept chapter,
  named writes and full thread IDs. Fixing counts at zero failed at line
  31563. Allowing bare topic names with chapters failed at line 30821 in
  the helper called from the prefix test at lines 31660-31663. The same
  test checks lowercase thread IDs, case in chapter names and chapter
  output at lines 31676-31769.
- The normal move test at `tests/cli.rs:31788-31935` checks whole-file
  bytes, original dates, new numbers, done threads, both indexes,
  refusals, and the `done` link. Using today's date for the new thread
  failed at line 31892.
- Git output is checked at `tests/cli.rs:32139-32176`, including root
  `about.md`, `current.md` and chapter files. Role text matches the
  design word for word except the agreed Start step 4. `loop/SKILL.md`
  has no diff from the base. The usage test at lines 17641-17733 and the
  docs test at lines 32232-32290 passed. I read `NAV_USAGE` as well.
  No mutants for Git output, usage or role text: these are output text
  and docs checks. No mutants for the extra fault cases: the probes
  showed the failures in the code as it stands.

## Not verified

None.
