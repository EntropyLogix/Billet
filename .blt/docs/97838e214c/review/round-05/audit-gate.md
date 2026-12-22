# Audit: B247, round 05 (gate)

## Verdict

no findings

## Code state

The header `Code:` line matches the handoff (`HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 19c2deafae1d untracked 1b35184ed01e`). `blt-loop fingerprint` and `git status --short` in `/config/workspace/Billet-b247` show the same 19 modified files and the untracked `src/loop/navigate/channel.rs` that the handoff names. Probes and mutant copies ran in `/tmp/gate-b247-r05` and were removed after.

## Findings

None.

## Verified claims

### Gates and handoff checks

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed (exit 0).
- `cargo test --locked -- --quiet`: passed (exit 0; 14 lib, 0 `blt` bin, 80 `blt-loop`, 896 passed / 1 ignored CLI, 23 `tests/loop_prompts.rs`, 0 `tests/test_paths.rs`, 0 doc-tests).
- `cargo +1.89 test --locked -- --quiet`: passed (exit 0; same counts).
- No comments in added or edited Rust code: `git diff HEAD -- src/ tests/ 'loop/*.md' | rg '^\+.*(//|/\*)'` and `rg -n '//|/\*' src/loop/navigate/channel.rs` found none.
- Read the diffs of `loop/roles/navigator.md`, `loop/README.md`, `src/loop/help.rs` and `src/loop/text.rs`: Basic English; the navigator role text and cruise question 10 match the contract; help, usage and snapshots cover the new commands and settings.
- All eight B247 CLI tests pass in both full suites: setup at `tests/cli.rs:75190`, git failure at `75540`, first setup at `75602`, routing at `75714`, cross moves at `76020`, channel at `76437`, cruise at `76855`, pair recovery at `77103`.

### Round-04 decision item D1

- Read `src/loop/navigate.rs:1680-1712` and `src/loop/navigate/batch.rs:375-381,437-466,578-599,1149-1170`: `Nav::shared` calls `Scope::notes_blocking(&self.dir, self.settings.as_ref())`; `Scope::open` returns a `Scope` with a clone of the held lock when `same_dir(&held.dir, &dir)` and still blocks when the directories differ; `recover_notes(self.settings.as_ref())` passes the held loop-file scope into `replay`, which uses it when the journal's loop-file resource matches; `self.settings` stays held through `setup`, `commit`, `self.scope.take()` and `write_loop_setting`.
- Probes: fresh `HOME` with no `.config` created `~/shared` with managed files; two projects with different fresh `XDG_CONFIG_HOME` values and one missing shared path ran `navigate shared` at the same time, both exited 0, managed files existed and both loop files recorded the canonical path; re-running `navigate shared` on an existing notebook kept its topic.
- Mutant `D1_notes_blocking_reverted` (`Scope::notes(&self.dir, None)`) failed the new test at `tests/cli.rs:75617` (`timed out after 10s`, exit 101). Mutant `D1_open_held_reuse_dropped` (`&& false` on the `held` match in `Scope::open`) also failed the new test with the same timeout. Both were caught by `loop_navigator_shared_first_setup_and_concurrent_fresh_config`.

### Contract-audit notes CA1 and CA2

- CA1: unchanged from round 04; `loop_navigator_shared_setup_refusal_config_and_compatibility` passes. Mutants `S14` (extra shared section for missing/refused), `S15` (drop shared start/load message text), `S16` (drop `print_shared_start` call) failed the setup test. Missing and unreadable shared directories produce the project section plus the named shared refusal and `Next: blt-loop navigate shared DIR` with empty stderr (`probe`: `chmod 000` on the shared directory; suite checks missing, empty and corrupt directories).
- CA2: unchanged from round 04; `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes` passes. Mutants `R6` (project pause blocks shared edits), `R7` (cross-topic pause check dropped) and `R8` (cross-chapter pause check dropped) failed the routing test.

### Full-round probe categories

