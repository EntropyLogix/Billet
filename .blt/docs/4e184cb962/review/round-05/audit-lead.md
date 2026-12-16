# Audit: B158, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff ef830366758b untracked 625a4276ad74`.
Probes ran in new temporary directories. `git status` showed no probe changes.

## Findings

### lead-1 (P1) Accept saves a round when Git cannot read an LF path

- Kind: forced failure
- Where: `src/loop/fingerprint.rs:149-175`, `src/loop/accept.rs:394-400,422-449`.
- Problem: Round 02 D4 says to check the full Git path and stop on real Git errors. When a name has LF, `accept` checks only the old name parts and ignores their errors. With no saved tree there is no later read of the full path. `accept --no-audit` saves an accepted round and tells the person to close it. `close` then exits 2 because it cannot add the file.
- Reproduce: As a non-root user, start with an accepted round 01 in a linked worktree and do not run `close` yet. Add an untracked file named `space`, LF, `name`, and set its mode to `000`. `git hash-object --` on the full path exits 128 with `Permission denied`. Run `blt-loop accept B1 --reason fixture --no-audit`: it exits 0 and writes round 02 and a note. `blt-loop close B1` exits 2 with `Permission denied`. In the same test with the name `plain`, `accept` exits 2, gives `Next:`, and leaves the registry as it was.
- Expected: A real read error on the full path stops `accept` with exit 2 and `Next:` before it writes a round, decision or note. Keep the old public fingerprint stdout and exit code.

## Verified claims

- Round 04 D1: A probe with a readable file named `space`, LF, `name` used the local binary without `accept` and the round 05 binary. Both returned exit 0 and the same stdout. The round 05 binary gave one warning for the full name. `accept` refused the unchanged old handoff without a registry change; `close` opened step 1 of 4. The next handoff listed an added LF path, a removed LF path and a changed file, and kept the public fingerprint. See also `tests/cli.rs:41894-41971`. The read failure is a separate case; see `lead-1`.
- A refusals: `tests/cli.rs:41114-41355,42239-42293,42392-42417,42450-42508` check exit 2, `Next:` and no change for the named refusals and a Git diff failure. The first test compares `Next:` with `status` for both accepted verdicts, as `lead-8` requires.
- A first and later rounds: `tests/cli.rs:41358-41476,41672-41807` check decisions, notes, review status, report, name lists with and without a saved tree, and close after a partial commit and symlink removal, with and without a lead decision.
- A prior notes: `tests/cli.rs:41480-41550` checks that the new handoff links to old proof and keeps open notes open. The lead prompt lists the note IDs and asks for a check of the old proof.
- Help and roles: The usage, flow, skill and README name `accept`. `tests/loop_prompts/prompts.rs:389-401` and the changed snapshots check role text and close next steps.
- B warnings: `tests/cli.rs:42124-42207,42421-42446` check the clean and ignored cases, a file and a symlink, the ten-line limit, escaped paths, exit code and unchanged stdout. `src/loop/fingerprint.rs:132-142` asks Git for the non-ignored paths. The Git operation, index and tree checks use Git commands.
- Mutants: None. The probes cover the new LF behavior and its read failure. Text needs no mutant. The other behavior tests are from earlier rounds.
- Gates: `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --locked -q --all-targets -- -D warnings`, `cargo test --locked -q` and `cargo +1.89 test --locked -q` passed. Each test run had 593 passed and one ignored.

## Not verified

No macOS or Windows run. The probes used Linux and Git 2.43.0.
