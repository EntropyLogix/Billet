# Audit: B301, round 01 (lead)

## Verdict

changes needed

## Code state

The handoff fingerprint matches the worktree. HEAD is
99fc27613cc210008cc2e508f456bc9878f9b32a. The reported diff and untracked
fingerprint are unchanged.

No other auditor report was in progress or available. I used the handoff,
the issue contract, the code in `/config/workspace/Billet-b301`, the four
named CLI tests, the full test suite, and the two clippy gates.

## Findings

### lead-1 (P2) Old registrations without `root` are treated as free

- Kind: normal use
- Where: `src/loop/navigate/load.rs:145-169`
- Problem: `owner` skips every foreign state directory whose `root` file is
  missing or unreadable. A session registered by an older version has
  `sessions` and `started` but no `root`, so the next project treats the
  session as free and adds it. This breaks contract point 2 and can expose
  the first project's talk in the second project.
- Reproduce: In a temporary home, run `navigate load` for session `s1` in
  project `p1`, remove `p1`'s navigator `root` file, then run `navigate load`
  for `s1` in project `p2`. The second command prints a normal load result and
  `p2`'s `sessions` file contains `claude:s1`.
- Expected: The second command starts with the other-project line and leaves
  `p2`'s registration files unchanged. A missing `root` must not make a live
  registration free.

### lead-2 (P1) Registration is partial when writing `root` fails

- Kind: forced failure
- Where: `src/loop/navigate/load.rs:182-200` and
  `src/loop/navigate.rs:2329-2342`
- Problem: `register` writes `sessions` before `root`. If the `root` write
  fails, `sessions` still contains the new session. `load` only warns, and
  `navigate` ignores the error. The missing `root` then triggers lead-1 and
  lets a later project register the same session, which can expose private
  talk.
- Reproduce: In a temporary project state, make `navigator/root` a directory,
  remove the old session registration, and run `navigate load` for a new
  session. The command warns, but `sessions` contains the new session while
  `root` is still a directory.
- Expected: A failed registration changes no registration files. The command
  must report the failure and leave the session available to register only
  after the state can be written completely.

## Verified claims

- `--list` does not register a free session. Checked by the named CLI test
  `loop_navigator_session_stays_the_navigator_of_its_first_project`.
- Registered sessions are isolated between projects, including a linked
  worktree and a removed project. Checked by that same CLI test.
- The talk part and the `Read` line appear in the required first and last
  positions. Checked by
  `loop_navigator_load_puts_the_read_line_first_and_last_in_a_long_output`.
- Long output starts with the required warning. Checked by the same test.
- The hook chooses 2 days at 59 KB and 1 day at 60 KB, writes no talk files,
  and stays within its limits. Checked by
  `loop_hook_compact_asks_for_one_day_when_the_newest_day_is_large`.
- Image-only and text-plus-image person messages produce the required parts.
  Checked by `loop_navigator_load_shows_an_image_of_the_person`.
- README, help and navigator role text agree. Checked by the full CLI suite
  and `loop_navigator_role_text_and_docs`.
- Files with missing `root`: checked by the temporary ownership probe, which
  found lead-1. Unreadable state files: not used here because no permission
  failure was needed to reproduce the contract break. Files not made by the
  tool: not used here because the probe used tool-created state except for
  the deliberate `root` directory failure. Empty files: not used here because
  the contract has no empty-file recovery rule.
- A command failing in the middle of a change: checked by the temporary
  `root` write-failure probe, which found lead-2.
- Parallel work: checked by the full suite test
  `loop_navigator_lock_covers_two_projects_sharing_one_home`. No finding.
- Submodules, nested checkouts, renames and long histories: not used here
  because this change scans navigator state directories and does not inspect
  repository history. Linked-worktree ownership was checked by the named CLI
  test.
- Another OS and another Git version: Windows clippy compilation passed.
  Runtime checks on Windows, case-insensitive filesystems and long paths
  were not used here because this audit ran on Linux.
- A run started again or stopped in the middle: not used here because the
  changed registration path has no restart journal. Existing load persistence
  tests passed.

Mutants for the six behavior points all failed their focused tests. The
`--list` registration condition and the foreign-owner result were mutated
separately and both failed
`loop_navigator_session_stays_the_navigator_of_its_first_project`. Removing
`last` repetition failed the long-output test. Raising the long-output
threshold failed that test. Changing `>= 60` to `> 60` failed the hook test.
Removing the Claude image branch failed the image test. Text and document
points had no mutants because they have no product behavior branch.

## Not verified

- Antigravity image records were not available in the repository tests.
- Runtime behavior on a case-insensitive filesystem and Windows was not run.
- Existing user state was not inspected. The missing-`root` probe represents
  the legacy state described in the handoff.

