# Audit: B158, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff db2986f8b1a0 untracked 625a4276ad74`.
I read the diff from the merge base and the new files. The probes and
mutant ran in new temporary directories. `git status --short` showed no
probe changes in the issue worktree.

## Findings

### lead-1 (P1) Accept refuses an untracked nested Git repository

- Kind: normal use
- Where: `src/loop/fingerprint.rs:132-182`, `src/loop/accept.rs:394-400`.
- Problem: Git lists a nested repository as `nested/`. The public fingerprint counts and warns about it. The checked fingerprint tries to hash it as a file. Git refuses to hash a directory, so `accept` stops before it can list a change that Git can add as a gitlink. The next step asks the person to retry, but a retry does not help.
- Reproduce: Start with an accepted linked worktree and run `close` once to save its `Change tree`. In the worktree, run `git init -b main nested` and `git -C nested commit --allow-empty -m Start`. Leave `nested` untracked. `git ls-files -z --others --exclude-standard` lists `nested/`. `blt-loop fingerprint` exits 0 and warns about `nested/`. `blt-loop accept B1 --reason "add nested repository"` exits 2 and says Git could not compute the fingerprint. `git add nested` stages a `160000` gitlink. Running `accept` after that succeeds and lists `A nested`.
- Expected: Accept the untracked nested repository with a commit, without first staging it. When there is a saved tree, list it once as `A nested`. Keep the public fingerprint the same and still refuse real Git read errors.

## Verified claims

- Round 05 D1: In a linked worktree with no saved tree, a real untracked path with LF and mode `000` made `git hash-object` exit 128 with `Permission denied`. `accept --no-audit` exited 2, printed `Next:` and left the registry unchanged. The public command exited 0 with one warning. Restoring read access let `accept` save round 02 with the same public fingerprint. `tests/cli.rs:41894-41971,42516-42569` also check an old handoff, close, the whole path in the change list and the forced read error.
- A refusals: `tests/cli.rs:41114-41355,42239-42293,42392-42417,42450-42508` check exit 2, `Next:` and no change for the required refusals. The first test matches `status` for both accepted verdicts. `close` still requires `accepted`.
- A acceptance and close: `tests/cli.rs:41358-41476,41672-41807` check the decision, note, review status, report, lists with and without a saved tree, and close after a partial commit and symlink removal, with and without a lead decision. The probe found the missing nested repository case in `lead-1`.
- A prior proof: `tests/cli.rs:41480-41550` checks the link to prior proof, keeps open notes and checks the lead prompt. The handoff records both contract notes. The path list, hash, operation and tree checks call Git and do not read Git files.
- A and B text: `blt-loop flow`, usage, `loop/SKILL.md`, `loop/README.md` and the role texts name the command and keep it for people. `tests/loop_prompts/prompts.rs:389-401` and the snapshots check the prompts and close next steps.
- B warnings: `tests/cli.rs:42124-42207,42421-42446` check clean and ignored paths, a file, a symlink, escaped names, the ten-line limit, stdout and exit code.
- Mutant: Ignore a failed full LF hash with no stdout. `loop_accept_refuses_when_git_cannot_hash_full_lf_path` caught it: exit 0 instead of 2. The real LF error and the nested repository are also covered by probes. The other behavior tests did not change in round 06. Text needs no mutant.
- Gates: `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --locked -q --all-targets -- -D warnings`, `cargo test --locked -q` and `cargo +1.89 test --locked -q` passed. Both test runs had 594 passed and one ignored.

## Not verified

No macOS or Windows run. The probes used Linux and Git 2.43.0. The
symlink target point stays in B169.
