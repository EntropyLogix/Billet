# Audit: B129, round 13 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `975fc7341d53ccd5bd31b3aad537f54fc541306f`,
diff `8085c8e803c4`, untracked `12a8659266d2`. `git diff HEAD` and the
new files are the stage 3 diff. HEAD is the stage 2 commit. A separate
index and object store gave tree `e72f3c897c3ab436e8b2c3bc47f4c47abb8ea9b3`,
the tree of CI commit `f6852d3036adc10d193c028ee99cd7c8981ef307`.

## Findings

### lead-1 (P1) Parallel writes lose notes or settings

- Kind: normal use
- Where: `src/loop/navigate.rs:575-630`, `:1388-1409`, `:1282-1293`.
- Problem: each call can write an index or loop file made from an old
  view. Two calls can report success but leave a bad index or lose a
  setting.
- Reproduce: after `navigate make`, start `navigate topic alpha` and
  `navigate topic beta` at the same time. In 2 of 15 Rust runs both
  returned 0 and the next `navigate show alpha` refused; in 15 runs
  of `v1.5.0` this did not happen. To make it repeat, stop alpha just
  before its rename of `topics/alpha.md`, run beta to completion, and
  let alpha finish. Both files exist; the index lists only alpha.
  With two projects and one loop file, stop `place` in project A before
  it replaces `loop.json`, run `place` in project B, then let A finish.
  B's notes exist but its new loop file entry is gone. Both calls exit 0.
- Expected: the two writes keep both changes, or one refuses without
  changing any file. A navigator read must not see a half-made change.

### lead-2 (P1) A stopped write leaves notes unusable on retry

- Kind: forced failure
- Where: `src/loop/navigate.rs:611-630`.
- Problem: if the process stops between renames, no later call can
  finish or undo the change.
- Reproduce: after `navigate make`, stop `navigate topic new` just
  before the rename of `index.md.tmp.*` to `index.md`, then kill it.
  `topics/new.md` and the temp index are still present. Running
  `navigate topic new` again returns 2 and says `topics/new.md` was
  not made by blt-loop.
- Expected: after the stop, the next call can read the notes and
  retry. It sees the old state or the full change, with no stray
  temp files.

### lead-3 (P1) Undo changes file access and hard links

- Kind: forced failure
- Where: `src/loop/navigate.rs:527-559`, `:582-619`.
- Problem: undo rewrites old bytes in a new file with mode `0600`,
  instead of leaving the old file intact.
- Reproduce: make `topics/api.md` with `navigate topic api`. Set its
  mode to `0640` and hard-link it to a file outside the notes. Run
  `navigate decide api 'Keep v2'` with a shim that returns `EIO`
  only for the temp-to-index rename. Exit is 2 and all bytes match
  the old bytes, but the topic is now `0600` and the hard link is
  no longer to the same file.
- Expected: a refused change keeps the old files, their permissions,
  and their links.

### lead-4 (P1) A directory read failure drops topics from the index

- Kind: forced failure
- Where: `src/loop/navigate.rs:223-233`, `:870-897`, `:1398-1409`.
- Problem: `glob_md` treats a failed directory read as an empty
  list. The notes still contain each old topic, but the new index
  drops them.
- Reproduce: make notes and add topic `current`. As the file owner
  without root access, set `topics/` to `0300` and run
  `navigate topic next`. It exits 0; after putting the mode back, both
  topics are present and the index lists only `next`. The released
  shell also misses the failed read but writes `- none`, not the
  same bytes as Rust.
- Expected: if the topic list cannot be read for the new index,
  refuse, name the path and leave the notes unchanged.

### lead-5 (P1) A named pipe at the loop file path hangs `place`

- Kind: rare system
- Where: `src/loop/config.rs:439-442`, `src/loop/navigate.rs:583-589`.
- Problem: the loop file reader treats a named pipe as missing,
  but the write reads it to save old bytes. This blocks without a
  writer.
- Reproduce: in a test project, use `mkfifo` for
  `$XDG_CONFIG_HOME/blt/loop.json`, then run `navigate place notes`
  with no pipe writer. Rust times out and leaves a new `notes/`
  directory with no index. In the same test, `v1.5.0` returns 0 and
  writes the loop file and notes.
- Expected: the same files and result as `v1.5.0`, with no wait
  for a pipe writer.

### lead-6 (P1) A UTF-8 BOM makes a valid config fail

- Kind: normal use
- Where: `src/loop/json.rs:31-37`, `src/loop/config.rs:104-106`,
  `:444-449`.
- Problem: the Rust reader rejects a UTF-8 BOM at the start of JSON.
  The `jq` 1.7 reader of `v1.5.0` accepts it.
- Reproduce: add bytes `EF BB BF` before a normal `.blt/config.json`
  and run `navigate`. The shell returns 0; Rust returns 2 with
  `is not valid JSON`. With the same prefix on
  `$XDG_CONFIG_HOME/blt/loop.json` containing `{"invoke":"off"}`,
  `navigate place notes` succeeds in the shell but Rust refuses.
- Expected: both inputs have the same exit code, output and resulting
  files as with the `v1.5.0` reader.

### lead-7 (P1) A relative XDG path writes settings in the wrong directory

- Kind: normal use
- Where: `src/loop/navigate.rs:2093-2106`, `:1263-1293`;
  `loop/bin/loop:333`.
- Problem: the shell changes to the registry root before loading
  settings. Rust opens a relative loop file from the caller's
  directory.
