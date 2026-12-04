# Archive: B77

## Work

- `packaging/release.sh`: when a waited run (`ci.yml`, trial and tag runs of `release.yml`) fails, the script reads its failed jobs. If every failed job ran no step (no runner), it prints them, runs `gh run rerun ID --failed`, waits until the run is no longer `completed`, and watches again; at most 3 reruns, then it stops with the run ID and the rerun command. If a job failed in a step, it stops with no rerun.
- `ask`: stops with `no terminal to confirm` when `/dev/tty` does not open; drops input typed before the question, then reads the answer from `/dev/tty`.
- Seal step: checks `git status --porcelain` just before `blt release` and stops with the changed files.
- README.md, Releases: the checks; with no runner on the tag run, rerun the failed jobs and do not delete the tag, then run `gh release view` and `blt-loop archive ID...`, not the script again; delete the tag only when the code failed.
- `tests/cli.rs`: fake `gh` and 7 Linux tests that run the script in a pseudo-terminal, including a test that the script waits for the rerun to start.

## Decisions

- Round 01: fix lead-1 (no test for the wait after `gh run rerun`) and lead-2 (README did not say how to finish after a manual rerun of the tag run) in rework; contract not changed.

## Rejected points

None.

## Commits

bdfc431 Make the release script rerun no-runner jobs and read y from the terminal

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/82baa6/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/82baa6/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/82baa6/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/82baa6/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/82baa6/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/82baa6/review/round-02/handoff.md'
