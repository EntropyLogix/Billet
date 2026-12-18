# Audit: B195, round 01 (2)

## Verdict

accepted

## Code state

`Code:` from `blt-loop audit B195` and `blt-loop status B195`: matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff a0d0c586eda4 untracked e69de29bb2d1). `blt-loop fingerprint` in `/config/workspace/Billet-b195` after my work gave the same value. I read the diff of the 10 changed files against main 59357a9 in `/config/workspace/Billet-b195`. The contract has no `Contract notes:` IDs and the handoff lists none.

Round 01 is a first round: six problem kinds, probes and a mutant for every contract point about behavior. No previous decision; no other auditor report. Reports used: this lead report only.

## Findings

No findings.

## Verified claims

- Auditing rules (`loop/roles/auditing.md:24-38,41-42,57-58`): first or full round checks the case list and makes a mutant for every behavior point; later rounds find each fix's cause and check all cases of its kind on that path, also earlier fixed cases; a finding names the kind and lists its cases, one finding for one kind. Read in the worktree. Prompt pins `tests/cli.rs:9589-9601,9797-9804` pass in `loop_review_loop`.
- Lead rules (`loop/roles/lead.md:8-9`): judge the change as a whole; join findings of one kind into one decision item. Read. Pin `tests/cli.rs:9804` passes.
- Dev rules (`loop/roles/dev.md:8-9,36`): fix the cause and all cases of its kind; the handoff names the kind and the tests that cover each case. Read. Pins `tests/cli.rs:9490-9491` pass.
- README (`loop/README.md:1106-1136`): names the three round kinds, quotes the full-round `Round kind:` value, says when it comes and that blt-loop counts decision-file items, and states the role rules. Read.
- Code (`src/loop/review_role.rs:587-609`): `decision_has_blocking_item` reads `issue.path("review/{round_name}/decision.md")` and `issue::priority_counts(&path, "Changes")`, and treats P1 or P2 as blocking. `round_kind` returns first when `issue.rounds - issue.reopen_rounds == 1`, full when `issue.rounds > 2` and the decisions of rounds `rounds - 1` and `rounds - 2` both have a blocking item, else later. `audit_report_body` calls `round_kind` at `:1103` for both the lead and extra auditors through `header`. Read.
- Test `loop_audit_names_the_round_kind` (`tests/cli.rs:25268-25341`) covers round 01 first; rounds 02 and 03 later after P3-only decisions; round 04 later after one P2 round; rounds 05 and 06 full after two P1/P2 rounds; rounds 07 and 08 first after close/reopen over a P1/P2 tail; it checks both the lead and the extra auditor. Ran it: 1 passed. Prompt snapshots: `cargo test --locked --quiet --test loop_prompts`: 23 passed.
- Gates from the README in `/config/workspace/Billet-b195` with the default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` final run exit 0 (14, 63, 738 passed and 1 ignored, 23 passed; 0 failed). Two earlier full runs failed on loop engine tests not in this diff (`loop_engine_repeated_stop_block_appended_and_printed_once` once, `loop_modes_same_steps_and_stops` twice at scenario `round_limit`); both tests pass alone and in the final full run, and this diff does not touch the loop engine or those tests.
- Handoff evidence table lines and assertions read and confirmed: `auditing.md:24-38,41-42,57-58`, `lead.md:8-9`, `dev.md:8-9,36`, `tests/cli.rs:9490-9491,9589-9601,9797-9804,25268-25341`, `src/loop/review_role.rs:587-609`, `loop/README.md:1106-1136`.
- Mutants in a copy (`tmp/b195-r01-lead/mut`, `target` removed first so its test binary and `blt` binary come from the copy; only `loop_audit_names_the_round_kind` run):
  - Full round after two P1/P2 rounds: M1 count only P1 -> caught; M7 count only P2 -> caught; M5 read the previous decision from `handoff.md` instead of `decision.md` -> caught.
  - Later after one P1/P2 round: M2 either last decision enough (`&&` -> `||`) -> caught.
  - Later after only P3 rounds: M3 count P3 as blocking -> caught.
  - Reopened issue starts with first round: M4 use `rounds == 1` and drop the reopen subtraction -> caught.
  - Lead and extra auditor header both give the kind: M6 give kind only when the auditor is lead -> caught.
  - Points without mutants: the auditing, lead and dev rules and the README (text/document points); the full-round first-round rules are text in `auditing.md`, pinned by `loop_review_loop`.
- First-round problem kinds:
  - files: checked by a probe in a temporary copy: missing, empty, unreadable (`chmod 000`) and directory-in-place-of-file previous `decision.md` all start with exit 0 and `Round kind: later round`; hand-written `decision.md` files with P1/P2 give full or later as expected.
  - a tool or command failing in the middle of a change: not used here, because `round_kind` only reads the two previous decision files and writes nothing; a failed read (unreadable file or directory) gives empty counts and `later round` with exit 0.
  - parallel work: not used here, because the kind comes only from the issue history and that issue's own `review/round-NN/decision.md` files; it reads no `main` and no other issue.
  - the repository: not used here, because it reads no git tree, submodule, checkout layout or rename; issue history and docs path are existing `blt show` data.
  - the system: not used here, because the new code is Rust file read and string compare with no OS, git version or platform path behavior; the file name is the existing `decision.md`.
  - a run started again or stopped in the middle: checked by a probe: two starts of `blt-loop audit` on the same full round give the same `Round kind`; removing the current round `audit-lead.md` and `decision.md` placeholders and starting again gives the same kind, because the kind is read from the two previous rounds at each start.

## Not verified

- Second round after a reopen over a P1/P2 tail: not probed; the code counts the two previous round decisions across the reopen (only the first round after reopen is forced to first). Confirm if the fuse should reset at reopen.
- Other OS and case-insensitive file systems: not tested; the change has no platform-specific code and uses the existing `review/round-NN/decision.md` path.