- Reproduce: with a registry at the project root, run
  `XDG_CONFIG_HOME=rel blt-loop navigate place notes` from a child
  directory `sub/`. On Linux `v1.5.0` writes `rel/blt/loop.json` at
  the root. Rust writes `sub/rel/blt/loop.json` but reports success.
- Expected: the root and its child use the same loop file at the
  path used by `v1.5.0`.

### lead-8 (P1) Move can write a thread ID that the count cannot use

- Kind: rare system
- Where: `src/loop/navigate.rs:1429-1444`, `:1728-1740`.
- Problem: `move` checks the first ID, then adds IDs for more threads
  without the same limit.
- Reproduce: make chapters `general` and `infra`, with two open
  threads for `general.api` and one for `infra.ops`. Set the last
  ID in `infra/open.md` to `T9223372036854775806`. Run
  `navigate move general.api infra`. It succeeds and writes
  `T9223372036854775808` for the second thread. The next
  `navigate open infra.ops another` refuses on that value.
- Expected: apply the same ID limit to the whole move. If all IDs
  cannot be made, it refuses before changing the notes.

### lead-9 (P2) The topic test does not fail the late index write

- Kind: forced failure
- Where: `tests/cli.rs:36679-36704`;
  `tests/golden/loop/navigate/unix-permissions/recipe.json` call 5;
  `src/loop/navigate.rs:588-618`.
- Problem: read-only folder tests fail while making the index temp
  file, before the topic file is put in place. They do not check
  Done when 3 for a failed index write after that point.
- Reproduce: mutant M12 skips removing a new file on undo
  (`None => true` at line 618). All 19 navigator CLI tests and the
  `unix-permissions` and `unix-all-or-nothing` golden cases pass.
  A shim that fails only the final index rename after a new topic
  is put in place does reach the rollback. The unmutated program
  removes the new topic, restores the file list and returns 2.
- Expected: a test makes the later write fail and checks that the
  topic file and any temps are gone, and the notes still work.

## Verified claims

- Round 12 D1: HEAD is the stage 2 commit. The `navigate` dispatch
  and hand-off are on (`src/loop/main.rs:192`, `loop/bin/loop:11286`).
  `handoff_execs_ported_but_not_unported_commands` tests both
  `navigate` and `invoke`. The stage has 14 recorded and 4 written
  cases with 281 calls. The recorder, run in a fresh local copy, used
  `git archive v1.5.0 loop` and changed none of 122 golden files.
  The recorded sample files' birth times precede the new Rust files.
  `usage` checks 19 refused forms; the other recipes cover the
  no-arg start and all subcommands. The full replay passed both
  shell and hand-off on Linux; M1 and M19 check those seams.
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo test --locked`, `cargo +1.89 test --locked` and
  `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  exit 0. Both full suites passed 482 tests, including 428 CLI tests.
  `git diff --check HEAD` passed. Nothing was installed from the branch.
- CI run `48595358884` uses the same tree and passed on Ubuntu,
  macOS and Windows. `gh run view` reports `success` for the run
  and all three jobs.
- G7 and E1: I read the removed shim cases and the new assertions at
  `tests/cli.rs:36473-36704`. The permission cases cover early failure
  and no left files; they do not prove late undo (lead-2, lead-3, lead-9).
  Rust does not call tools to check a name or read the index inputs
  after `decide`, `open` or `done` starts to put files in place. No
  name-tool or post-write index-read mutant is used for those paths.
  The Rust probe ran `make` and `topic` with only `git` and `blt`
  on `PATH`. The written `unix-permissions` case passed without
  shell tool error lines; it is not a recorded case.
- File cases: checked by a probe for a non-file loop path, a
  non-file `chapters` path, a locked topic directory and a path ending
  in a line break. I also read and ran the goldens for missing, empty,
  unreadable and foreign files. Batch failure: checked by a probe that
  fails the final index rename, as well as the early write refusals.
- Parallel work and retry: checked by a probe on one notes directory,
  two projects with one loop file, and a killed write followed by a new
  call. See lead-1 and lead-2. The main registry was not changed by any
  probe.
- Repository cases: checked by a probe in a nested checkout and in a
  Git submodule. Each used its own registry. The linked worktree CLI
  test asserts the main checkout and notes path with no final slash
  (`tests/cli.rs:35524-35555`). Renames of repository branches and
  long histories are not used for navigator actions: they do not read
  the branch history. A cross-device topic move is not verified.
- System cases: checked by a probe on Linux with Git 2.43.0, English
  UTF-8 and C locales, and a notes path of about 760 bytes with spaces.
  CI covers the other OSes for the replay cases that run there; no
  separate case-folded file system probe or local second Git was used.
- Mutants in fresh copies: M1 hand-off; M2-M11 the success paths for
  `make`, `place`, `topic`, `decide`, `open`, `done`, `show`,
  `chapter`, `use`, `move`; M13 failed thread count; M14 temp cleanup;
  M15 write before preparation; M16 day filter; M17 no-arg start;
  M18 registry path line break; M19 usage refusal. Each was caught
  by the matching CLI, golden or unit test. M12 survived (lead-9).
  The other failure and system points above use probes or do not run
  that path. Text and config entries do not need mutants.
- Only the lead report is used. The handoff names the four written
  cases and each removed shim case. It calls out the two E3 paths
  that no longer use shell tools. No Contract notes ID is missing.

## Not verified

- No probe of a topic move across file systems, a case-folded file
  system, or a different local Git version. Run the same navigator
  probes in those setups to check them.
