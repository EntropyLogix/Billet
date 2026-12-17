# Handoff: B103, round 01

## Summary

Role sessions started by blt-loop now end with one line in English and no summary. Their documents do not change, and questions to the person stay in the person's language. Hand-started roles keep their old role text. Codex role sessions get `-c model_verbosity="low"` and `-c model_reasoning_summary="none"`.

## Changes

- `loop/roles/supervised-role.md` (new, untracked because the person did not ask for a commit): the end section for supervised roles.
- `loop/roles/supervised.md`: the supervised session prompt states the one-line English ending rule and that questions stay in the person's language.
- `src/loop/text.rs`, `src/loop/contract_role.rs`, `src/loop/review_role.rs`, `src/loop/close.rs`: `supervised_role_end` prints the new role section at the end of the role text (and after the closer steps) only when `BLT_LOOP_SUPERVISED=1`.
- `src/loop/session/process.rs`: a session agent gets `BLT_LOOP_SUPERVISED=1`; Codex start and resume commands get `-c model_verbosity="low"` and `-c model_reasoning_summary="none"`.
- `loop/README.md`: documents the supervised end rule and the Codex flags.
- Tests and prompt snapshots: supervised and hand-started role text, worker env, Codex command lines, and updated session snapshots.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Supervised role ends with one line in English and no summary; questions stay in the person's language | `tests/cli.rs:12165` `loop_supervised_role_text_ends_with_one_line`: supervised `blt-loop dev` ends with `## End of a supervised session` and the rule text; hand-started output has no such section. `tests/cli.rs:13646` `loop_sessions_run_the_agents`: the session prompt has the English one-line rule and the question-language rule (`tests/cli.rs:13715`, `tests/cli.rs:13721`). Prompt snapshots cover supervised role text in `design/lifecycle` calls 1, 3, 5, `audit/review-checkout` calls 1, 3, `dev/checkout` call 3, and `close/branch` call 3; `loop_prompts` passes. |
| Worker passes supervised state to the agent | `tests/cli.rs:13667`-`13675` `loop_sessions_run_the_agents`: `FAKE_ENV_LOG` records `BLT_LOOP_SUPERVISED=1` from the agent process. Code: `src/loop/session/process.rs:315`. |
| Hand-started roles work as now | `tests/cli.rs:12165` asserts the hand-started output has no supervised section. The hand-started role snapshots are unchanged except recipes; `loop_prompts` passes. |
| Role documents do not change | No role template or document rendering changed; all prompt snapshots except the new supervised role section match and `loop_prompts` passes. |
| Codex role sessions get the two flags in the command line | `src/loop/session/process.rs:168`-`171`; `tests/cli.rs:13909` and `tests/cli.rs:13937` assert both flags for start and resume. Snapshot recipes require the flags in `session/worker`, `session/launch-prompts`, and `session/git-failure-after-start`; `loop_prompts` passes. Installed `codex-cli 0.177.4` accepts them: `codex debug --config 'model_verbosity="low"' --config 'model_reasoning_summary="none"' models` exit 0. |
| Use the B98 report to compare output tokens before and after and write the result in the closing summary | Not verified here. The comparison needs a real supervised role run before and after B103. A real Codex role session failed to start in this container (`bwrap: No permissions to create a new namespace`; model at capacity). The closing summary must include the role Output comparison from `blt-loop report ID`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked` passed: 14 + 57 + 623 (622 passed, 1 ignored) + 23 tests; 716 passed, 1 ignored, 0 failed.
- `cargo +1.89 test --locked` passed: same counts.
- `codex debug --config 'model_verbosity="low"' --config 'model_reasoning_summary="none"' models` exit 0 (`codex-cli 0.177.4`).
- `blt-loop fingerprint` passed; it reports the new untracked work file `loop/roles/supervised-role.md`, included as `untracked 6e4b1089e8b9`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b103
Branch: b103-make-role-sessions-end-with-one-short-line
Fingerprint: HEAD 473ed1dc807b7183a028f6142441152c9b81c999 diff 083e4a37c9dc untracked 6e4b1089e8b9
