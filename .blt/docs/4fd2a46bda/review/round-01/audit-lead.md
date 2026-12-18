# Audit: B195, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff a0d0c586eda4 untracked e69de29bb2d1). Read as a diff against `main` 59357a9 in `/config/workspace/Billet-b195`.

## Findings

### lead-1 (P2) "Kind" has two meanings in the new rules

- Kind: normal use
- Where: `loop/roles/auditing.md:57-58`, `loop/README.md:1129-1133`, `loop/roles/lead.md:8-9`, `loop/roles/dev.md:8-9`, `loop/roles/dev.md:36`
- Problem: The contract means a kind of cases: cases with the same cause on one path. In the role texts `Kind:` already means `normal use`, `forced failure` or `rare system`, and the report template has that field. The new text does not keep the two apart. Cases:
  - `auditing.md:57-58`: "A finding names the kind and lists its cases; one finding for one kind." is in the list directly after the `Kind:` line. Read as written, all `normal use` problems become one finding.
  - `README.md:1129-1131` says this directly: "Each finding names its kind (`normal use`, `forced failure`, or `rare system`) and lists its cases; one finding for one kind." This is not the contract rule.
  - `lead.md:8-9` and `README.md:1131-1132`: "findings of one kind" go into one decision item, with no text that says which kind. Unrelated findings can be joined.
  - `dev.md:8-9`: "all cases of its kind", and each finding the dev reads has a `Kind:` field with the other meaning.
  - `dev.md:36`: "Name the kind and the tests that cover each case." follows "For each contract or decision item". A contract item has no kind; the text does not say that the rule is for fixed findings.
  This breaks AGENTS.md "clear, one meaning" and the contract point that the role texts have the rules.
- Reproduce: read the lines above; `grep -n "Kind:" loop/roles/auditing.md loop/templates/audit.md`.
- Expected: The role texts and the README use a different term for cases with the same cause on one path, say what it means, and keep `Kind:` only for the three values.

### lead-2 (P2) No test for a round after P1 or P2 and then only P3

- Kind: normal use
- Where: `tests/cli.rs:25268-25341` (`loop_audit_names_the_round_kind`), for `src/loop/review_role.rs:598-609`
- Problem: "A round after one such round gets the later round kind" has two cases: the P1 or P2 decision is the last one, or it is the one before the last. The test has only the first (round 04). With the check of the last decision removed, the test passes. That error gives a full round when the last decision has only P3 items.
- Reproduce: in a copy, remove `&& decision_has_blocking_item(issue, issue.rounds - 1)` and run `cargo test --locked --test cli loop_audit_names_the_round_kind`: exit 0.
- Expected: the test fails for this mutant. The product code is correct here: a probe with P2, then P3, gives `later round`.

## Verified claims

- Gates in the worktree, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 63, 738 with 1 ignored, 23 passed; 0 failed).
- Round kind code: `src/loop/review_role.rs:587-609` reads the two previous `decision.md` files with `issue::priority_counts(.., "Changes")`; the header is the same function for the lead and the other auditors (`:1103`). No agent counts.
- `auditing.md:24-45`: the case list and the mutant rule for a first round are also for a full round; later rounds find the cause of each fix and check the same kind of cases.
- README names the three round kinds and when the full round comes (`loop/README.md:1106-1117`).
- Mutants in a copy, only `loop_audit_names_the_round_kind` run:
  - full after two P1 or P2 rounds: only P1 counts, only P2 counts, never full: caught;
  - later after one such round: either decision is enough, only the last decision is read: caught; only the decision before the last is read: not caught (lead-2);
  - later after only P3: P3 counts too: caught;
  - reopened issue starts with a first round: reopen ignored, fuse checked before the first round: caught.
  - Points without mutants: the three role texts and the README (text).
- First-round cases:
  - files: checked by a probe. Previous `decision.md` missing, empty, unreadable, a directory, or the template not filled in: exit 0, `later round`. CRLF line ends and `(P1):` are counted. A P1 heading outside `## Changes` is not counted.
  - a tool or command failing in the middle of a change: not used here, because the new code only reads files.
  - parallel work: not used here, because it reads only the documents and history of its own issue.
  - the repository: not used here, because the new code runs no git command.
  - the system: not used here, because the new code only joins a path and reads a file as the other commands do.
  - a run started again or stopped in the middle: checked by a probe. A second start of the same round gives the same kind.
- Reopen: checked by a probe. After a reopen, the first round is `first round`. The second can be a full round when the last decision before the reopen also has a P1 or P2 item. See the decision, rejected points.

## Not verified

- Report 2 says that `loop_modes_same_steps_and_stops` and `loop_engine_repeated_stop_block_appended_and_printed_once` failed in two full runs. They passed in my one full run. Repeated full runs on `main` would show if they fail at times without this change.
- Other operating systems.
