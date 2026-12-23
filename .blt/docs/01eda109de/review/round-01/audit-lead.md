# Audit: B282, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 61b2c6975f80, diff 75097ef12782, untracked e69de29bb2d1). Audited the diff in `/config/workspace/Billet-b282` against `main` (merge base 61b2c69), and `git diff v1.5.5 61b2c69` for the scope.

## Findings

### lead-1 (P2) Point 4 is not done

- Kind: normal use
- Where: `loop/roles/navigator.md:185-199` (the point on `cruise`)
- Problem: the point still says `` `--role` keeps the other roles`` and has no sentence `` `--profile` gives the agents of all roles; `--role` changes only the roles it names.`` before `` `--role` takes those names for a role``. Point 4 was added to the contract after the handoff (navigator note 06:01:08), so this is expected, but the round is not done without it.
- Reproduce: `grep -n "keeps the other roles\|gives the agents of all roles" loop/roles/navigator.md` in the worktree: only line 197 `--role keeps the other` matches.
- Expected: point 4 done as written; the rest of that point keeps its meaning; tests that read this text (`tests/cli.rs` `loop_navigator_role_text_and_docs`, navigator snapshots) updated.

### lead-2 (P2) The word `notebook` is used for notes in seven refusals

- Kind: normal use
- Where: `src/loop/navigate.rs:306`, `:351`, `:365` (`cannot rename chapter across notebooks`, `cannot move decision across notebooks`, `cannot move thread across notebooks`); `src/loop/navigate/edits.rs:147`, `:154`, `:172` (`cannot move with cross-notebook decision chain`), `:1852`, `:1861`, `:2104`, `:2116` (`cannot move with cross-notebook thread link`).
- Problem: all these texts are new since v1.5.5 (`git grep -c notebook v1.5.5 -- src loop` finds only `src/loop/navigate/save.rs`, a hook input key). Every other agent text names the two places `project notes` and `shared notes` (`loop/roles/navigator.md:24-31`, `loop/README.md:834-848`, `Shared notes:` header). `notebook` is a second word for the same thing, and `cross-notebook decision chain` / `cross-notebook thread link` are not Basic English. The handoff lists `src/loop/navigate.rs` as changed and `src/loop/navigate/edits.rs` as changed, so these lines were in files that were read, but they are not in the table and not named as kept.
- Reproduce: `grep -rn notebook src/loop/navigate.rs src/loop/navigate/edits.rs | grep '"'` in the worktree.
- Expected: these refusals use the words of the docs (project notes, shared notes) in simple words, with the same meaning (what cannot move, and why: it links to the other notes); the asserts at `tests/cli.rs:82261-82271`, `:82530`, `:82544`, `:82556`, `:82564`, `:82744` updated; the handoff table lists them.

