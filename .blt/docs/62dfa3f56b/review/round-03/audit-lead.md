# Audit: B159, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `d6ec047e6d2f`, untracked `76b90a93bc44`. Read the worktree against
its base, with the new files. Probes used new temp dirs. Git status did
not change.

## Findings

### lead-1 (P1) Remove can delete notes beside a bare repository

- Kind: rare system
- Where: `src/loop/issue.rs:168-185,245-258`.
- Problem: A setting for the linked checkout can make a bare common
  `.git` look like a main checkout. `remove` then edits notes in its
  parent, which has no main checkout.
- Reproduce: Clone a test repo with `git clone --bare SOURCE PARENT/.git`.
  Put a separate `.blt` and valid notes with decision `api 1` in `PARENT`.
  Add a linked worktree. Keep common `core.bare=true`, enable
  `extensions.worktreeConfig`, and set `core.bare=false` with
  `git config --worktree` in the linked checkout. Run `navigate remove
  decision api 1` there with a Git shim that records calls. It exits 0,
  deletes the parent decision and leaves the linked copy alone. The shim
  records no calls.
- Expected: Refuse with no success text, no Git calls and no change to
  either set of notes, the registries or the Git indexes. Keep the
  explicit `BLT_DIR` override.

### lead-2 (P1) Chapter rename can give an old thread ID to a different note

- Kind: normal use
- Where: `src/loop/navigate/edits.rs:861-912,106-138`.
- Problem: The rename keeps the high number for future threads but can
  give an existing thread a name and number used by a removed thread.
  A moved row can then point to a different note.
- Reproduce: Open `general.T1` in `general.api`, move that topic to
  `alpha` and remove chapter `alpha`. Make `beta.db` and open an
  unrelated `beta.T1` there. Rename `beta` to `alpha`. The rename
  succeeds. `done general.T1` gives `Next: blt-loop navigate done
  alpha.T1`; `find` shows that ID now names the unrelated thread.
- Expected: Keep both the ban on ID reuse and the numbers of live
  threads. Do not give a moved row a link to unrelated work.

### lead-3 (P1) Place can leave paused notes when state is unreadable

- Kind: forced failure
- Where: `src/loop/navigate.rs:812-820,985-992`.
- Problem: The pause check treats a read error like no pause. `place`
  then uses only the new directory and changes the active path.
- Reproduce: Run `pause`, make the active `.state.json` unreadable
  (`chmod 000` as a non-root user), then run `place` with a new path.
  It exits 0, makes the new directory and writes the loop file. Restore
  file access: the next start uses the new path and shows no pause.
- Expected: If the active state cannot be read, refuse before checking
  or making the new path. Leave the notes and loop file unchanged.

### lead-4 (P1) Remove refuses a linked checkout with an included Git setting

- Kind: normal use
- Where: `src/loop/issue.rs:174-181,245-284`.
- Problem: A normal main checkout with `core.bare=false` in a local
  include works for `show` but is not found by `remove`.
- Reproduce: In a normal main checkout with a linked worktree, move
  `core.bare=false` from `.git/config` to a local file and set
  `include.path` to that file. From the linked root, `show api` reads
  the main notes; `remove decision api 1` exits 2 and says the common
  config does not show a main checkout. A Git shim records no calls.
- Expected: Use the same main notes for `show` and `remove` with this
  local include. Keep the no-Git rule and refuse if there is no main
  checkout.

### lead-5 (P1) Start counts a closed thread from a stale 1.5.x index

- Kind: forced failure
- Where: `src/loop/navigate.rs:1287-1298,1377-1382`.
- Problem: Start uses the old index total for a chapter not in use.
  That count can disagree with the chapter view and search.
- Reproduce: Keep `general` current and put a valid 1.5.x checked
  `done` row in `alpha/open.md`, with its old count of 1 in
  `alpha/index.md`. The `v1.5.0` `nav_done` writes the thread file
  before the index. Start shows `alpha` with 1 open thread;
  `show chapter alpha` shows 0 and `find Finished` shows the thread as
  closed. The reads leave all file bytes unchanged.
- Expected: The start row counts only threads in force. Keep the read
  free of writes and keep normal start local for current-format notes.

## Verified claims

- Both full suites ran the tests named in the handoff. `cargo fmt --all
  -- --check`, `git diff --check` and `cargo clippy --offline --locked
  --quiet --all-targets -- -D warnings` passed. `cargo test --offline
  --locked --quiet` and `cargo +1.89 test --offline --locked --quiet`
  each passed 585 tests with 1 ignored. Used the read-only format gate.
- Done when 1-3: `tests/cli.rs:40915,41215,41376,41466,41499,41721,
  41818,42515` check the state views, stable IDs, summary edits,
  replacement chains, exact remove text, Git shim, linked paths and
  foreign files. See `lead-1`, `lead-4` and `lead-5` for gaps in
  lookup and the start view.
- Done when 4-6: `tests/cli.rs:38791,41895,42045,42425,42465,42556`
  check move links, current chapter, pause and resume, refusal with no
  write, and the next number after remove and rename. See `lead-2`
  and `lead-3` for cases beyond those checks.
- Done when 7-9: `tests/cli.rs:42169,42335,42595,42769` compare
  file bytes, old rows, dates and links after edits, failed writes and
  interrupted writes. Read the usage assertions at `tests/cli.rs:19739`
  and the guide and role assertions at `tests/cli.rs:39489`. Checked new
  forms in `src/loop/text.rs`, `loop/README.md` and
  `loop/roles/navigator.md` and the navigator snapshots.
- Round 02 D1: `tests/cli.rs:41818` covers common bare and linked
  `core.bare=true` with the Git shim and byte checks. Checked by probes:
  a bare common dir with linked `core.bare=false` fails the contract
  (`lead-1`); an included non-bare setting fails parity (`lead-4`).
- Round 02 D2-D3: Checked by probes. The last suffix gives the right
  close date and move link in both tag orders, before and after a write.
  Reads do not write. An old done thread stays out of a new topic until
  an explicit move; a refused reopen keeps the files. See also
  `tests/cli.rs:42169,42335`.
- Round 02 D4-D5: Checked by probes. Nine refusal hints preserve the
  action, kind, number, text or flag and the moved thread's new chapter.
  Create and update refuse U+2028, U+0085 and U+2029 without writes.
  A valid summary update still shows in the index. See also
  `tests/cli.rs:38608,41215,41895`.
- No mutants: the changed behavior from round 02 was checked by the
  probes above. Help, role text and the guide need none. There were no
  contract note IDs in the handoff.

## Not verified

- Windows and file systems that ignore case were not checked. Run the
  linked checkout, rename and recovery tests on those systems.
- Linked worktrees with a separate Git directory are not covered by the
  ordinary linked probe. In a local `--separate-git-dir` probe, Git
  itself listed the admin path as the main path; neither `show` nor
  `remove` found that main checkout without `BLT_DIR`. A case where
  `show` finds the correct notes would confirm a parity break there.
