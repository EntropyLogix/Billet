# Audit lead: B209, round 01

Code: matches the handoff (HEAD e51b2fc, diff 5c071dde725f). No other reports. Contract notes: none in the handoff, none required.

## Findings

### lead-1 (P3, normal use)
Case group: refusals of a bad option or wrong argument count that carry no `Next:` line, on commands that take an ID. Cases (run in a temp repo with `BLT_LOOP_INTERNAL=1`):
- `blt-loop audit B1 --bogus`: usage only, no `Next:`.
- `blt-loop answer B1`: usage only.
- `blt-loop status 1 2 3`, `blt-loop status B1 --help`: usage only.
- `blt-loop close --x`: usage only.
Expected: a `Next:` line. These paths are not empty-ID or `--help` faults and were refused before; the contract's "Done when" names the `work`/help/empty-ID calls. Not blocking.

## Verified claims
- `work --help`, `-h`, `work ID --help`: run; exit 0, usage on stdout, `git status` clean (probe).
- `work`, `work ""`, `work --bogus`, `work -x`, `work B1 extra`, `work B1 --profile`, `work "a b"`: exit 2, usage and `Next:`, no file written (probe, `git status --short` empty).
- `--help` for receive, config, flow, accept, navigate: usage, exit 0 (probe).
- `blt-loop work B999`: refused by `blt show`, no file written (probe).
- Test `loop_id_commands_reject_help_and_bad_ids_without_writing` (tests/cli.rs:13381): run, passes on the code; reads asserts for exit code, usage, `Next:`, tree snapshots.
- Diff read for all 12 source files; the `load_at` check (issue.rs) only adds a refusal when `blt show` gives no `id`/`docs_dir`.
- Gates: handoff claims pass; fmt, clippy and full suite not rerun by me (only the new test); not used because the handoff fingerprint matches.

Mutants:
- Dropped the `valid_id` check in `work.rs` (copy in tmp): the new test fails. Caught.
- Other points are covered by the same test; text-only points need none.

Edge cases:
- files missing/unreadable/empty, change failing in the middle: not used here, because the change only refuses before any write.
- parallel work, submodules, other OS/case-insensitive fs, run restarted: not used here, because no new state or path logic.
- Note: main is 2 commits ahead of the branch base (e51b2fc); the branch needs `git rebase main` before the merge (release.sh touched). No conflict seen in the files of this diff.

## Not verified
- A `Next:` line for all other commands' older refusals: no probe beyond lead-1 cases.

## Verdict

accepted
