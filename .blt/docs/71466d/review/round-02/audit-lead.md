# Audit: B39, round 02 (lead)

## Verdict

changes needed

## Code state

WARNING: CHANGED since the handoff.
  handoff: HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff ac0898faee3a untracked 622f4c78e691
  now:     HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff ec84c4fd7446 untracked 622f4c78e691

The current tree was audited after this warning. The changed files include
`crew/roles/dev.md`, `crew/roles/lead.md`, `crew/README.md`, `crew/bin/crew`,
and `tests/cli.rs`. The fingerprint changed again while the audit ran, so the
tree was not stable. The later observed fingerprint was
`HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff 3ebd7ea70cfb untracked 622f4c78e691`.

## Findings

### lead-1 (P2) Rerun behavior has no regression assertion

- Where: `crew/bin/crew:732-735`, `tests/cli.rs:7361-7367`
- Problem: The contract requires a second audit to rewrite the report. The test only checks the existing-report label. A mutant that skips the render on an existing report passes `cargo test crew_review_loop -- --nocapture`.
- Reproduce: In a temporary copy, replace the render command at `crew/bin/crew:734` with `:` and run `cargo test crew_review_loop -- --nocapture`. The test passes. The unmutated implementation probe appended a sentinel, reran the audit, and confirmed the sentinel was removed.
- Expected: The test changes an existing report, reruns `blt-crew audit ID`, and asserts that the current template replaces the old content.

### lead-2 (P2) Required contract-audit checks are not protected by a test

- Where: `crew/roles/contract-audit.md:6-9`, `tests/cli.rs:7139-7156`
- Problem: The role prompt lists conflicts, missing references, unverifiable criteria, missing cases, ambiguous rules, and out-of-scope work. The test checks only the role heading. A mutant changing the `ambiguous rules` check to `missing rules` passes `cargo test crew_review_loop -- --nocapture`.
- Reproduce: In a temporary copy, make that prompt mutation and run `cargo test crew_review_loop -- --nocapture`. The test passes.
- Expected: A test asserts that the contract-auditor instructions retain every required check from contract point 2.

### lead-3 (P2) Report template fields are not protected by a test

- Where: `crew/templates/contract-audit.md:7-14`, `tests/cli.rs:7356-7360`
- Problem: The contract requires numbered findings with priority, location, problem, reproduction, and expected result. The test checks only the report heading. A mutant replacing the `- Expected:` field with `- Result:` passes `cargo test crew_review_loop -- --nocapture`.
- Reproduce: In a temporary copy, make that template mutation and run `cargo test crew_review_loop -- --nocapture`. The test passes.
- Expected: A test checks the generated template for the verdict choices, finding identifier and priority, and all required finding fields.

### lead-4 (P2) Architect and designer report handoff is not protected by a test

- Where: `crew/bin/crew:397-400`, `tests/cli.rs:7375-7385`
- Problem: The contract requires the architect and designer to see `contract-audit.md` under `Read:`. The current test checks the design and architecture paths after the audit, but not the contract-audit path. A mutant removing the `contract-audit.md` collection line passes `cargo test crew_review_loop -- --nocapture`.
- Reproduce: In a temporary copy, remove the collection line at `crew/bin/crew:400` and run `cargo test crew_review_loop -- --nocapture`. The test passes. The unmutated implementation probe confirmed that the designer output contains the report path.
- Expected: The test invokes the architect or designer after creating the report and asserts that its `Read:` list includes `contract-audit.md`.

### lead-5 (P1) Current tree fails the required format gate

- Where: `tests/cli.rs:9257-9261`, `cargo fmt -- --check`
- Problem: The current tree differs from rustfmt output. The round-02 handoff claims this gate passed, but the code changed after that handoff.
- Reproduce: Run `cargo fmt -- --check`. It exits 1 and reports the assertion formatting at `tests/cli.rs:9257`.
- Expected: `cargo fmt -- --check` exits 0 before the next handoff.

## Verified claims

- Contract point 1 is protected. Changing the proposal dispatch condition at `crew/bin/crew:1356` makes `crew_review_loop` fail.
- Contract point 5 is protected. Removing the proposal contract-audit status block at `crew/bin/crew:1258-1261` makes `crew_review_loop` fail.
- Contract point 6 flow coverage is protected. Removing the contract-audit row from `crew/README.md:16` makes `crew_review_loop` fail.
- The current tree passes `cargo test` with 112 integration tests and `cargo clippy -- -D warnings`.
- Before the later tree change, the handoff recorded all three gates as passing. On the current tree, `cargo test` and `cargo clippy -- -D warnings` pass, while `cargo fmt -- --check` fails at `tests/cli.rs:9257`.
- A temporary end-to-end probe confirmed that rerunning the audit rewrites the report and that the designer receives its path under `Read:`.

## Not verified

No additional auditor reports existed when `blt-crew status B39` was run.