- files: missing, unreadable, not made by the tool, empty: `checked by a probe` — `chmod 000` on the shared directory gave `shared notes are not readable.` with `Next: blt-loop navigate shared DIR` and exit 2; start printed the project section plus the named shared refusal on stdout with stderr empty; `chmod 000` on `channel.jsonl` refused `inbox` with exit 2 and `cannot read ...: Permission denied`; an empty channel file gave empty `inbox`; a corrupt cursor file fell back to 0, printed the new foreign record and advanced to its sequence; re-running `navigate shared DIR` on an existing notebook kept its topic. Missing/empty/corrupt shared directories, a plain file at the shared path, a foreign file in a setup target, and malformed channel records are also asserted by the setup and channel tests.
- a tool or command failing in the middle of a change: all or nothing: `checked by a probe` — `chmod 555` on the project `topics` directory made a cross-notebook topic move exit 2 with `cannot write .../topics/foo.md`; SHA-256 of every file in both notebooks was equal before and after and no `.blt-nav-*` journal remained. The broken-pipe channel test leaves the cursor unchanged (mutant `Ch11` caught). Pair journal rollback/forward after a stopped writer is covered by the pair recovery test (mutant `P1` caught).
- parallel work: other loops, other issues changing main: `checked by a probe` — two concurrent first-time `navigate shared` runs with different fresh config directories and one missing shared path both exited 0 and wrote both entries with the canonical path; a linked Git worktree used the main checkout's shared setting and wrote a shared topic (`shared:wtopic` created in the shared notebook). The suite's eight parallel `say` and eight parallel `topic` commands pass. Shared paths are refused inside every Git work tree (Git failure test and mutants `S6`/`S7b`).
- the repository: submodules, nested checkouts, renames, long histories: `checked by a probe` — `navigate shared DIR` refused paths inside a nested Git checkout and inside a submodule checkout with `shared notes cannot be inside a Git worktree.` and the shared `Next:`. A 220-byte nested shared path attached, created notes and took a topic. A symlink to the shared directory stored the canonical path, and two projects saw one notebook. Same-notebook chapter moves and brainstorm renames are covered by the cross-move test (mutant `C15` caught). Long histories: not used here, because the work-tree check reads no history.
- the system: another OS, another git version, long paths, a file system that ignores letter case: long paths `checked by a probe` (220 bytes) and failing Git `checked by a probe`/test (fake Git exit 128, exit 1, second probe exit 1 and broken shebang; mutant `S7b` caught); another OS, another Git version and a case-insensitive file system are in "Not verified".
- a run started again or stopped in the middle: `checked by a probe` — `SIGKILL` of a polling `inbox --wait` left the notes directory lock free immediately (non-blocking `flock` succeeded); a restarted `inbox --wait` after a foreign `say` printed the message and exited 0. Re-running `navigate shared DIR` kept existing data. Pair recovery is covered by the pair test and mutant `P1`.

### Mutants

Mutants ran only in the isolated copy `/tmp/gate-b247-r05/mutant` (removed after), one product change at a time, each with only the test for that point. Results:

