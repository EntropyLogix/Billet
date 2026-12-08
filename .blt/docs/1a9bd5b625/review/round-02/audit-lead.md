# Audit: B131, round 02 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `737c947012bf4ca65037064010bdabe434bd6231`,
diff `7c444135aec3`, untracked `e69de29bb2d1`. I read the diff from that
merge base. There are no contract note IDs.

## Findings

### lead-1 (P2) The same PR gets a new renumber and audit

- Where: `loop/bin/loop:5047-5067,6042-6049,6074-6080`.
- Problem: Each run makes a new renumber with the current time before
  checking for an accepted decision. It changes the candidate and patch
  even when the person, author, and base changed nothing.
- Reproduce: In the local fork test setup, make a PR for new issue B5,
  then add B5 on main so receive must give the PR issue B6. Run
  `receive 7 --audit-only` and accept the issue text. Wait two seconds
  without changing main, the fork, or the contract. Run `receive 7`
  with green CI. The probe saw two different candidate SHAs, with
  only `updated_at` and the `B5 -> B6` history time changed in the issue
  file. It started three more audit sessions.
- Expected: Use the already accepted candidate for the same base,
  incoming head, and contract. Print the earlier acceptance and keep
  the safety checks on the candidate that will be pushed.

### lead-2 (P2) A push by `--no-audit` hides an earlier acceptance

- Where: `loop/bin/loop:5320-5329,6065-6068,6139-6148`.
- Problem: Receive only records its own new head when the same run
  uses or gets an acceptance. The next run treats a head pushed by
  `--no-audit` as a new author head, even if the contract and patch
  match a local accepted decision from before the push.
- Reproduce: Audit a PR with `receive 7 --audit-only`. Advance main
  in a file outside the PR and run `receive 7 --no-audit` with failing
  CI for the rebased head. It pushes, then stops. The probe checked
  that `git patch-id --verbatim` was the same before and after the
  clean rebase. Make CI green and run `receive 7`. It starts three
  more audit sessions although the author did not push.
- Expected: Keep proof of the head pushed by receive in either mode.
  Reuse a matching prior acceptance, but do not count `--no-audit`
  as one. A new author head, contract, or patch still needs an audit.

## Verified claims

- All handoff checks passed: `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check`,
  `cargo test --quiet --locked --test cli loop_receive_` (17 tests),
  `cargo test --quiet --locked --lib --test cli` (13 lib and 331 CLI
  tests in a separate build directory), `cargo +1.89 test --quiet
  --locked` (13 lib and 331 CLI tests), and `cargo clippy --quiet
  --locked --all-targets -- -D warnings`.
- D1 and D3: `tests/cli.rs:28458-28464,28550-28571,28588-28665`
  check the later title edit, both original and rebased SHAs,
  a fresh audit for the author head, and one receive renumber.
  They also check the author commits, name, files, and issue history.
  Mutants that kept the old renumber, removed the patch match for
  the rebased renumber, or put back the old title all failed.
- D2: `tests/cli.rs:28797-28862` checks invalid values and a
  900-second wait for `900`, `900.0`, and `9e2` on jq 1.7, with
  1800 as the default. No mutant: loop file and output checks.
- D4: `tests/cli.rs:28265-28306` checks both audit verdicts,
  reuse, and no push, approval, merge or comment when the workflow
  stop applies. No verdict mutant: this is an output check.
- D5: `tests/cli.rs:28738-28766` checks a missing blocker with
  green CI and no audit session or GitHub change. A mutant that
  took out `blt check` for `--no-audit` failed at `28752`.
- `tests/cli.rs:28192-28231,28422-28453` check the audit-only
  verdict, findings, no GitHub change, and reuse for the same SHAs
  and patch after a clean rebase and a push by receive. Mutants
  removing the audit-only exit, reuse, or the equal-patch path
  each failed.
- `tests/cli.rs:28353-28370,28503-28505` check a new audit for a
  new author head, contract, or patch. Mutants that skipped each
  check failed. `tests/cli.rs:26804-26830` and the two paths in
  `loop/bin/loop:4194-4207,5304-5329` show that a report in the
  PR does not count. No mutant for that point: the old test and
  the source of the local record both check it.
- `tests/cli.rs:28692-28737` checks a green merge with no audit
  sessions, the skip line in the output and record, and the stops
  on red CI, a protected file, and a workflow change. Mutants that
  removed the no-audit path or the protected file or workflow stop
  failed at `28692`, `28726`, and `28735`. Making red CI count
  as green failed: PR 8 merged instead of returning a refusal.
  `loop/SKILL.md:55-60` limits the flag to the person's request.
  No mutant for the skill text.
- `tests/cli.rs:26791,28160` check the exact main SHA and the
  reason when main is dirty. No mutant: output checks.
- Both new findings came from local fork probes in a temporary
  copy with no change to the worktree. No mutants for these points:
  the probes already failed on the round 02 code.

## Not verified

- No live PR was used. GitHub checks and actions used the local stub.
