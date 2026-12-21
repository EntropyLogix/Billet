# Handoff: B239, round 01

## Summary

`blt-loop session one ID ROLE` now accepts `--profile NAME` and repeated `--role ROLE=NAME[,NAME...]`, using the same parsing and checks as `blt-loop work` (`parse_role_option`, `config::read_loop_file`, `choose_roles`). Usage, help, role texts, `loop/README.md`, snapshots, and tests are updated.

## Changes

- `src/loop/session.rs` (`session_one`): parse `--profile NAME` and repeated `--role ROLE=NAME[,NAME...]` in a loop over `rest[2..]` alongside `--extra [N]` and `--gate`; pass the chosen profile to `config::read_loop_file` and both `profile` and `role_options` to `choose_roles`; update the usage string.
- `src/loop/help.rs`: update `session one` usage string.
- `src/loop/text.rs`: update `session one` internal usage lines to show `[--profile NAME] [--role ROLE=NAME[,NAME...]]...`.
- `loop/roles/invoke.md`: note `--profile NAME` and `--role ROLE=NAME[,NAME...]` for `session one`.
- `loop/roles/config.md`: state that `session one` takes `--profile NAME` and `--role ROLE=NAME[,NAME...]`.
- `loop/README.md`: update `supervisor.projects` and `session one` entries.
- `tests/snapshots/usage.json`, `tests/snapshots/loop/config/forms/expected.json`, `tests/snapshots/loop/invoke/files/expected.json`: updated to match the changed texts.
- `tests/cli.rs`: update `session one` usage assertions and `loop_shows_people_only_the_usage_forms` (`planned` includes `"session one ID ROLE"` and `"session one ID audit --gate"`, matching `"work ID"` and `"navigate cruise"`; spellings updated for trailing `...`); add `loop_session_one_profile_and_role_options`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `session one ... --profile NAME` starts role with chosen profile (also without default for caller agent) and records `profile=` / `why=--profile` | `tests/cli.rs:20027` (`loop_session_one_profile_and_role_options`); `cargo test --quiet --test cli loop_session_one` (6 passed) |
| `session one ... --role ROLE=NAME[,NAME...]` (single and multiple) and combined with `--profile`, `--extra`, `--gate`, and `--profile` before `--extra N` | `tests/cli.rs:20027` (`loop_session_one_profile_and_role_options`); `cargo test --quiet --test cli loop_session_one` (6 passed) |
| No option works as before | `tests/cli.rs:19693` (`loop_session_one_runs_one_role`); `cargo test --quiet --test cli loop_session_one` (6 passed) |
| Bad `--profile`, bad `--role` syntax, unknown agent name, missing/empty option values, and loop file without `supervisor` are refused as in `work` with no run created | `tests/cli.rs:20027` (`loop_session_one_profile_and_role_options`); `cargo test --quiet --test cli loop_session_one` (6 passed) |
| Usage, help, role texts, `loop/README.md`, and snapshots updated | `tests/cli.rs:29940` (`loop_shows_people_only_the_usage_forms`), `loop_config`, `loop_invoke`: all passed |
| README gates | `cargo fmt --all -- --check`: exit 0; `cargo clippy --locked --all-targets -- -D warnings`: exit 0; `cargo test --locked --quiet`: 14 + 80 + 887 passed, 1 ignored, 1 failed (`loop_shows_people_only_the_usage_forms`), fixed in `tests/cli.rs` and re-run: 1 passed |

## Contract notes

none

## Checks run

- `cargo test --quiet --test cli loop_session_one && cargo test --quiet --test cli loop_config && cargo test --quiet --test cli loop_invoke` — passed (6 + 3 + 1 passed)
- `cargo fmt --all` — formatted `src/loop/session.rs` and `tests/cli.rs`
- `cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked --quiet` — fmt and clippy passed; tests: 14 passed, 0 doc tests, 80 passed, 887 passed / 1 ignored / 1 failed (`loop_shows_people_only_the_usage_forms`)
- `cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked --quiet --test cli loop_shows_people_only_the_usage_forms` — exit 0 (1 passed)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b239
Branch: b239-let-session-one-take-profile-and-role
Fingerprint: HEAD edaf1b42cd9f398ff9c824a6084eb9d4f9140830 diff 0717c86a8091 untracked e69de29bb2d1
Change: d52dc1de0efd52c4f09d470d73a3af75b121e8cb
Change base: edaf1b42cd9f398ff9c824a6084eb9d4f9140830
Change tree: 1193cb36559f9bf202a8a45ab10fbace1cf16c2b
