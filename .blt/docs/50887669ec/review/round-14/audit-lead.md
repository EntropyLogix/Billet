# Audit: B129, round 14 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `975fc7341d53ccd5bd31b3aad537f54fc541306f`,
diff `6fc53ad4ca60`, untracked `7f6f4ba9565f` (`blt-loop status B129`
before and after the audit). HEAD is the stage 2 commit; `git diff HEAD`
and the new files are the stage 3 diff. I read the change since round 13
as a diff against the round 13 CI commit
`f6852d3036adc10d193c028ee99cd7c8981ef307`: `src/loop/navigate.rs`,
the new `src/loop/navigate/batch.rs`, `src/loop/config.rs` (`fs_path`
and `read_loop_file` take the root) and `src/loop/json.rs` (BOM).
`git status --short` of the worktree did not change during the audit.

## Findings

### lead-1 (P1) Navigator refuses when HOME is missing or read-only

- Kind: normal use
- Where: `src/loop/navigate/batch.rs:261-279` (`Scope::open`),
  `:324-346` (`publish`); `src/loop/navigate.rs:1952-1953`.
- Problem: every navigator call now locks and canonicalizes the home
  folder, and every write puts a journal in `~/.blt-loop-navigator`.
  `v1.5.0` needs neither. When HOME does not exist, all navigator
  commands refuse, also `show` and the start. When HOME is read-only
  (for example an agent sandbox that lets the agent write only in the
  project and temp folders), every write refuses and names a notes
  file that is not the cause. This is a new refusal, not one of E1-E6.
- Reproduce: probe script, run once with the `v1.5.0` script
  (`git archive v1.5.0 loop`) and once with `target/debug/blt-loop`,
  in a new repository after `blt init` and `navigate make`:
  - `HOME=<missing dir> blt-loop navigate topic one`: `v1.5.0` exit 0,
    `Topic one added`. Rust exit 2, `blt-loop: cannot lock or recover
    navigator notes: No such file or directory (os error 2).`
  - `chmod 555 "$HOME"; blt-loop navigate topic two`: `v1.5.0` exit 0,
    `Topic two added`. Rust exit 2, `blt-loop: cannot write
    <repo>/.navigator/topics/two.md`; the topic is not made.
- Expected: with a missing or read-only HOME, each navigator command
  gives the same exit code, output and files as `v1.5.0`, and the
  round 13 D1 and D2 guarantees stay (overlap, stopped call, undo).
  A write that fails names the path that failed.

### lead-2 (P2) A journal that cannot be undone blocks all projects with no path

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:352-375` (`recover`),
  `src/loop/navigate.rs:1952-1953`.
- Problem: the journal is one per home. When its undo fails, every
  navigator call of that user refuses, also in other projects whose
  notes the journal does not touch. The message names no path and no
  next step, so the person cannot see what to repair. E3 asks for
  the real error.
- Reproduce: build `tests/loop_navigator_fault.c`; in project A, after
  `navigate make`, start `navigate topic new` with
  `BLT_TEST_NAV_PAUSE_AT=<A>/.navigator/index.md` and kill it at
  `nav-paused` (`~/.blt-loop-navigator/active` stays). Run
  `chmod 555 <A>/.navigator/topics`. In project B, `navigate make`
  exits 2 with `blt-loop: cannot lock or recover navigator notes:
  Permission denied (os error 13).` After `chmod 755` it works.
- Expected: the refusal names the file that cannot be put back (and
  the journal), in the `blt-loop: <message>` form of E3. A call whose
  notes and loop file the journal does not touch is not blocked by it.

## Verified claims

- Previous decision, D1 (overlap and stop): `tests/cli.rs:37134`
  pauses `topic alpha` at the index rename with an `LD_PRELOAD` shim,
  sees `nav-blocked` from `topic beta` and `show alpha`, then asserts
  both index rows, no leftovers and no journal. `:37188` does the same
  for two projects with one loop file and asserts both entries and
  `keep`. `:37242` kills at the index rename; the next call shows the
  old index, no new topic, no temp, and the retry works. Mutants M1
  (no `lock`), M2 (no rollback of an active journal) and M10 (cleanup
  keeps `.old` backups) fail these tests. The tests use a pause on
  stdin, not a timing race.
- D2: `:37273` fails the last index rename after the topic rename and
  asserts exit 2, old bytes, mode `0640`, same device and inode, no
  leftovers, retry. M4 (copy to backup in place of rename) fails it.
  Written golden `navigate/linux-late-index-write` expects `files: {}`
  and a working retry; M3 (rollback keeps new files) fails it and the
  kill test. Early refusals stay at `:36530` and `:36679`.
- D3: written golden `navigate/unix-topic-list-read` expects exit 2,
  `cannot read <case>/work/.navigator/topics; the notes did not
  change.` and `files: {}`. M5 (failed list read as empty list) fails
  the goldens.
- D4: `:37324` runs shell and Rust `place` on a named pipe with no
  writer and compares exit code, stdout, stderr, notes and loop file.
  M9 (loop file reader accepts a non-file) fails it.
- D5: recorded `navigate/bom-config` and `navigate/bom-loop-file`.
  M8 (no BOM strip) fails the goldens.
- D6: recorded `navigate/unix-relative-xdg` runs from `work/sub`,
  writes `work/rel/blt/loop.json`, prints `rel/blt/loop.json`, and the
  root call reads it. M7 (path not joined to the root) fails the
  goldens.
- D7: written golden `navigate/move-thread-limit`: call 0 refuses with
  `files: {}`; call 1 writes `T9223372036854775806` and
  `T9223372036854775807`. M6 (no limit check) fails the goldens.
- Mutants were made in a copy of the worktree in a temporary folder;
  each ran only its tests, and all ten were caught. No other points
  have new tests in this round; text points need no mutant.
- Recorder: in that copy, with tag `v1.5.0`,
  `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden
  loop_goldens` passed and `diff -r` with the worktree's
  `tests/golden` showed no change. The three new recorded cases are
  from the release.
- Gates (worktree): `cargo fmt --check`,
  `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo test --locked` (13 + 23 + 433 + 18), `cargo +1.89 test
  --locked` (same counts) and `cargo clippy --locked --target
  x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D
  warnings` all exit 0.
- Handoff line references (`tests/cli.rs:36530`, `:36679`, `:37134`,
  `:37188`, `:37242`, `:37273`, `:37324`, `tests/loop_golden.rs:991`)
  point at the named tests.
- CI: not checked, as the night mode note of 2026-12-10 21:13:50 says.
- Contract notes: the three new written cases have reasons in the
  handoff and match E3. The contract has no `Contract notes:` IDs.
  No probe left `~/.blt-loop-navigator` in the real home.
- Only this report is used; no other auditor report is in the round.

## Not verified

- Windows: the lock is a `Local\` named mutex, so two Windows logon
  sessions of one user may not share it. A Windows run of two
  overlapping calls from two sessions would confirm it.
- Calls of one set of notes from two different HOME values (another
  user, `sudo`, an agent with its own HOME) are not locked against
  each other; the handoff says so. Not probed.
