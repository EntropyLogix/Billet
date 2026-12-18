# Audit: B198, round 03 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `9ccdec9f0c70ed4102374ec325cc59e4d33539dc`, diff `c83a7299f350`, untracked `e69de29bb2d1`. No other auditor report was listed.

## Findings

### lead-1 (P2) The peak rule names the wrong wait when an agent is busy

- Kind: normal use
- Where: `loop/roles/config.md:64-69`, `loop/roles/navigator.md:184-190`, `loop/README.md:786-793`.
- Problem: All three texts say to wait for a peak to end if no entry can start now and an entry could start after its peak. If an entry outside peak hours has no free session, cruise waits for that agent instead.
- Reproduce: In a scratch repository, give `dev` the list `claude`, `codex`, set `sessions` to `{"claude":1}`, and give Codex a Monday peak of `01:00-04:00` UTC. Run `blt-loop navigate cruise B1 B2 --parallel 2` at Monday `01:30` UTC with both issues ready for `dev` and keep B1's Claude session open. B2 prints `waits for agent claude`, not `waits until`. `src/loop/engine/driver.rs:1566-1571` checks for a busy agent before a peak wait.
- Expected: When no entry can start, say that a busy agent outside peak hours takes priority over a peak wait. Keep the free-place and `no agent left` rules. Change no code that picks agents.

### lead-2 (P2) The navigator says cruise starts an engine for each issue

- Kind: normal use
- Where: `loop/roles/navigator.md:152-154`.
- Problem: The role says one engine runs for each issue. All issues in the cruise run share one engine. `src/loop/text.rs:76-81` describes one engine.
- Reproduce: In the same scratch run, check the state directory. It has one `cruise/driver.pid` for both B1 and B2. The PID has arguments `_engine cruise` with no issue ID. `src/loop/engine.rs:1175-1182` starts that shared engine.
- Expected: Say one background engine runs all issues in the cruise run. Keep the rule for how many issues can run at once.

## Verified claims

- Round 02 D1 is done. `loop/SKILL.md:58-73` keeps the rule for progress lines, makes `Verdict:` and `Next:` conditional, and tells the agent to show the list as printed. `loop_receive_invoke_and_install` checks the skill commands at `tests/cli.rs:47407-47418`; `loop_receive_lists_open_fork_pull_requests` checks exit 0, empty stderr and two rows at `tests/cli.rs:47504-47510`. Both passed.
- Round 02 D2 is partly done. The three texts give the same rule, say a start still needs a free place, and name `no agent left` once each. The named tests for waiting after a usage limit, waiting for a free place after peak, and stopping when all entries hit a limit passed. They check the wait line at `tests/cli.rs:14879` and below, the blocked start at `15289-15300`, and the stop at `15704`. The `--allow-peak` test passed too. The busy-agent case still needs lead-1.
- Round 02 D3 is done. `loop/roles/navigator.md:41-48` uses `load N` only after save gives a number. On a refusal it uses the open thread. `src/loop/navigate/save.rs:2129-2146` keeps the refusal reason and `Next:` step. All seven `loop_navigator_save` tests passed, including the refusal and empty list checks at `tests/cli.rs:51978-51992`.
- The three handoffs list the changed texts. The branch diff has no changes to `loop/templates` or `src/instructions.rs`; both also match v1.5.2. The source diff changes prompt and output text; the gate step result changes in both the place that sets it and the place that checks it. The test diff changes expected text only. A JSON check found only `stdout` changes in the ten snapshots.
- The README development gates passed: `cargo fmt --all -- --check`, `cargo clippy --offline --quiet --locked --all-targets -- -D warnings`, `cargo test --offline --quiet --locked`, and `cargo +1.89 test --offline --quiet --locked`. Both full runs had 801 CLI tests pass, 1 ignored, and 23 prompt tests pass. `git diff --check` passed.
- No mutants: the round changes text and snapshot text only. The scratch probe covered the two findings and left the worktree as it was.

## Not verified

- The handoffs do not show a full list of the texts read for the sweep. Round 02 says it skipped Rust strings of one to three words. The branch diff and the texts named above do not prove every changed text since v1.5.2 was read.
