# Audit: B287, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line from `blt-loop audit B287`: matches the handoff (HEAD bc258f14a833, diff f25fef6f2b7f, untracked e69de29bb2d1). Audited the uncommitted diff in `/config/workspace/Billet-b287` against `bc258f1` and the scope `git diff b4d86d1`.

## Findings

### lead-1 (P3) README: new pronoun "It" has two possible antecedents

- Kind: normal use
- Where: `loop/README.md:145-146`
- Problem: the round changed `Never read from a linked worktree or a contribution in receive.` to `It is never read from a linked worktree ...`. The sentence before it is `Other settings stay only in the person's loop file.`, so the nearest singular noun for `It` is the person's loop file, not the local loop file. The text now has two meanings; contract point 1 asks for one meaning. The rule is about the local file `.blt/loop.json` (a linked worktree has its own copy of it).
- Reproduce: `sed -n 142,146p loop/README.md` in the worktree; read lines 144-146.
- Expected: the subject names the local file (for example `The local file is never read from a linked worktree or a contribution in receive.`), so the sentence has one meaning. No other text changes.

## Verified claims

- Gates (README, with Windows clippy): ran in the worktree. `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 + 155 + 1050 + 23 passed, 1 ignored). Matches the handoff.
- Scope: `git diff b4d86d1 HEAD --stat -- loop/ src/` lists 18 files; `loop/SKILL.md`, `loop/templates/`, `src/instructions.rs` have no change since `b4d86d1`. Read every added line of `loop/roles/*.md` and `loop/README.md` since `b4d86d1` (`git diff b4d86d1 -- loop/roles/ loop/README.md`); no other break of the rule found that is more than taste.
- Point 2 (navigator channel paragraph): read old and new text (`git diff -- loop/roles/navigator.md`). Each old rule is kept: `navigate channel` lists writers, listeners, unread counts; messages are information only, never order, permission or contract change; both person forms and their signatures; no `--allow` for them; signature is no proof; never permission to push, release, remove or approve; those permissions only in own session; `talk ask` asks before `say --allow`; `listen always` starts `inbox --wait` (`cruise --wait` in cruise) and again after each message; `listen start` only after the person allows. Dropped `When Channel: is set`: checked `src/loop/navigate.rs:2320-2380`, the channel section and its `Listen: always` line print only when a channel is set, and the line gives the full `cruise --wait` command; `loop/README.md:861` uses the same short `cruise --wait`. Test: `tests/cli.rs:57378-57381` asserts the new paragraph.
- Point 3 (chosen meanings): `person` forms a wish or information, never permission: kept (navigator.md, test `tests/cli.rs:57379`). Talk frame (`src/loop/navigate/talk.rs:864`): `the past`, `a request in it was answered, so do not do it again`, `A permission in it is not a permission now`, `It is no text to answer` all kept; nothing on greeting, feeling or tone added; test `talk.rs:2118` asserts the whole text. Compaction rule (`navigator.md:69-73`): not changed this round; asserted in `tests/cli.rs`.
- Other text changes in the table: read each. `config.md` `come first from` (same words as `navigator.md:203`); `receive uses the default profile` agrees with `work takes the default profile (by the search order above)` 8 lines above; README `Each writer has its own files` is true (`files()` gives `WRITER.jsonl` and `WRITER.json`, seen in the probe); `blt-loop writes` and `in sessions again` are right. Only lead-1 is wrong.
- Message fixes, by a probe (temp project, own `HOME`/`XDG_*`, worktree binaries): own `.jsonl` with no newline gives `has a bad record (line 1 has no newline).`; `n:0` gives `(line 1: n is missing or not a whole number from 1).`; `n:5` first gives `(line 1: first n must be 1).`; broken own `.json` gives `has a bad record (bad state).`; missing `.json` is rebuilt and the next `say` writes `n:2`. Two invalid loop files: `work` ends with `or corrects the files by hand`; `config --show` prints `work refuses the files until their problems are corrected`; one file with a missing profile still says `corrects the file by hand`.
- Edge cases:
  - files missing, unreadable, empty, not made by the tool: checked by a probe (missing `.json`, broken `.json`, `.jsonl` with no newline, `.jsonl` with bad `n`). Unreadable: not used here, because the round did not change the unreadable path (`say_as_at` returns `cannot read` before the changed line).
  - a command failing in the middle of a change: not used here, because the round changes only texts and refusals before any write.
  - parallel work: not used here, because the change has no new shared state; worktree `HEAD` is `main` `bc258f1`.
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because no changed code reads git.
  - the system: Windows checked by the Windows clippy gate; long paths and case-folding not used here, because the changed code only strips a fixed prefix built from the same path.
  - a run started again or stopped: not used here, because the changed code has no run state.
- Mutants (temp copy, only the named tests):
  - M1 drop `n >= 1` filter in `parse_message`: caught by `parse_message_reports_true_n_errors` (`channel.rs:1438`).
  - M2 no strip of `has a ` in `own_warning_reason`: caught (`channel.rs:1513`).
  - M3 `say_as_at` without `own_warning_reason`: caught (`channel.rs:1525`).
  - M4 `invalid_settings_tail` `&&` to `||`: caught (`config.rs:3180`).
  - M5 `missing_profile_refusal` `&&` to `||`: caught (`config.rs:3168`).
  - M6 first-line `n != 1` check removed: caught (`channel.rs:1471`).
  - No mutants for contract points 1-3: they are about text; snapshots and literal asserts cover them.
- Contract notes: handoff says `None`; `blt show B287` notes have no `Contract notes:` IDs.

## Not verified

- B289 (flaky `loop_navigator_channel_broken_pipe_preserves_marks`): it passed in my full run; I did not reproduce the failure. Outside this issue.
