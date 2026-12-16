# Audit: B159, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `7e82be674d29`, untracked `b7a5a7c8c8a7`. Checked against the base
with uncommitted changes and new files. Probes used new dirs in `tmp/`.
The dirs were removed and Git status did not change.

## Findings

### lead-1 (P1) Remove a new topic and lose old move history

- Kind: normal use
- Where: `src/loop/navigate/model.rs:403-418,1124-1127`,
  `src/loop/navigate/edits.rs:783-790`.
- Problem: A 1.5.0 move row with a recorded destination is treated as
  part of a new topic with the same name. Removing that topic deletes
  the old row and its link.
- Reproduce: With the `v1.5.0` navigator, make notes, add topic `api`,
  open `T1` in it, add chapter `alpha`, run `move general.api alpha`,
  and add `general.api` again. With the new navigator,
  `show general.api --history` lists the old `general.T1` row.
  `remove topic general.api` prints `Removed thread general.T1.` and
  `show chapter general --history` loses the link to `alpha.T1`. The
  destination thread is still open.
- Expected: Keep the old moved row in chapter history, not in the new
  topic's history. Removing the new topic must not delete that row.

### lead-2 (P1) Open can reuse a thread ID recorded in old move history

- Kind: normal use
- Where: `src/loop/navigate/edits.rs:337-353,879-895`.
- Problem: Rename reserves IDs named by old move rows, but `open` can
  give one of those IDs to unrelated work.
- Reproduce: Use this 1.5.x row in the root `open.md` for `general`:
  `- [x] T9 2026-01-01 api: Old work (moved to gamma.T1 2026-01-02)`.
  Leave chapter `gamma` absent, as in the dangling link case in
  `tests/cli.rs:43160`. Run `chapter gamma New`, `topic gamma.db` and
  `open gamma.db "Unrelated new work"`. It opens `gamma.T1`. Run
  `done general.T9`: its `Next:` tells you to close `gamma.T1`.
  `find gamma.T1` shows that it now names the unrelated work.
- Expected: The old move row reserves `gamma.T1`. Open new work at
  `gamma.T2` or higher. An old link must not name different work.

### lead-3 (P1) Remove refuses valid linked checkout configs that show accepts

- Kind: normal use
- Where: `src/loop/issue.rs:279-310,339-369,426-428`.
- Problem: The Git-free lookup rejects valid local config syntax, so
  `show` and `remove` do not agree on a normal main checkout.
- Reproduce: In a normal repo with a linked checkout, put `core.bare`
  only in an `include.path` file. In that file split `bare = false` over
  two physical lines: `bare = fal\` and then `se`. Git reads `false`
  and `show api` from the linked checkout reads the main note.
  `remove decision api 1` refuses with `the common .git config does not
  show a main checkout`. The same refusal occurs with a plain
  `bare = false` and an added `[includeIf "onbranch:never-this-branch"]`
  for an unused file. In both cases a Git shim records no calls and the
  main notes do not change.
- Expected: Use the same main notes as `show` in both cases, with no
  Git calls. Still refuse when there is no main checkout.

## Verified claims

- `cargo fmt --all -- --check`, `git diff --check` and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  passed. `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet` each passed 591 tests
  with 1 ignored. Used the read-only format gate.
- Done when 1-3: checked assertions in
  `tests/cli.rs:40915,41215,41376,41466,41499,41721,41818,42515,43130`
  for note states and views, summaries and replacement chains, no writes
  on reads or refusals, exact remove output, foreign files, Git shims,
  registries and indexes. See `lead-1` and `lead-3` for other cases.
- Done when 4-6: checked assertions in
  `tests/cli.rs:38791,41895,42045,42425,42465,42556,42595,43021,43091,43160`
  for moves, renames, pause and resume, numbers and unchanged files.
  See `lead-2` for an old link that `open` does not reserve.
- Done when 7-9: checked assertions in
  `tests/cli.rs:42169,42335,42595,42769,43130,43160` for old notes,
  dates, IDs and text, recovery after a stop, and all old file bytes
  after a late failure. Checked usage and role assertions in
  `tests/cli.rs:19739,39489` and the navigator snapshots, help and guide.
- Round 03 D1: checked by a probe. A bare clone in `PARENT/.git` with
  linked `core.bare=false` refused, with empty stdout, no Git call and
  unchanged parent files. `tests/cli.rs:41818,42832` also compare both
  sets of notes and registries and both indexes.
- Round 03 D2: checked by a probe. A rename to an ID used by a removed
  current-format thread refused and left all note bytes unchanged.
  `tests/cli.rs:43021,43160` also check allowed renames, live links and
  a reserve made during rename for a dangling legacy link. The allocation
  gap in `lead-2` remains.
- Round 03 D3: checked by a probe. A mode `000` active state refused
  `place` before a bad target name. No loop file was made. Start still
  showed the pause after access was restored. See `tests/cli.rs:43091`.
- Round 03 D4: checked by a probe. A quoted local include with a space
  and `#` worked with no Git call. `tests/cli.rs:42924` also checks a
  later bare setting and unchanged branch notes, registries and indexes.
  Other valid local config forms fail as in `lead-3`.
- Round 03 D5: checked by a probe. `start` and `show chapter alpha`
  count zero open threads with a stale 1.5.x count of one. `find` shows
  the closed row, and reads keep every note byte. `tests/cli.rs:38533,
  39292,43130` check these views and local reads.
- No mutants: the behavior with new tests was checked by the probes
  above. Help, role text and the guide need none. No `Contract notes:`
  IDs were listed.

## Not verified

- Windows and file systems that ignore case were not checked. Run the
  linked checkout, rename and recovery tests on those systems.
- Some old done rows have no move link. Their fields may not show which
  topic instance owned them. `lead-1` relies on the explicit move link
  and does not require guessing from old text or dates.
