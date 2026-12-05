# Audit: B91, round 01 (lead)

## Verdict

changes needed: 2 findings (lead-1 P2, lead-2 P2).

## Code state

`blt-loop audit B91` and `blt-loop status B91`: `Code: matches the handoff (HEAD d737c68 diff 3a0de9524bab untracked e69de29bb2d1)`. Read as `git diff` in `/config/workspace/Billet-b91` (3 files: `loop/bin/loop`, `tests/cli.rs`, `loop/README.md`).

## Findings

### lead-1 (P2) A not-closed issue before another cause is dropped from "issues left"

- Where: `loop/bin/loop:2173-2193` (`archive_one` returns for a not-closed issue without keeping it for `archive_left`); `loop/bin/loop:2019-2037` (`archive_left` lists only `archive_ids`, `archive_current` and `archive_rest`).
- Problem: when a not-closed issue comes before an issue with another cause, the refusal line `issues left:` does not name the not-closed issue, and no line names its status. Before this change the same run named it. README (`loop/README.md:673-674`) says that on a refusal blt-loop names the issues left. The new test has this case (`archive --finish X A`, A edited) but checks only the `Next:` line.
- Reproduce: probe in a temporary repo with `target/debug/blt` of the worktree: B1 closed with committed `old.md`, B3 open; edit `old.md` of B1; run `loop/bin/loop archive B3 B1`. Output with the change:
  `No issues were archived in this run; issues left: B1`. Same run with `loop/bin/loop` from `d737c68`: `issues left: B3 B1`. Same with an unknown ID: `archive B3 B999` gives `issues left: B999` (old: `B3 B999`).
- Expected: `issues left:` names every given issue not archived, in the given order, as before the change (`issues left: B3 B1`; `issues left: B3 B999`). A test checks this line for a not-closed issue before another cause.

### lead-2 (P2) With no ID left, `Next:` says more than the issues and their status

- Where: `loop/bin/loop:2001-2009` (`archive_refuse_open`); test `tests/cli.rs` `loop_archive_next_names_command_without_issues_not_closed` (asserts `Next: {y} is claimed; {one}`).
- Problem: contract point 1: "When no ID is left, `Next:` names only the issues and their status." Point 1 adds "when to archive them" only for the case with a command. The code prints `Next: B4 is claimed; archive it after it is closed`. The worktree's own README text (`loop/README.md`, new paragraph) also says "names only the issues and their status", so code and README do not agree.
- Reproduce: test above, `archive Y` and `archive X Y` cases; or in a probe repo `loop/bin/loop archive B4` with B4 claimed.
- Expected: `Next: B4 is claimed` and `Next: B3 is open, B4 is claimed`; the test asserts these lines.

## Verified claims

- Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo test`: 214 passed, 0 failed.
- Point 1, one and some not closed: test asserts `Next: blt-loop {command} {a} {b} ({x} is open; {one})` and `({x} is open, {y} is claimed; {many})`; repeated X gives one entry. Probe: `archive 1 B3` gives `Next: blt-loop archive 1 (B3 is open; ...)` (given words kept). Mutants (copy in a temporary directory, test rebuilt there): drop the repeated-ID check (`archive_open_listed && archive_dropped=yes`): killed; plural text fixed to singular: killed.
- Point 1, all not closed: see lead-2. Mutant "bare command when no ID is left": killed.
- Point 2, `--finish`: same test, second pass; snapshot and `summary.md` unchanged. Mutant "drop `--finish` from the command": killed.
- Point 3, other causes keep the old `Next:`: probe `archive B1 B3` and `archive B3 B1` with B1 edited, and `archive B999 B3`, `archive B3 B999`: old `Next: a person fixes the cause, then runs ... again` line. The handoff's choice (other cause wins) agrees with point 3. "issues left" in this case: lead-1.
- `issues left` for the only-not-closed case: mutant "drop `archive_rest=$archive_open_words`": killed.
- Point 4, Basic English: read the new messages and README paragraph; short, one meaning; text of the contract example used. No mutant: text.
- Contract notes: the description has no `Contract notes:` IDs; handoff says "None".

## Not verified

- Concurrency (issue closed or reopened during the run): not probed; `archive_finish_apply` still checks status, code unchanged there.
