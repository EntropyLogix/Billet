# Audit: B158, round 08 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff db2986f8b1a0 untracked 625a4276ad74`. Round 06 records the same fingerprint. I read the diff from the merge base and the new files. The probes ran in new temporary directories. `git status --short` showed no probe changes in the issue worktree.

## Findings

### lead-1 (P1) A Git tag or branch can block accept

- Kind: normal use
- Where: `src/loop/accept.rs:250-266`.
- Problem: `git rev-parse --verify -q` resolves an ordinary tag or branch named `MERGE_HEAD`, `REBASE_HEAD` or `CHERRY_PICK_HEAD`. `accept` takes this for a Git operation, exits 2 and tells the person to finish or stop an operation that is not running.
- Reproduce: In a repository with an accepted round, edit a tracked file. With no Git operation running, run `git tag MERGE_HEAD`, then `blt-loop accept B1 --reason "Confirm new change" --no-audit`. It exits 2, says a merge is in progress and writes no new round. I got the matching false refusal with `git tag REBASE_HEAD` and `git tag CHERRY_PICK_HEAD`, one at a time, and with `git branch MERGE_HEAD`. With none of these refs present, the same `accept` command saved round 02.
- Expected: Ordinary tags and branches do not block acceptance. A real merge, rebase or cherry-pick still gives exit 2 and `Next:` and makes no file change.

## Verified claims

- Round 06 D1: `blt show B121` records the nested repository case in the note of 2026-12-16 07:37:18 UTC. The round 06 decision says to leave its code unchanged in B158. I treated it as outside this round. The symlink target case stays in B169, as recorded in B158 and `blt show B169`.
- A refusals and `lead-8`: `tests/cli.rs:41114-41355,42239-42293,42392-42417,42450-42569` check exit 2, `Next:` and no change, including the running audit, missing handoff, missing decision without `--no-audit` and equal fingerprints. The equal-fingerprint test checks the exact `status` next step for both accepted verdicts. A probe also checked a real octopus merge and a resolved multi-commit cherry-pick with a pick still pending. Both gave exit 2. Only the matching-ref case failed.
- A decisions and close: `tests/cli.rs:41358-41476,41672-41807,42337-42389` check the decision, notes, `review` status, report, fallback with no saved tree, A/M/D list, both close paths after a partial commit and symlink removal, and close after main has fast-forwarded. In a main checkout probe, the closer first refused a follow-up edit after a commit. `accept --no-audit` made round 02. After committing the new file content as `close` asked, `close --finish` closed the issue and main had the new content.
- A prior proof and Git rule: `tests/cli.rs:41480-41550` checks the link to earlier evidence and keeps open notes. The Git path list and hash in `src/loop/fingerprint.rs:132-182` and the state and tree checks use Git commands, not reads of Git files. `tests/cli.rs:41894-41971,42516-42569` check the old LF fingerprint, the whole name in the list, and refusal when Git cannot hash the full path.
- B warnings: `tests/cli.rs:42124-42207,42421-42446` check a clean worktree, ignored files, a file, a symlink, escaped names, the limit and the same stdout and exit code. The developer prompt says to remove or exclude links and folders made for tools.
- Use and prompts: `loop/SKILL.md`, `loop/README.md` and `src/loop/text.rs` name `accept`. `tests/loop_prompts/prompts.rs:389-401` and the snapshots check the role texts, flow and closer steps. The closer tells the person to run `accept` or `blt rework`; the role runs neither.
- Recovery: `tests/cli.rs:42624-42816` checks an interrupted or failed save, retry, and refusal without recovering another issue.
- Mutants: None in round 08. The code and tests did not change from round 06. The new finding has a Git probe. Text needs no mutant.
- Gates: `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --locked -q --all-targets -- -D warnings`, `cargo test --locked -q` and `cargo +1.89 test --locked -q` passed. Each suite had 594 passed and one ignored.

## Not verified

No macOS or Windows run. The probes used Linux and Git 2.43.0.
