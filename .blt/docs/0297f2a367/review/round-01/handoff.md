# Handoff: B301, round 01

## Summary

All six points are done in code, tests, README, help and role text.
A session is now the navigator of one project only: `navigate load --list`
registers no session, and `navigate`/`navigate load` in another project say
so in one line and register nothing. `navigate load` prints the talk part
first and the `Read` line again at the very end; an output of more than
25,000 characters gets a first line about long output. The compact hook asks
for `--days 1` when the newest day is 60 KB or more, else `--days 2`, and still
writes no file. An image of the person is a `[image]` person part (Claude Code
and Codex).

## Changes

- `src/loop/navigate/load.rs`
  - `owner()` decides `Here` / `Free` / `Other(PATH)`. It is `Here` when this
    project's `sessions` (or `started`) has the key. Otherwise it scans the
    other `blt-loop/<hash>/navigator` dirs. A dir counts only when it has the
    key, its new `root` file names a directory that still exists, and
    `state_dir(root)` is that dir. So a gone project frees the session.
  - `register()` writes the `root` file next to `sessions`.
  - `load --list` passes no session to `read_talk`, so it registers nothing.
    `Other` does the same for every `load` form.
  - Output order: talk part first, then `--- notes ---` and the notes start,
    then `\n{last}\n` again. The notes and the tail come only when the notes
    are shown.
  - `newest_kb()` gives the hook the size of the newest day with a talk. It
    builds the day texts in memory from the transcripts and day files, with
    no write, and uses the same `days_of()` as `load` and `--list`.
- `src/loop/navigate/talk.rs`
  - `refresh` is split into `build(write)`. `fresh_texts()` is the no-write
    form. `day_files_with()` puts fresh texts over the files on disk.
  - Image parts, as `IMAGE = "[image]"`:
    - Claude `user` content block `image` (not in a tool result turn);
    - Claude queued `prompt` blocks;
    - Codex `input_image`.
  - `path_of` is now `pub(super)`.