### lead-3 (P3) `seq is not greater than the last` when there is no last record

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:172-174` (`parse_line`)
- Problem: `seq` 0 passes `as_u64`, so the first message (`not a whole number from 1`) is not shown; the `seq == 0` case falls to `seq is not greater than the last`. In a channel file whose first line has `seq` 0 there is no last record, so the new text says a false thing. The old text (`not strictly increasing`) had the same gap, but the new text names a `last` that is not there.
- Reproduce (probe, built from the worktree): temp repo, `blt-loop navigate shared DIR`, `talk free`, write `{"seq":0,"sender":"/x","project":"x","time":"2026-12-21T00:00:00Z","text":"zero"}` as the only line of `DIR/channel.jsonl`, run `blt-loop navigate inbox`. Output: `has a bad record (seq is not greater than the last).`, exit 2. With `seq` -1: `seq is missing or not a whole number from 1`.
- Expected: the text shown for `seq` 0 is true, also on the first line (for example the `from 1` text for 0, and `not greater than the last` only after a record). Which lines get which message stays a choice of the developer; the exit code and the `Next:` line stay as they are.

### lead-4 (P3) `talk is set to ask.` when `talk` is not set

- Kind: normal use
- Where: `src/loop/navigate.rs:1797-1799`
- Problem: the refusal of `navigate say TEXT` uses `navigator_talk(...).unwrap_or("ask")`, so it also shows when `talk` is not in the loop file. The developer changed the role text from `When talk is set to ask` to ``When `talk` is `ask` `` for this reason ("also true for default `ask`"), but kept the same claim in this message, which is in scope (new since v1.5.5).
- Reproduce (probe): temp repo and HOME, `blt-loop navigate make`, `blt-loop navigate shared DIR` (loop file has only `shared`, no `talk`), `blt-loop navigate say hello`. Output: `blt-loop: talk is set to ask.`
- Expected: the message is true when `talk` is not set (for example `talk is ask.`), and the same words as the role text.

## Verified claims

- Point 2: `loop/roles/navigator.md:63-65` reads `The talk goes on: you decide what to tell the person.` in place of the old sentence (diff read). `tests/cli.rs:57347`, `:57473` assert it.
- Point 3: `git diff -- loop/README.md` has two hunks only: the compaction sentence (`The talk goes on: the navigator decides what to tell the person.`, old clause removed) and the `--wake` sentence (`so the cache stays warm and the next call does not pay for the whole context again`). `tests/cli.rs:57604-57605` assert both.
- Point 1, each row of the handoff table, checked for meaning first:
  - `--no` records `false`: same meaning; `--no` is what writes `false` (`navigate.rs` `SharedNotes::Refused`). Kept.
  - ``When `talk` is `ask` ``: true also for the default (`navigate.rs:1797`). Kept.
  - `Agents for ROLE` text in `navigator.md` and `supervisor.md`: `format_agent` (`engine.rs:2003`) prints `setting.agent` with model and effort, so `shows the agent` is the code's word; same in both files. Kept.
  - `--wait waits until there is a reason to return`: `README.md:878` says `--wait` waits with no 9 minute limit and the agent puts it in the background; the old `waits in the background` said the command itself goes to the background. Kept.
  - `already has an answer`: same meaning; `tests/cli.rs:63698` asserts the full line. Kept.
  - `waits for the next step` (`engine.rs:2681`, `:2875`), the navigator's question: I read `wait_work` (`engine.rs:2552-2690`) and `wait_cruise_issue`. The text shows only after a timeout with no stop, no live session and no external wait; a dead driver is started again by `ensure_work_driver` inside the loop, and `wait_cruise_issue` handles `closed|stopped|ended` before. So the engine is between steps (the next role, a free place or the end of peak hours): the text is true there, and `cruise.rs:366` uses it for the same state. Kept.
  - `shared notes are not set.`: same state as the `Shared notes: not set` header (`SharedNotes::Missing`). `tests/cli.rs:80165` asserts it. Kept.
  - channel texts: `bad record`, `check or fix` and `whole number from 1` match other texts in `src/loop/` (grep). `seq is not greater than the last`: see lead-3. `channel message number is at its limit.`: same meaning as the overflow. Kept.
  - `edits.rs` `cannot make <path>.` (the navigator's question): `Batch::mkdir_p` (`batch.rs:1517`) gets the path that is named; it fails at plan time when that path or a parent is a file, a dangling link or unreadable, and at commit for any missing parent, always with this message. So the path named is the one the command needed, not always the parent that failed; that is true and the same form as `edits.rs:402`, `brainstorm.rs:758`, `navigate.rs:2014`. Probes: a file in place of `chapters/beta/topics` with `move alpha.t1 beta`, and a read-only `chapters` with `move chapter alpha gamma`, are refused before this step (`was not made by blt-loop`, `cannot write ...`), so the text is reached only in races. Kept.
  - `does not match the old decision` (`review_write.rs:115`), the navigator's question: `replace_doc` is called only for `decision.md` (`:181`) with the journal field `old_decision`; the arm shows when the file is neither the new text nor `old_decision`. `old decision` is the code's name, and the text is true. No test reads this message (grep for `old decision` and `original decision` in `tests/` finds none, before and after). Kept.
- Files named as checked with no change: I read the new text since v1.5.5 in `loop/SKILL.md`, `loop/roles/closer.md`, `navigator.md`, `supervisor.md` and the new strings in the changed `src/` files (`git diff v1.5.5 -- ... | grep` for string literals). No other finding than lead-2 and lead-4. `git diff v1.5.5 61b2c69 -- loop/templates/ src/instructions.rs` is empty.
- Gates (my run in the worktree, default `TMPDIR`): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 + 117 + 1015 + 23 passed, 0 failed, 1 ignored).
- Mutants: none. All contract points are about text and documents; the one code change (`edits.rs` builds the message from the path) is text too.
- First round cases:
  - files missing, unreadable, not made by the tool, empty: checked by a probe for the channel file (bad `seq` lines) and for `edits.rs` (a file and a read-only dir in place of a dir).
  - a tool failing in the middle of a change: not used here, because the change is text only and adds no write steps.
  - parallel work: checked by reading: no new state or lock. `main` moved past the merge base 61b2c69 (0a558de, 546a519); of the branch files only `tests/cli.rs` is changed there, in other hunks, and its added lines use none of the old texts (`git diff 61b2c69 main -- tests/cli.rs | grep`). The rebase in round 02 must keep both.
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because no text about git changed.
  - the system (another OS, git version, long paths, letter case): not used here, because the texts have no system part; the handoff names Windows clippy, which I did not run.
  - a run started again or stopped in the middle: not used here, because the `wait` texts were read in code for the restart of the driver (above), and no new behavior.

## Not verified

- Windows clippy and `cargo +1.89 test` from the handoff: I did not run them; a run on that target and toolchain would confirm.
- `shared notes are not set.` (`SharedNotes::Missing`) and `shared notes are not set up.` (`navigate.rs:2181`, `State::Empty`) are now close words for two states. `not set up` is used in `navigator.md:20` for notes not made, so I did not make it a finding; a reader test with an agent would show if they are taken for one thing.
