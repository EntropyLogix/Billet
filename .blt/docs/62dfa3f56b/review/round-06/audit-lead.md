# Audit: B159, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `41e9d198646d`, untracked `ec00214e0402`. Checked against the base,
including new files. Probes used new dirs in `tmp/`. The dirs were removed
and Git status was unchanged.

## Findings

### lead-1 (P1) Chapter edits ignore a read error in the current marker

- Kind: forced failure
- Where: `src/loop/navigate/edits.rs:430-436,771-777,971-976`;
  `src/loop/navigate.rs:1164-1182`.
- Problem: These edits treat a failed read of `current.md` as if the
  target were not current. The edit can succeed without the required
  change to the current chapter.
- Reproduce: As a user other than root, make chapter `zed` and run
  `use zed`. Make `.navigator/current.md` unreadable with `chmod 000`,
  keeping its parent writable. In three copies, run `close chapter zed
  Done`, `remove chapter zed`, or `rename chapter zed renamed`. Each
  exits 0 and leaves the marker unchanged. Restore read access and run
  start: after close it lists `zed (current): closed`; after remove or
  rename it exits 2 because the current chapter `zed` does not exist.
- Expected: If the marker is missing, the current chapter is `general`.
  If it exists but cannot be read, refuse before changing any file. With
  a readable marker for `zed`, close and remove select `general`; rename
  selects `renamed`. Each marker change is part of the same batch.

### lead-2 (P1) Remove refuses a valid linked worktree's own path

- Kind: normal use
- Where: `src/loop/issue.rs:320-370`, in particular `:356-365`.
- Problem: Any `core.worktree` value in the linked worktree's own config
  causes a refusal, even when it names that worktree and the main path
  is clear.
- Reproduce: Make a normal main checkout and a linked worktree. Put
  decision 1 in the main `api` topic. In main, run
  `git config extensions.worktreeConfig true`. In the linked worktree,
  run `git config --worktree core.worktree LINKED` with its absolute
  path. `git rev-parse --show-toplevel` there names `LINKED`,
  `git worktree list --porcelain` lists the non-bare main checkout first,
  and `show api` reads the main note. With a failing Git shim on `PATH`,
  `remove decision api 1` exits 2: `the common .git config does not show
  a main checkout`. The shim records no call. The notes, both registries
  and both Git indexes stay unchanged.
- Expected: Use the same main notes as `show`. Remove only decision 1
  from main, with the fixed last line and no Git call. Keep the refusal
  when there is no main checkout or the path cannot be found.

### lead-3 (P1) Remove refuses an unused include with a Git character class

- Kind: normal use
- Where: `src/loop/issue.rs:667-685,748-760,1004-1021`.
- Problem: A Git character class such as `[[:digit:]]` makes the match
  unknown. An include that does not match can then block `remove`.
- Reproduce: Make a normal main checkout named `Main` followed by any
  letters, with decision 1 in `api`, and add a linked worktree. Add
  `[includeIf "gitdir/i:ROOT/[[:digit:]]*/.git/"]` to the shared
  `.git/config`, with the absolute parent path in place of `ROOT` and
  `path = bare`. Put `[core]` and `bare = true` in `.git/bare`.
  `git config --bool core.bare` from the linked worktree says `false`,
  and `show api` reads the note from main. With a failing Git shim on
  `PATH`, `remove decision api 1` exits 2 with the same refusal as
  `lead-2`. The shim records no call and no notes, registry files or
  indexes change.
- Expected: Skip the include that does not match. Remove only the main
  decision, without calling Git. Keep the bare refusal if a class does
  match and the include sets `core.bare=true`.

## Verified claims

- Done when 1-2: checked the state, view, summary, number, chain and
  no-write checks in `tests/cli.rs:40915,41215,41376,42558,43173`.
  They cover each kind, hidden notes, literal `--replaces`, and the
  chain rule after a middle member is removed. See `lead-1` for an
  error reading the current chapter.
- Done when 3: checked `tests/cli.rs:41419,41509,41542,41764,41861,42875,
  42967,43475,43727`. The tests check committed and uncommitted notes,
  empty `PATH`, a failing Git shim, `BLT_DIR`, main and linked notes
  and indexes, and foreign files. A probe also removed a chapter after
  a whole-topic move: it listed both old history rows and left the
  moved thread in the new chapter. See `lead-1` through `lead-3`.
- Done when 4-6: checked move, rename, pause and number checks in
  `tests/cli.rs:38791,41938,42088,42468,42508,42599,42638,43064,43134,
  43203,43354`. These include move links, pause across calls, refusals
  without writes and number limits after removal and rename.
- Done when 7-9: checked the rollback and recovery checks in
  `tests/cli.rs:42638,42812` and the 1.5.x checks in
  `tests/cli.rs:42212,42378,43173,43203,43261`. Checked usage and role
  checks in `tests/cli.rs:19739,39489`, the navigator snapshots, help,
  role text and `loop/README.md`.
- Done when 10: `cargo fmt --all -- --check`, `git diff --check`, and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  passed. The format check did not write. `cargo test --offline --locked
  --quiet` and `cargo +1.89 test --offline --locked --quiet` each passed
  596 tests with 1 ignored, including 517 passing CLI tests.
- Round 05 D1: checked by a probe. With `Main-` followed by U+00E9,
  a non-matching include did not block removal. A pattern with the
  same non-ASCII bytes and a different ASCII case read the include
  and refused as bare. No Git call or change to branch notes,
  registries or indexes. See `tests/cli.rs:43812-43840` and `lead-3`
  for a separate pattern form.
- Round 05 D2: checked by a probe. With no `core.bare`, an absolute
  `core.worktree` naming main, or `core.worktree=..`, `show` and
  `remove` used the same main notes. A shared path naming the linked
  worktree refused without writes. No Git call or changes to branch
  notes, registries or indexes. See `tests/cli.rs:43842-43864` and
  `lead-2` for the linked worktree's own config.
- Round 05 D3: checked by a probe. After replacing decision 1, closing
  decision 2 and reopening 1, plain `show` printed the original row
  with no close label. After closing 1 again, history still named
  decision 2. The test also checks that the read does not write
  (`tests/cli.rs:41376-41414`).
- No mutants: probes checked D1-D3. Text and snapshots need none.
  No `Contract notes:` IDs were listed.

## Not verified

- Windows, file systems that ignore case, and Git versions other than
  2.43.0. Run the linked checkout, rename and recovery tests there.
- Other Git config forms were not checked in full. Keep safe refusal
  when a setting could change the main checkout and cannot be read.
