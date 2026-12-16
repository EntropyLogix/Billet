# Audit: B172, round 03 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B172` and `blt-loop status B172`: `Code: matches the handoff (HEAD ff328a999ebca7c431507fa80d17c232eea8d1e9 diff d7a53c7b095a untracked dc772f3be472)`. `blt-loop fingerprint` in `/config/workspace/Billet-b172` after all checks gives the same value. All work is not committed (`git status --short`: 12 changed files and new `src/loop/cruise.rs`); the closer commits it.

## Findings

None.

## Verified claims

Previous decision (round 02):

- D1 (P2) Closer work is done only after `close ID --finish`: done. Read `src/loop/cruise.rs:162-165` (`role_done`, `Role::Closer` needs `closed` and no pending finish), `src/loop/status.rs:692-706` (`NextStep::Finish` when a closed issue's next step starts with `close ID --finish`), `src/loop/cruise.rs:1095` (`Close | Finish` run the closer), `src/loop/session.rs:539-543` (close role allowed on a closed issue only with finish pending). Tests read and run: `tests/cli.rs:12804` (closer without finish: `not done`, `Log:`, `Next:`, no step for the next ID, `status` gives `close ID --finish`), `tests/cli.rs:12844` (run again runs the closer, then the next ID), `tests/cli.rs:12888` (limit, then next closer agent), `tests/cli.rs:12597` (closed ID with nothing left is still skipped).
- D2 (P3) Agent prose with limit words is not a limit message: done. Read `src/loop/cruise.rs:643-656` (`plain_limit_line` takes only an empty, digit or continuation-hint tail). Test `src/loop/cruise.rs:1215` asserts the decision's line is `false`; `usage_limit_matches_real_agent_limit_messages` still passes.
- D3 (P3) Non-error JSON event: done. Test `src/loop/cruise.rs:1235` asserts `false` for `message` and `result`.

Gates (run by me in the worktree, default `TMPDIR`):

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0 (14 + 0 + 53 + 589 + 23 + 0 passed; 1 ignored).
- `cargo test --locked --quiet --test cli loop_cruise_`: 13 passed. `cargo test --locked --quiet --bin blt-loop usage_limit_`: 4 passed.

Mutants (copy of the worktree in the project's `tmp/`, deleted after):

| Point | Mutant | Tests run | Result |
| --- | --- | --- | --- |
| D1 | `Role::Closer` done when status is `closed` (round 02 code) | `--test cli loop_cruise_` | killed (3 failed) |
| D1 | close role check refuses a closed issue with finish pending | `--test cli loop_cruise_` | killed (2 failed) |
| D1 | `next_step_kind` gives `Closed` in place of `Finish` | `--test cli loop_cruise_` | killed (3 failed) |
| D2 | `plain_limit_line` true for any tail | `--bin blt-loop usage_limit_` | killed (1 failed) |
| D3 | `classify_json_event`: `Some(_) => true` | `--bin blt-loop usage_limit_` | killed (1 failed) |

No mutants for other points: they were checked in rounds 01 and 02 and did not change in this round's handoff.

Probes (in the copy, deleted after):

- Closer role on a closed issue with finish left: a cruise run with `CRUISE_SKIP_FINISH=closer:claude`, then `blt-loop close B1` prints the closer role with `Issue: B1 (closed)` and `Start: step 4 of 4 (the steps before it are done)`, so a real closer agent can finish.
- Limit lines (`usage_limit_bytes`): `true` for `You've hit your limit · resets 3pm (Europe/Warsaw)`, `Claude usage limit reached. Your limit will reset at 3pm.`, `Claude AI usage limit reached|1765900000`, `Rate limited.`, `Too many requests`, `Credit balance is too low`, `Usage limit reached - see https://x`; `false` for prose `Quota exceeded so I added a retry and finished the work.` and `Rate limit exceeded errors are now retried in the client.`

Contract notes: the handoff gives `None`; the audit header names no `Contract notes:` IDs.

## Not verified

- Plain lines `You've hit your usage limit for today.`, `You've hit your usage limit. Upgrade to Pro (...) or try again in 2 hours.`, `5-hour limit reached ∙ resets 3am` and `Weekly limit reached · resets Oct 9 at 10am` give `false` (probe). The first two matched in round 02; the last two did not match in round 02 either. `codex` and `agy` run with JSON output (`src/loop/session/process.rs:152-156`, `:210`), and the JSON path still matches these texts, so only a plain `claude -p` line matters. To confirm a problem: a real `claude -p` log that ends with one of these lines.