- `src/loop/navigate.rs`
  - `Nav.captured` and `long_first()` buffer the output of `navigate`, `load`
    and `load --list`. They print `LONG_LINE` first when the output has more
    than 25,000 characters.
  - The channel part of the start output goes through `emit_before_tail()`.
    It writes the buffer and the channel text inside the channel read, and
    counts the known tail (status line and the load's last line). So a broken
    pipe still fails before messages are marked read
    (`loop_navigator_channel_broken_pipe_preserves_marks`).
  - `status_line` is now `status_text`, made before the channel part and
    printed after it as before.
  - `start()` prints the other-project line and skips `mark_notes_seen` and
    `mark_start` for `Other`.
- `src/loop/navigate/hook.rs`: `days_to_load()`: 1 when `newest_kb >= 60`,
  else 2.
- Docs:
  - `loop/README.md`: the navigator section, `navigate`, `load` output, the
    long line, `--list`, images, the `root` file and the hook.
  - `loop/roles/navigator.md`: the compaction rule in one sentence.
  - `src/loop/help.rs`: `navigate load` and `hook compact` usage.
  - Snapshots of the navigator role (`tests/snapshots/loop/navigate/{start,place}`).
- Tests: 4 new CLI tests. Old tests are changed for the new order, for
  `--list` that no longer registers (they now run `navigate` first), and for
  the image part that was "no trace" before.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 `--list` registers no session | `tests/cli.rs:60035` `loop_navigator_session_stays_the_navigator_of_its_first_project`: the `load --list` with free session `s3` in Proj leaves `sessions`/`started` byte for byte and writes no `-s3` day file. The `load --list` of `s1` in other-proj leaves other-proj's `sessions`, `started`, `root` and `talks/*` byte for byte (`kept_talk`). `tests/cli.rs:59329`: `--list` writes no `load/` and keeps `loaded/claude-s1`. |
| 1 shows days of registered sessions | Same test: other-proj `--list` with s1 gives only `2026-12-16 1 KB` (s2's day), not s1's `2026-12-15`. |
| 2 not registered in another project, by no command | Same test: `navigate`, `navigate load` and `load --list` with s1 in other-proj start with `This session is the navigator of Proj (PATH) and is not added here.`. other-proj state stays byte for byte after each of them. |
| 2 `navigate` still prints notes | Same test: start output is `{line}Role:  navigator\n...`. |
| 2 `load` reads this project's talk only | Same test: load file has `words of other`, not `private words of proj`. |
| 2 gone project frees the session | Same test: s4 is registered in gone-proj, then gone-proj is removed. `navigate` in other-proj gives no line and adds `claude:s4` to its `sessions`. |
| 2 linked worktree is the same project | Same test: `git worktree add` of Proj, then `navigate` with s1 there gives no other-project line, and Proj's `sessions`/`started` stay the same. |
| 3 read line first and last | `tests/cli.rs:60160` `loop_navigator_load_puts_the_read_line_first_and_last_in_a_long_output`: the notes start is > 30,000 chars (asserted, with a channel set). The `Read` line is in the first 2,000 chars, and the output ends with `\n\n{Read line}`. |
| 4 long output first line | Same test: `load` output starts with `LONG_LINE` (once), `navigate` output starts with `LONG_LINE` then `Role:`, and a short `load` has no `LONG_LINE`. Old exact-output tests (`tests/cli.rs:59037` and others) show short outputs are not changed. |
| 5 days 1 / days 2 | `tests/cli.rs:60249` `loop_hook_compact_asks_for_one_day_when_the_newest_day_is_large`: newest day of 59 × 1024 B in reduced form (`--list` says `59 KB`) gives `--days 2`; one byte more (`--list` says `60 KB`) gives `--days 1`. A newest day only in the transcript (after midnight, 70 KB day before on disk) gives `--days 2`. |
| 5 hook writes no file, stays under limits | Same test: `kept_talk(state)` is the same before and after each hook run. `hook_context` asserts ≤ 9,000 chars. The run takes < 10 s (asserted). Real data probe (read only, output thrown away): Billet's 30 MB of navigator transcripts, release build 0.19 s, debug build 0.84 s, answer `--days 1`. |
| 5 role text one sentence | `loop/roles/navigator.md` compaction rule. `tests/cli.rs:57455` `loop_navigator_role_text_and_docs` checks the role text and README sentence. Prompt snapshots pass. |
| 6 image only → `[image]` part | `tests/cli.rs:60289` `loop_navigator_load_shows_an_image_of_the_person`: Claude image-only message gives `## 10:00 person\n[image]`. |
| 6 image with text → own part | Same test: Claude text+image gives `look at this` then a separate `[image]` part. Queued prompt image+text gives `[image]` then `queued words`. Codex `input_image` alone and with `input_text` give the same parts. Hook context also shows `[image]` (`tests/cli.rs` `loop_navigator_load_and_hook_keep_answers_after_empty_person_messages`), and so does the unit test `src/loop/navigate/talk.rs:3131`. |
| README, help, role texts agree | Read by me after the edits. `loop_navigator_role_text_and_docs` and `tests/loop_prompts.rs` pass. |
| New tests fail without the change | `git diff -- src > tmp/p; git checkout -- src; cargo test --test cli -- <4 new tests>`: all 4 FAILED. Then `git apply`. Failures: (1, 2) other-proj `--list` with s1 gave `2026-12-16 1 KB\n2026-12-15 1 KB\nTotal: 2 KB\n` (s1's private day in the other project); (3, 4) no `--- notes ---` / read line not first; (5) the 60 KB case got `--days 2`; (6) load file had no `[image]` parts. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0
- `cargo test --locked --no-fail-fast`: exit 0 (lib 183, cli 1077 + 1 ignored, loop_prompts 23, others ok)

## Disputed

None. Choices the auditor may want to check:

- "60 KB" uses the same KB number as `--list` (reduced bytes, rounded up to
  whole KB). So 59 × 1024 + 1 bytes is 60 KB and gives `--days 1`. The role
  text tells other agents to read that number from `--list`, so both rules
  give the same answer.
- `load --list` and `load` in another project also print the
  other-project line. The contract names `navigate` and `navigate load`, and
  `--list` is a form of `navigate load`.
- A project whose `sessions` file was written before this change has no
  `root` file until its navigator runs `navigate` or `load` once. Until then
  its registrations are not seen from other projects.
- Antigravity: no image record is known in its transcript, so no `[image]`
  part there. Not verified.
- Old wrong registrations stay as they are. Billet's session is already in
  the `sessions` files of ZXLore and EntropyFX (finding A), and no code
  removes it. A person can delete that line and those day files by hand.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b301
Branch: b301-keep-talks-apart-and-show-the-read-line-first-in-navigate-load
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff 22b66854b279 untracked e69de29bb2d1
