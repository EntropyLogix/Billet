# Audit B149, round 01 (lead)

Verdict: changes needed

Code: matches the handoff. No other auditor reports.

## Findings

- lead-1 (P2, normal use) `src/loop/work.rs:406`: the supervisor prints `Proposals added:` once, in the header at start, before any role runs. Contract: "At its end, the supervisor (`work`) ... prints". Proposals that roles add during `work` are not shown. The test `loop_work_lists_proposals_added_by_roles` (`tests/cli.rs:11451`) adds the proposal before `work`, so it does not test this. Expected: the line is printed at the end of the run, with a test where a role adds the proposal during the run.
- lead-2 (P2, normal use) `src/loop/proposals.rs:79` `added()`: lists every uncommitted `proposed` file in `.blt/open/`, not only the proposals that the roles of this issue added. Contract: "the proposals that the roles of the issue added". A proposal made by a person, or by another loop in parallel, is printed and committed in this issue's commit (read in code; `status` plus `proposal_number` have no link to the issue). Expected: only proposals of this issue's roles, or a contract that says "all uncommitted proposals" (person decides).
- lead-3 (P3, normal use) A proposal that a person approved before the close has status `open`, so it is neither printed nor committed (`proposal_number`, status check). The gap in numbers can remain. Expected: decision by the person.
- lead-4 (P3, rare system) The branch is behind main (`git log HEAD..main` shows 10+ commits, among them `blt-loop accept` changes in `close.rs`). The gates ran on the old base. Expected: rebase on main and run the gates again.
- lead-5 (P3, normal use) `src/loop/session.rs` `session_report`: result printing changed from one trimmed line to all lines, with no listed contract point. Covered by the closer session test (passes). Expected: the developer states why in the handoff.

## Verified claims

- Gates: `cargo fmt --check`, `cargo clippy --locked --all-targets -D warnings`, `cargo test --locked`: all pass (I ran them).
- Tests `loop_work_lists_proposals_added_by_roles` and `loop_closer_commits_and_lists_added_proposals` exist and pass; assertions read at `tests/cli.rs:11451`, `:19192`.
- Mutants (copy in `tmp/`): file list always `none` -> caught; `files()` returns nothing -> caught; status filter `proposed` dropped -> caught (work and closer tests fail).
- Missing/unreadable file: `fs::read` error is skipped (read in code; not probed).
- Not a git repo: `git_repo_above` returns an empty list (read in code; not probed).
- Tool failing in the middle: not used here, the commit path is the old `commit_issue_files`.
- Parallel work: see lead-2.
- Submodules, renames, case-insensitive FS, long paths: not used here, no new path logic beyond `git status -z --no-renames`.
- Run again: `files.contains` dedups; `finish_run` lists again (read in code).

## Not verified

- Behavior when `blt` prefix config is missing: falls back to `B` (read in code; not probed).
