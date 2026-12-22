# Audit: B275, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff a48b80b4cb95 untracked e69de29bb2d1). Base ea660dd; main (bb6f641) changed only `src/loop/usage.rs` since then, so no overlap with this change.

## Findings

### lead-1 (P2) One bad chapter `about.md` now hides the whole shared section, messages included

- Kind: forced failure
- Where: `src/loop/navigate.rs:2128-2131` (`chapter_state(&name)` with `map_err(...)?` for every chapter in the new list)
- Problem: the new list reads `about.md` of every shared chapter, and any error ends the whole shared part of start and load with `shared notes could not be read.` and `Next: blt-loop navigate shared DIR`. Before this change, start read only the current chapter, so a bad file in another chapter did not stop it. Now the shared index, shared open threads and `--- shared messages ---` (unread foreign messages) are not printed, and the message does not name the bad file. Case group (same cause, same path):
  - `about.md` of a non-current chapter not made by the tool (text `garbage`);
  - `about.md` of a non-current chapter unreadable (`chmod 000`);
  - `about.md` of a non-current chapter missing (also when another process removes a chapter between `layout` and `chapter_state`; not probed, same path).
- Reproduce: probe in a temporary dir (two projects `a`, `b` with the same shared notes; `a` makes shared chapters `alpha`, `beta`, `gamma`; current shared chapter `general`). Write `garbage` into `shared/chapters/gamma/about.md`, run `blt-loop navigate` in `b`. Base binary (built from ea660dd): `Chapter: shared:general (project-wide notes)`, shared index, threads and `Unread foreign messages: 0`. New binary: `shared notes could not be read.` / `Next: blt-loop navigate shared DIR`, no index, no threads, no `Unread foreign messages` line. Same result for `chmod 000` and for a moved-away `about.md`.
- Expected: a bad chapter `about.md` does not take away what start showed before: the shared index, open threads and messages of the current chapter still print. The list leaves out the bad chapter or names it with its file (as the tool names foreign files elsewhere); a test covers this.

### lead-2 (P2) The test does not prove "the text of the chapters is not printed" or "nothing with no open chapters"

- Kind: normal use
- Where: `tests/cli.rs:81183` (`n.ok(&["topic", "shared:alpha", "hidden"])`) and `tests/cli.rs:81201-81202`
- Problem: `topic shared:alpha hidden` makes a topic named `alpha` with summary `hidden` in the current chapter `shared:general`, not text inside chapter `alpha` (probe start output: `- shared:general.alpha: decisions 0, open threads 0; hidden`). So chapter `alpha` has no text, and the assertion `!chapters.contains("hidden")` cannot fail. The handoff row "Chapter text omitted" is not proven. Also no test has shared chapters that are all closed, so an empty `--- shared chapters ---` header is not caught. Two mutants live:
  - mutant `text`: after each list line, print that chapter's index (`index_view` of the chapter): test passes;
  - mutant `header`: print the `--- shared chapters ---` header also when no chapter is open: test passes.
- Reproduce: in a copy of the worktree in a temporary dir, apply each mutant to `src/loop/navigate.rs` and run `cargo test --test cli loop_navigator_shared_start_lists_open_chapters -- --exact`: `1 passed` for both.
- Expected: the test puts real text into an open chapter (a topic and a decision in `shared:alpha`, for example after `use shared:alpha`) and asserts that this text is not in the start output; a case with only closed shared chapters asserts no `--- shared chapters ---` header. Both mutants fail the test.

### lead-3 (P3) The `Chapter:` line now reads as part of the chapter list

- Kind: normal use
- Where: `src/loop/navigate.rs:2136-2161`
- Problem: the list is printed between `Notes:` and `Chapter:`, with no blank line after the last item, so `Chapter: shared:general (...)` looks like a list item of `--- shared chapters ---`. The project part of start prints the other way: `Chapter: ...` first, then `--- chapters ---`. Probe output:
  ```
  --- shared chapters ---

  - alpha: Alpha notes (read with blt-loop navigate show chapter shared:alpha)
  - beta: Beta: x (y) notes (read with blt-loop navigate show chapter shared:beta)
  Chapter: shared:general (project-wide notes)
  ```
- Reproduce: the probe above, `blt-loop navigate` in project `b`.
- Expected: `Chapter:` stays a header line after `Notes:` (as before this change and as in the project part), and the list is its own section after it, ending before the next `---` heading.

## Verified claims

- Gates (run by me in `/config/workspace/Billet-b275`): `cargo fmt --check` exit 0; `cargo clippy --all-targets --all-features -- -D warnings` exit 0; `cargo test --all-targets --all-features` exit 0 (973 passed, 1 ignored in `cli`; 23 passed in snapshots). Handoff numbers confirmed.
- No chapters: probe start with shared notes and no custom chapters prints no `--- shared chapters ---`; test assertion `tests/cli.rs:81173-81176`.
- Two open chapters with summary and read command: probe output above; test `tests/cli.rs:81192-81200`. The printed command works: `blt-loop navigate show chapter shared:alpha` from project `b` printed `Chapter: shared:alpha (Alpha notes)`, exit 0.
- Closed chapter not listed: probe (closed chapter `closed` absent); test `tests/cli.rs:81201`.
- Current shared chapter other than `general` (`use shared:alpha`): list and `Chapter: shared:alpha` correct (probe).
- All custom chapters closed: no list printed (probe); not covered by a test (lead-2).
- Retired chapter (`remove chapter shared:closed`): not listed (probe).
- `general` is not in the list. It always exists, and the contract says "with no chapters it prints nothing", so leaving it out is in line with the contract; not a finding.
- Load: `load_state` calls `print_start` (`src/loop/navigate/save.rs:2402`), so it prints the same list; not run by a probe because `save` needs a session transcript.
- Snapshots: only the role text in `tests/snapshots/loop/navigate/{start,place}/expected.json` changed; no snapshot has shared notes, so none needed the list.
- Documents: `loop/README.md:810-814` and `loop/roles/navigator.md:26-29` describe the list in Basic English.
- Contract notes: the issue has no notes; handoff says `none`. Nothing missing.
- Mutants (copy of the worktree in a temporary dir, test `loop_navigator_shared_start_lists_open_chapters`):
  - closed chapter listed (`closed.is_none() || true`): caught (`tests/cli.rs:81201`);
  - read command without `shared:`: caught (`tests/cli.rs:81193`);
  - chapter text printed: not caught (lead-2);
  - empty header with no open chapter: not caught (lead-2).
- Cases past the handoff:
  - files: missing, unreadable, not made by the tool: checked by a probe (lead-1); empty notes (no chapters): checked by a probe.
  - a tool failing in the middle of a change: not used here, because the change only reads; it writes nothing.
  - parallel work: a chapter removed by another process during start goes to the same path as a missing `about.md` (lead-1, not probed); main moved only `src/loop/usage.rs`, no conflict.
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because the list reads the shared notes directory by path, with no git.
  - the system (another OS, git version, long paths, letter case): not used here, because names come from the directory listing as stored and no path is built from user input beyond the existing `chapter_dir`.
  - a run started again or stopped: checked by a probe; start run many times gives the same output, and it writes nothing for the list.

## Not verified

- Behavior on a file system that ignores letter case (two chapter dirs differing only in case): would need such a file system.
