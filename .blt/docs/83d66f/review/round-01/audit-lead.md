# Audit: B57, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B57` and `blt-loop status B57`: `Code: matches the handoff (HEAD 8e05848669d8c362d873d12c12799b14fb4b6880 diff 08cfe1879df0 untracked e69de29bb2d1)`. Read as `git diff` in `/config/workspace/Billet-b57` (4 files changed, no new files).

## Findings

### lead-1 (P3) No test that a session which is `gone` still blocks a new start

- Where: `loop/bin/loop:2794`-`2799` (`session_failed`, the case `*[!0-9]*`); `tests/cli.rs:11468` (`loop_session_starts_a_failed_role_again`).
- Problem: the handoff ("Disputed") and `loop/README.md:193` say that only a numeric non-zero exit code counts as failed, and that a session whose process is gone does not restart. No test checks this. A mutant that lets a non-numeric `exit` file (`gone`, `stopped`) count as failed is not caught. Of the two values, only `gone` can be the last session of a running run: `session stop` sets the run to `stopped` (`loop/bin/loop:3086`), `session start` needs a running run (`need_run`), and a new `work` run removes `$STATE/sessions` (`loop/bin/loop:3210`).
- Reproduce: in a copy of the repository, change `'' | 0 | *[!0-9]*) return 1 ;;` in `session_failed` to `'' | 0) return 1 ;;`, then `cargo test --locked -q --test cli loop_`: 101 passed, 0 failed.
- Expected: a test in which a role session ends as `gone` (its process is killed so that no `exit` code is written, and `session wait` prints `ended, the process is gone without an exit code`), and then `session start` of the same role in the same round is refused with `a session of ROLE in round NN of ID already exists; blt-loop does not start it again.` The mutant above then fails that test.

## Verified claims

- Gates, run by me in `/config/workspace/Billet-b57`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q`: lib 11 passed, cli 179 passed, exit 0.
- A failed role session starts again without manual cleanup (dev, lead, extra auditor 2): `tests/cli.rs` `loop_session_starts_a_failed_role_again` passes; I read its assertions (`Started: 01-dev `, `Started: 01-audit-2 `, and `s.ok` for the lead). Code: `session_start` refuses "already exists" only when `[ -z "$failed" ]` (`loop/bin/loop:2899`-`2901`).
- The role commands accept the restart: `role_audit` with an existing `audit-N.md` uses it (`state=existing`, `loop/bin/loop:1017`-`1021`); the lead reopens its report and decision; the dev preparation (`blt-loop dev ID`) runs again on a claimed issue (the dev restart in the test passes through it).
- A successful session still blocks: same test, refusals after exit code 0 for dev and audit-2. The contract audit, designer and architect exceptions stay: `repeat_allowed` is unchanged, `loop_session_starts_the_contract_auditor` passes.
- A running session still blocks, also after a failed one: same test, lead with `FAKE_ACT=sleep`, refusal `a session of lead in round 01 of B1 is already running.`; the running check comes first (`loop/bin/loop:2886`-`2891`).
- The report of a failed extra auditor stays: same test, the marker text stays after the restart; the template is rendered only when the report is missing (`loop/bin/loop:2902`-`2907`).
- `sessions.jsonl` keeps a line for each session: same test, two `dev` lines with exit `"1"` and `"0"` and different session ids; `record_session` appends (`>>`).
- `roles/supervisor.md` says when to restart (short error, once per role and round) and when to ask (second failure, other error, stopped, gone): read in the diff. Basic English: yes.
- `loop/README.md` describes the third exception, the kept report, `sessions.jsonl` and what still blocks: read in the diff.
- Mutants (in a copy of the repository in a temporary directory, tests `--test cli loop_`, copy removed):
  - `last_session` takes the first session, not the last (`tail` to `head`): caught by `loop_session_starts_a_failed_role_again`.
  - the template of `audit-N.md` is rendered also when the report exists: caught by the same test.
  - exit code 0 counts as failed: caught by 3 tests.
  - a non-numeric `exit` (`gone`, `stopped`) counts as failed: not caught, see lead-1.
- Points without mutants: `roles/supervisor.md` and `loop/README.md` are text (read); the running-session block is an existing check that this change only moved before the report check (read, and covered by the test).

## Not verified

- A session that wrote a question and then ended with a non-zero exit code: `session wait` reports the question first (`session_report`), so the supervisor answers and resumes it; a `session start` of that role would also be allowed and would start a new session next to the one with the open question. Not probed; a test that ends a session with a question and exit code 1 and then runs `session start` would show it. It is outside the contract cases.
