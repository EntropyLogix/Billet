# Handoff: B42, round 08

## Summary

All nine changes of the round-07 decision are done in `../Billet-b42`
(branch `b42-add-archivist`). Archive checks now read paths without Git
quoting or pattern escapes, accept only correct shell quoting in
`git show` lines, keep `BLT_DIR` in printed commands, name the issues
left on every refusal, require the exact summary headings, and warn about
summaries larger than 3072 bytes. Seven new tests and four new cases in an
existing test cover this. Each new behavior was checked with a mutant.

## Changes

- D1 (`crew/bin/crew`): `archive_documents_match` no longer reads names
  from `git ls-tree --name-only` (Git C-quotes non-ASCII, `"` and `\`).
  It counts the saved files with `ls-tree -r -z` (`tr -cd '\0' | wc -c`)
  and, on `--finish`, takes one off when
  `git cat-file -t OLD_HEAD:PREFIX/DOCS/summary.md` is `blob`, so no name
  is compared. In the same way, `archive_is_archived` no longer uses
  `find -path "$ROOT/..."`, where `\`, `[`, `*` and `?` in the registry
  path act as pattern characters. It now looks only at the entries of the
  documents directory (`-mindepth 1 -maxdepth 1 ! -name summary.md`).
  Without that change, a registry below `back\slash` failed in the
  post-commit check with "a hook changed the archive files".
- D2 (`crew/bin/crew` `archive_shown`): after the outer quotes are taken
  off a quoted object, crew removes every `'\''` and skips the line if any
  `'` is left. Only then does it unescape.
- D3 (`crew/bin/crew` `role_archive`, `archive_role`): `locate` now runs
  first. When `BLT_DIR` is set, `archive_crew` is
  `BLT_DIR=<resolved, quoted> $CREW`. The `Finish:` line and every
  `Next:` retry command (`archive_again`) use it. README says so.
- D4 (`crew/bin/crew`): during the candidate checks and the finish step,
  `archive_refuse` also prints `archive_left`:
  `No issues were archived in this run; issues left: <checked IDs,
  current ID, IDs not yet checked>`, plus `Already archived: <IDs>` when
  the run skipped some. Then it prints the exact retry `Next:` command. A
  `blt show` failure in `load` goes the same way during the checks.
  `--release` uses the same loop (the IDs from `blt list` become the
  positional arguments). The `archive_apply` failure now uses the same
  message. The checks and their order are unchanged, and no file is
  changed.
- D5 (`tests/cli.rs`): two new tests, one for a summary-only directory
  that is edited or uncommitted at archive start, and one for
  `archive --finish` when the document commit is not on the upstream.
- D6 (`crew/bin/crew` `archive_summary_problem`): the first line must be
  the first rendered template heading. The heading lines
  (`^#+([ \t]|$)`) must be exactly the template headings, in order, and
  no others. New message: `the summary of ID must begin with "# Archive: ID"
  and have only the template headings, in order`. `archivist.md` says the
  first line is that heading.
- D7 (`crew/bin/crew`, `crew/README.md`, `crew/roles/archivist.md`):
  after a successful finish, crew prints one line to stderr for each
  summary over 3072 bytes:
  `blt-crew: warning: DOCS/summary.md has N bytes, more than 3072; a person looks at it`.
  The exit code stays 0.
- D8 (`crew/SKILL.md`): the exception names both
  `blt-crew archive ID...` and `blt-crew archive --release NAME`, and
  says that the archivist writes the summaries and runs the `Finish:`
  command. Neither code span is split across lines.
- D9 (`crew/README.md`): the archive paragraph is now after the closer
  section (`crew/README.md:421`). It follows "A step counts as done
  only…" (`:417`) and comes before "Roles carry no names" (`:451`). The
  closer section (`:339`–`:419`) reads without a break. The row and the
  layout lines are unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_archive_finishes_registry_below_git_quoted_directory` (`tests/cli.rs:12927`): for `regístry`, `q'uote`, `back\slash` and `glob [x]*?` (`:12928`), a tracked `summary.md` plus `old.md`: finish says archived (`:12949`), only `summary.md` is left (`:12953`), and the `git show` lines give the old bytes in `sh` (`:12958`). Mutants: the old `find -path` check and "do not take the summary off the count" each make it fail. |
| D2 | `crew_archive_refuses_unescaped_quote_in_git_show` (`tests/cli.rs:12971`): `'\''` replaced by `'` is refused with "has no git show line…" (`:12987`), and the snapshot and files are unchanged. The valid summary archives (`:12993`), and its escaped line gives the bytes in `sh` (`:12995`). Mutant: without the new `case` check, the test fails. |
| D3 | `crew_archive_prints_commands_with_blt_dir` (`tests/cli.rs:13004`): from another checkout with `BLT_DIR`, the refusal `Next:` starts with `BLT_DIR=<registry> ` (`:13026`), and that line, run in `sh` without `BLT_DIR`, starts the archivist (`:13030`). `Finish:` equals `BLT_DIR=<registry> blt-crew archive --finish ID` (`:13045`), and running it archives the named registry (`:13050`). Mutant: without the prefix, the test fails. |
| D4 | `crew_archive_refusal_names_issues_left` (`tests/cli.rs:13063`): `archive D A B C` with B dirty gives `issues left: A B C` (`:13095`), `Already archived: D` (`:13101`) and the exact retry command, with the snapshot unchanged (`:13111`). `--release R1` lists A, B and C and `Next: … blt-crew archive --release R1 again` (`:13125`), with the snapshot unchanged (`:13128`). Mutant: without `archive_left`, the test fails. |
| D5 | `crew_archive_start_refuses_unsaved_summary_only_documents` (`tests/cli.rs:13133`, refusal `:13152`, snapshot `:13154`); `crew_archive_finish_refuses_documents_missing_from_upstream` (`tests/cli.rs:13161`, refusal `:13181`, snapshot `:13183`). Mutant M2e (without `archive_clean` on start) is killed by the first test, and M2f (without the upstream check on finish) by the second. |
| D6 | `crew_archive_finish_refuses_bad_summaries` (`tests/cli.rs:12076`): new cases `first heading` (`:12134`), `intro` (`:12144`) and `extra heading` (`:12150`), plus the `heading` and `order` cases, are each refused with the new message, and the snapshot and files are unchanged. Mutant: without the `FNR == 1` rule, the test fails. |
| D7 | `crew_archive_warns_about_large_summary` (`tests/cli.rs:13189`): a summary of 3,300+ bytes and a small summary archive together with exit 0, and stdout and stderr together hold exactly one warning line, which names the large summary and its size (`:13219`). Mutant: without the warning, the test fails. |
| D8 | `crew_shows_people_only_the_usage_forms` (`tests/cli.rs:11604`): new assertion, "the archivist exception names both starts" (`:11713`). It also checks that every `blt-crew …` code span in SKILL.md is a usage form. |
| D9 | `grep -n` on `crew/README.md`: the closer is at `:339`–`:419`, archive at `:421`, "Roles carry no names" at `:451`. There is no test; this is a prose change. |

## Checks run

- `cargo fmt --all -- --check`: OK.
- `cargo clippy --locked --all-targets -- -D warnings`: OK, no warnings.
- `cargo test --locked`: all passed (11 + 150, 0 failed).
- `cargo +1.89 test --locked`: all passed (11 + 150, 0 failed).
- Mutants, made one at a time on a copy of `crew/bin/crew` and then
  restored (`cmp` equal): M2e, M2f, D1-find, D1-count, D2, D3, D4, D6
  and D7. Each was killed by the test named above.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b42
Branch: b42-add-archivist
Fingerprint: HEAD 33a8d7949462c67ce9a4754c5c8fcfe005dae3f9 diff 9a040ae2ab0f untracked 0b668cc550e8
