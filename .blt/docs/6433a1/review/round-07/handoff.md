# Handoff: B34, round 07

## Summary

Fixes D1–D7 of the round-06 decision. crew now reads and writes only its
own `Change:`/`File:` lines after the last `Fingerprint:` line; the
main-mode step 1 commits only the accepted files (`git commit -- FILES`),
also when other files are staged; the main-mode refusal after the
closer's commit has its own simple `Next:` and names files without C
quotes; closer.md has the full sentence and is wrapped. New tests cover
the `HEAD0` floor, the point-8 refusal in main mode after a rewrite, the
missing `File:` lines, and the body lines.

## Changes

- D1: new test `crew_closer_rejects_main_code_whose_audited_commit_was_reverted`
  (tests/cli.rs:9704). New helper `Closer::record_fingerprint`
  (tests/cli.rs, also used by `new_with_committed_code`). No code change.
- D2: new test `crew_closer_rejects_closed_committed_main_code_whose_commit_left_main`
  (tests/cli.rs:9729). No code change.
- D3: crew/bin/crew: new `closer_lines NAME` reads `NAME:` lines only
  after the last `^Fingerprint:` line; `accepted_list` and the three
  readings of `Change:` use it; `store_change` deletes `Change:`/`File:`
  lines only after the last `Fingerprint:` line and writes the new ones
  right under it. crew/README.md says this. New test
  `crew_closer_keeps_change_and_file_lines_of_the_handoff_body`
  (tests/cli.rs:9747).
- D4: crew/roles/closer-main.md step 1 is now
  `git --literal-pathspecs add -A -- FILES && git --literal-pathspecs commit -m MESSAGE -- FILES`,
  with text that the message goes before `--` and that other files stay
  out of the commit also when staged; the `git diff --cached` stop is
  removed. crew/README.md says it. `Closer::expected(1)` for main mode
  and `run_step` (replaces `-m MESSAGE`) updated; the prose check in
  `crew_closer` quotes the new text. `crew_closer_leaves_other_uncommitted_files_in_main`
  now stages `session.txt`.
- D5: new test `crew_closer_rejects_main_code_without_file_lines`
  (tests/cli.rs:9775). No code change.
- D6: crew/bin/crew `main_code`: own refusal with
  "Next: a person restores these files as they are in commit HASH and runs
  blt-crew close ID again, or returns the issue with blt rework ID --reason TEXT",
  where HASH is the commit that `accepted_on_main` found (new `PROOF`).
  File names come from `git status --porcelain -z --no-renames`, so no C
  quotes. Branch mode (`changed_refusal`) is unchanged. `crew_closer`
  main part asserts the full text; new test
  `crew_closer_names_a_changed_main_file_with_a_space` (tests/cli.rs:9806).
- D7: crew/roles/closer.md: "only the files of the accepted change are
  the accepted work"; permission paragraph and stop rule wrapped; longest
  line is now 74 characters, like the other paragraphs.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | tests/cli.rs:9716 full refusal "files of the accepted change of ID were changed by commits on main after the handoff: code.txt, new.txt." with `Next:`; :9723 `Closer::state` unchanged; :9724 status `review`. Mutants run by me: `accepted_on_main` without `"$HEAD0"` → test fails; floor check replaced with `true` → test fails. |
| D2 | tests/cli.rs:9741 `c.refused_closed_unchanged()` (full point-8 text and unchanged state, :8851). Mutant without `[ "$STATUS" = closed ] && closed_before_integration` before the "branch was rewritten" refusal → test fails. |
| D3 | tests/cli.rs:9760 the `## Changes` section after `blt-crew close` is exactly the two body lines; `c.steps` asserts the step-1 command is `expected(1)` (`code.txt new.txt`, tests/cli.rs:8882); steps 1–3 run and `assert_closed` passes. Mutant restoring the whole-file delete in `store_change` → test fails. |
| D4 | tests/cli.rs:9693 `git diff --cached --name-only` is `session.txt` after step 1; the commit holds only `code.txt`, `new.txt`; next close prints `Start: step 2 of 3`. The old step-1 command (`... && git commit`) as a mutant of closer-main.md → test fails. Prose check tests/cli.rs:9260. |
| D5 | tests/cli.rs:9792 full refusal "the code of ID is not the code of the last handoff." with `WARNING`, `handoff:`, `now:` lines and `Next:`; :9801 state unchanged. Mutant `[ -n "$(accepted_list)" ] ||` → `true ||` → test fails. |
| D6 | tests/cli.rs:9274 main-mode full text with new `Next:` (and state unchanged after it); tests/cli.rs:9824 `new name.txt` printed without quotes; :9814 step-1 command quotes it as `'new name.txt'`. Branch-mode `Next:` still asserted in `crew_closer` (`changed_next`). |
| D7 | `awk '{print length}' crew/roles/closer.md \| sort -n \| tail -1` → 74; `crew_closer` prose check passes. |

## Checks run

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked --lib --test cli` → 11 + 105 passed, 0 failed
- `cargo +1.89 test --locked` → 11 + 105 passed, 0 failed
- Mutants: a script in my scratch directory (outside the repository)
  changed one place at a time, ran only the named test with `--exact`,
  and restored the file (checked with `cmp`): all six mutants above
  were killed.
- `shellcheck` is not installed here; not run.

## Disputed

- D5, not disputed, but the steps differ: with only "remove the `File:`
  lines" the second `blt-crew close` still sees the handoff's
  fingerprint and writes the lines again, so it does not refuse. The test
  writes an untracked `session.txt` (another session's file) before the
  second close, so the fingerprint differs and the guard at the
  `accepted_list` check is reached. The mutant still fails it.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b34
Branch: b34-closer-role
Fingerprint: HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0 diff 6b3460ef4c77 untracked 687cca41f9e1
