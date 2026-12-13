# Audit: B129, round 43 (2)

## Verdict

changes needed

## Code state

The worktree matches the handoff fingerprint: HEAD `fd0a9f0476ec2781a778c64b6adb77674b9d8c77`, diff `d582b391ebaa`, untracked `71c1030855af`. The diff hash is the same as round 42 (`d582b391ebaa`), so no tracked file changed. Only untracked golden files changed: `tests/golden/loop/receive/ci-gates/recipe.json` and `expected.json`, plus the new `tests/golden/loop/receive/ci-gates-timeout/`. Stage 12 stays uncommitted. No product or harness code changed.

## Findings

### 2-1 (P2) Done-when item 4: the three green billet-mac runs are not done

- Kind: rare system
- Where: navigator note 2026-12-13 11:04:35 UTC (`blt show B129`); logs `tmp/remote/billet-mac-20261213-113904.log`, `-115541.log`, `-120001.log`
- Problem: The round 42 decision (D1, Done-when 4) wants the navigator's full `cargo test --locked` runs on `billet-mac` on this handoff fingerprint to pass three times, and Windows to stay green. Windows is green. On `billet-mac`, run 1 was green (cli 467, golden 28); runs 2 and 3 were red in `loop_closer_conflict_handles_two_stops_in_one_rebase` (tests/cli.rs:16906, git "you have staged changes"), so the goldens did not run in those two. The same test fails on main 49c5ce0 (note 2026-12-13 08:02:28; issue B160). The D1 change is not the cause: it passes on Linux (my runs) and on mac run 1.
- Reproduce: run `cargo test --locked` three times on `billet-mac` on this fingerprint. Runs 2 and 3 stop in the flaky `loop_closer_conflict_handles_two_stops_in_one_rebase` before the goldens.
- Expected: three green runs, or the lead decides to take the ci-gates fix and record B160 as an unrelated pre-existing flake.

## Verified claims

- The ci-gates case has 12 calls now (was 13). Its 12 expected entries are 11 refusals plus the merge; the last entry still checks the merge and "Main: fast-forwarded to `<commit:pr_head>`" (`expected.json` line 101). The removed call (index 11, the timeout) and its 19 `gh` replies are now the new `receive/ci-gates-timeout` case (1 call, 19 `gh` stubs; expected = "ci for the head of pull request 7 did not finish in time.", status 2). Coverage is kept: 12 refusals plus one merge across the two cases (11 refusals and the merge in ci-gates, 1 refusal in ci-gates-timeout). I read the two recipes and the two expected files.
- The merge call (ci-gates call 11) sets loop.json to `{}` and is the last call. The timeout call is the only call of ci-gates-timeout. So no call whose 1.5.0 result depends on a short wall-clock limit shares `gh` replies with a later call. `grep -rln ci_wait_seconds tests/golden/loop/` shows no other receive case uses `ci_wait_seconds`.
- Slow host probe (Done-when 2). In a temp copy under `tmp/` (removed after), with only `usage/no-args`, `receive/ci-gates` and `receive/ci-gates-timeout`, and a slow `date` first on PATH (`sleep 0.6` then the real `date`), `cargo test --locked --quiet --test loop_golden loop_goldens` passed (1 passed; 442.56s). The "fails before the change" half is from round 42 lead-1; I checked the after state.
- Gates: `cargo fmt --check` exit 0; `git diff --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings` exit 0.
- `cargo test --locked --quiet`: 13 lib, 45 loop unit, 488 cli, 31 golden, all pass. `cargo +1.89 test --locked --quiet`: same, all pass.
- `cargo test --locked --quiet --test cli` with PATH = `/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin` (no `blt` or `blt-loop`): 488 passed.
- No mutants. The round changes only recorded golden cases (no product code), and the point it fixes (host-speed independence) is checked by the slow-date probe; the rules say points checked by a probe need no mutant.

## Not verified

- The byte-for-byte equality of the 12 remaining ci-gates entries with round 42's entries minus index 11: the golden folder is untracked, so there is no git history to diff against. The structure (11 refusals plus the merge; the timeout entry moved to ci-gates-timeout) is consistent with the claim, and the entries are recorded from 1.5.0 (`"source": "recorded"`), which the passing golden suite confirms.
- The "fails before the change" half of the slow-date probe was not re-run (it needs the round 42 recipe); round 42 lead-1 recorded it.
