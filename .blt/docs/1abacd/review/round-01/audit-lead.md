# Audit: B103, round 01 (lead)

## Verdict

changes needed (one P3)

## Code state

Code matches the handoff (HEAD 473ed1d, diff 083e4a37c9dc, untracked 6e4b1089e8b9). No other auditor reports. Contract notes: none in the handoff and none required.

## Findings

### lead-1 (P3) Supervised prompt contradicts itself on the last message

- Kind: normal use
- Where: `loop/roles/supervised.md:14-17`
- Problem: the new bullet says the last message is one line in English with no summary. The next bullet, unchanged, says `"Tell the person" means: write it in your last message.` Role texts use "tell the person" for results (for example the lead: "Tell the person which reports you used"). A role can read this as a reason to write a long last message.
- Reproduce: read `loop/roles/supervised.md`.
- Expected: one meaning. The "tell the person" bullet must not ask for a long last message (for example: write it in the one line, or in a file under `questions/` when it needs an answer).

## Verified claims

- Supervised role text ends with the section; hand-started has none: `cargo test --test cli loop_supervised` passed; read assertion at `tests/cli.rs:12165`. Mutant: `supervised_role_end` condition replaced by `if true` (copy in tmp): test failed. Caught.
- `BLT_LOOP_SUPERVISED=1` reaches the agent: `loop_sessions_run_the_agents` passed (3 tests in filter `loop_sessions_run`); assertion `tests/cli.rs` env log equals `1`. `launch_captured` (probe) passes `false`, so probes get no env. Read `src/loop/session/process.rs`. No mutant: the test asserts the exact value, and a dropped env would fail it.
- Codex flags in start and resume: assertions at `tests/cli.rs:13905` and `:13934`; read `process.rs:168-171`. No mutant: exact argument-list equality tests.
- Role coverage: dev, audit (lead, extra, contract), design/arch, close print the section (read diff of `review_role.rs`, `contract_role.rs`, `close.rs`). Prompt snapshots: `cargo test --test loop_prompts` 23 passed.
- Gates: handoff gives fmt, clippy, full tests; I ran only the tests named above (all pass).
- First-round cases: files missing/unreadable (not used: the new file is embedded at build time by `include_str!`; build passed). Failing mid-change, parallel work, submodules, other OS, case-insensitive file system, rerun (not used: the change is a printed text and an env var, no file or git state is written). Env var inherited by agent child processes of a supervised session: expected, same intent.
- Points about text and documents (README, role text): no mutants needed.
- B98 comparison of output tokens: the contract wants it in the closing summary; the handoff says it is not done here. This belongs to the closer; not a finding.

## Not verified

- Real Codex/Claude session ending with one line: the handoff reports no real run (container sandbox failure). A real run of `blt-loop work` on a small issue would confirm it.