- Setup, paths, settings and config (setup test): caught `S1` refused display swapped, `S2` talk `ask` ignored by `say`, `S3` `talk free` stored as `ask`, `S4` `shared --no` stored as empty, `S5` shared overlap check dropped, `S6` Git-worktree refusal dropped, `S8` `place` overlap dropped, `S9` missing/unreadable shared refusal dropped, `S10` shared path recorded as `false`, `S11` shared repair `Next:` made project-only, `S12` missing-shared message changed, `S13` shared setup commit dropped, `S14` no-shared/refused start/load extra section added, `S15` start/load shared message text dropped, `S16` `print_shared_start` call dropped. Git failure test: caught `S7b` old fail-open `git_worktree`. First setup test: caught `D1_notes_blocking_reverted` and `D1_open_held_reuse_dropped`.
- Routing, labels, `find`, pause and shared current chapter (routing test): caught `R1` open brainstorm row label without prefix, `R1b` closed brainstorm row label without prefix, `R2` shared `close thread` `Next:` prefix dropped, `R3` `find --` project escape off, `R4` later `shared:` word routed shared, `R5` shared current forced to `general`, `R6` project pause blocks shared edits, `R7` cross-topic pause check dropped, `R8` cross-chapter pause check dropped, `R9` project `find` `Next:` `--` dropped, `R10` shared `find` `Next:` prefix dropped, `R11` `use shared:` writes `current.md` in shared notes, `R12` `chapter_label` no prefix, `R13` cross-decision message changed, `R14` cross-thread message changed, `R15` cross-rename message changed.
- Cross-notebook moves (cross-move test): caught `C1` decision-chain refusal bypassed, `C2` open-thread refusal dropped, `C3` outbound chapter redirect refusal dropped, `C4` outside inbound redirect refusal dropped, `C5` topic decision renumber dropped, `C6` chapter thread renumber dropped, `C7` chapter decision renumber dropped, `C8` topic source `thread_ids` removal dropped, `C9` chapter source `thread_ids` removal dropped, `C10` topic destination `thread_ids` insertion dropped, `C10b` chapter destination `thread_ids` insertion dropped, `C11` topic conflict refusal dropped, `C12` chapter conflict refusal dropped, `C13` general refusal dropped, `C14` brainstorm conflict refusal dropped, `C15` same-notebook chapter brainstorm move dropped, `C18a` topic `replaced_by` rewrite dropped, `C18b` chapter `replaced_by` rewrite dropped, `C19` chain rewrite dropped. Survived: `C21` (see "Not verified").
- Channel (channel test): caught `Ch1` own-sender filter dropped, `Ch2` `say` cursor write dropped, `Ch3` single-line validation off, `Ch4` no-final-newline refusal dropped, `Ch5` wait retry on cursor race dropped, `Ch6` wait holds notes lock while polling, `Ch6b` wait holds cursor lock while polling, `Ch7` cursor key root part removed, `Ch8` cursor stored inside notes, `Ch8b` cursor key shared path removed, `Ch10` `--allow` changes talk setting, `Ch11` cursor written before output, `Ch14` sender ID made basename, `Ch15` append overwritten, `Ch16` strictly-increasing check dropped, `Ch17` malformed `Next:` repair dropped. Survived: `Ch9` (`<=` changed to `<`) and `Ch13` (skip initial `with_unread`), see "Not verified".
- Cruise (cruise test): caught `Cr1` extra shared header in `Unset`, `Cr2` active wake `has_msg = false`, `Cr3` ended-run shared read off, `Cr4` live shared message text dropped.
- Pair recovery (pair test): caught `P1` secondary-first forward/rollback decision swapped.
- Points without mutants: shared edits never use the Git commit path and repositories stay clean (asserted by the channel test with `navigator_commit: on`: no `.git` in the shared dir and empty `git status --short` in both projects; read `Nav::git` early return; shared paths outside every Git work tree are covered by `S6`/`S7b` and `Ch8`); `say` UTC time uses existing `billet::clock::now_iso` (read only); same-notebook chapter move keeps decision numbers and chain (asserted by the cross-move test numbers 7/8 and chain 8->7; `relocate_chapter` does not rewrite numbers); internal `moved_to` link rewrite in a cross-chapter move whose two ends move (no CLI path without handcrafted notes; read `src/loop/navigate/edits.rs:2208-2211`); help, usage, README, navigator role text and cruise interview text (text and documents need no mutants).

## Not verified

- Mutant `R16` survived: removing `!nav.shared` from the `find` `--` escape condition at `src/loop/navigate.rs:2789` passes the routing test. It differs only for `find shared:-- shared:...` (after stripping the first prefix, the text starts with `-- shared:`); current code searches the literal `-- shared:...`, while the mutant treats `--` as an escape. This rare combination beyond the listed `find --` cases is an optional extra test; the current code matches the first-word rule by reading.
- Mutant `Ch9` survived: changing `seq <= last_seq` to `seq < last_seq` at `src/loop/navigate/channel.rs:172` passes because the test's duplicate record uses sequence 1 after sequence 9. Equal-to-last sequence is rejected by the current code; an extra boundary test is optional.
- Mutant `Ch13` survived: skipping the initial `with_unread` call in `wait_unread` still passes the channel test; as in round 04, it only adds the 50 ms poll delay and prints/advances the same in single-writer use.
- Mutant `C21` survived: removing `source_meta.keep_thread_high(&source_chaps[src_idx])` from `move_cross_topic` passes the cross-move test. Its effect is visible only with source meta missing `thread_ids`/`thread_high` entries or with redirect targets needing reservation; no normal CLI path to that state was found.
- A cross-notebook chapter move with an internal `moved_to` link whose two ends move has no CLI path without handcrafted notes; the rewrite at `src/loop/navigate/edits.rs:2208-2211` was checked by reading only.
- Leftover notes journal referencing the loop file while `Nav::shared` holds the loop-file lock: `replay`'s held-scope match at `src/loop/navigate/batch.rs:1154-1170` was checked by reading; only the fresh-setup and concurrent-setup cases were probed.
- Native Windows and macOS runs; another Git version; a file system that ignores letter case were not tested.
- Two projects using different loop-file directories whose shared paths point near the other project's loop-file directory (possible lock-order swap during first setup) were not probed; it needs a deliberate cross-project config setup.
