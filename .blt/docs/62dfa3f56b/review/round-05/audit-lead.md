# Audit: B159, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `e474f405d8c7`, untracked `3ee23f83160b`. Reviewed the diff from
the base, including new files. Probes used new dirs in `tmp/`. The dirs
were removed and Git status did not change.

## Findings

### lead-1 (P1) Remove refuses an unused Git include for a path with a non-ASCII letter

- Kind: normal use
- Where: `src/loop/issue.rs:660-675,691-694,1000-1014`.
- Problem: `gitdir/i:` treats every path with a non-ASCII byte as
  unknown. An include that does not match can then block `remove`.
- Reproduce: Make a normal main checkout named `Main-` followed by
  U+00E9, with one decision in `api`, and add a linked checkout. In
  `.git/config`, keep `core.bare=false` and add
  `[includeIf "gitdir/i:/does-not-exist/**"]` with `path = bare`. Put
  `[core]` and `bare = true` in `.git/bare`. With Git 2.43.0, the
  linked checkout reports `core.bare=false` and `show api` reads the
  main note. With a Git shim on `PATH`, `remove decision api 1` exits
  2: `the common .git config does not show a main checkout`. It makes
  no Git call and leaves the decision in place.
- Expected: Skip the include that does not match. Remove only the
  main note, without a Git call. Do not treat a matching include as
  unused.

### lead-2 (P1) Remove refuses a valid main checkout with other core settings

- Kind: normal use
- Where: `src/loop/issue.rs:174-181,320-334,978-983`.
- Problem: The lookup refuses every explicit `core.worktree` value
  and needs an explicit `core.bare` value. Both checks can refuse a
  checkout whose main path is clear.
- Reproduce: Make a normal repo and linked checkout, with one main
  decision in `api`. In one copy run `git config core.worktree MAIN`
  in `MAIN`, using its absolute path. In another run
  `git config --unset core.bare` in `MAIN`. In both copies,
  `git worktree list --porcelain` from the linked checkout lists
  `MAIN` first, not bare, and `show api` reads its note. With a failing
  Git shim, `remove decision api 1` exits 2 and leaves the decision in
  place. The shim records no call.
- Expected: Use the same main notes as `show` in both cases. Keep the
  refusal when there is no main checkout or its path cannot be found.

### lead-3 (P3) Plain show gives a closed label to a reopened decision

- Kind: normal use
- Where: `src/loop/navigate/views.rs:478-485`,
  `src/loop/navigate/model.rs:671-682`.
- Problem: Plain `show` uses the stored row, so an open decision can
  still say `replaced by decision N`. `find` calls the same row open.
- Reproduce: In `api`, add decision 1 and then decision 2 with
  `--replaces 1`. Close 2, reopen 1, and run `show api`. It prints
  `- 1 (DATE; replaced by decision 2): Original choice`.
- Expected: The open row is `- 1 (DATE): Original choice`. The
  replacement link stays in the notes and is shown in history when
  the decision is closed again.

## Verified claims

- Done when 1-3: checked the view, state, no-write, number, chain and
  remove assertions in
  `tests/cli.rs:40915,41215,41376,41466,41499,41721,41818,42515,42832,42924,43130,43432`.
  The test cases pass. See `lead-1` through `lead-3` for gaps.
- Done when 4-6: checked the move, rename, pause and number assertions
  in `tests/cli.rs:38791,41895,42045,42425,42465,42556,42595,43021,43091,43160,43311`.
  They cover old move links, refusal without writes, pause across
  calls, and number limits after removal, rename and new work.
- Done when 7-9: checked the file, recovery and legacy assertions in
  `tests/cli.rs:42169,42335,42595,42769,43130,43160,43218`. Checked
  usage and role assertions in `tests/cli.rs:19739,39489`, the navigator
  snapshots, help, role text and `loop/README.md`.
- Done when 10: `cargo fmt --all -- --check`, `git diff --check` and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  passed. `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet` each passed 594 tests
  with 1 ignored. Used the read-only format gate.
- Round 04 D1: checked by a probe. Created notes with the `v1.5.0`
  tool. Topic history skipped the moved thread without a write.
  Removing or renaming the new topic kept the old row and link in
  chapter history and kept the destination. See `tests/cli.rs:43218`.
- Round 04 D2: checked by a probe. A legacy link to `gamma.T1` kept
  both `open` and whole-topic `move` from reusing that ID. Rename to
  `gamma` also kept the reserve. Removing legacy history did not free
  an old ID. See `tests/cli.rs:43021,43160,43311`.
- Round 04 D3: checked by a probe. Continued values, an unused
  `onbranch:`, a matching ASCII `gitdir/i:` and a quoted path with a
  tab found the same notes as `show`. An empty `include.path` refused
  and made no write. The Git shim recorded no calls. The tests also
  check a bare clone, a local include, a symlink in the Git path and
  unchanged branch notes, registries and indexes. See `lead-1` and
  `lead-2` for cases that still fail.
- No mutants: probes checked the changed behavior. Text and snapshots
  need none. No `Contract notes:` IDs were listed.

## Not verified

- Windows, file systems that ignore case, and Git versions other than
  2.43.0. Run the linked checkout, rename and recovery tests there.
- Other Git config forms were not checked in full. Keep safe refusal
  when a setting may change the main checkout and cannot be read.
