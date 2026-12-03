# Decision: B69, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test the refusal when the tag exists only on `origin`

- Change: a test shows that `packaging/release.sh VERSION` stops with `release: tag vVERSION exists on origin`, exit 1, when the tag is not here but is on `origin`. `origin` is a bare repository on a local path; a `gh` stub passes `gh auth status`; no network. The only stub call is `gh auth status`. In the handoff, the Evidence row "tag exists" no longer says this case needs the network. Source: 2-1. Done when says tests show the refusal when "the tag exists", and step 1 says "here or on `origin`".
- Where: `tests/cli.rs`, `release_script_refuses_before_network` or a new test; `packaging/release.sh:66-68`; handoff of round 02.
- Done when: the test passes; mutant M12 (the `git ls-remote` condition replaced with `false`) makes it fail.

### D2 (P3) Test the refusal when `main` is behind `origin/main`

- Change: with the same local-path `origin` as D1, one commit ahead of `main`, a test shows `release: main is behind origin/main`, exit 1, and no stub call other than `gh auth status`. Source: lead-1, note in 2-1.
- Where: `tests/cli.rs`, same test as D1; `packaging/release.sh:65`.
- Done when: the test passes; mutant M13 (the behind condition replaced with `true ||`) makes it fail.

### D3 (P3) Assert the trial-run check for `main` in `release.yml`

- Change: keep the step "Check that a trial run is on main" (Disputed 2) and make `release_workflow_trial_run_publishes_nothing` assert it: the step runs only when `github.ref_type != 'tag'` and fails when `GITHUB_REF` is not `refs/heads/main`. Source: 2-2.
- Where: `tests/cli.rs:17715-17736`; `.github/workflows/release.yml:19-26`.
- Done when: the test passes; mutant M11 (`[ "$GITHUB_REF" = refs/heads/main ] ||` replaced with `true ||`) makes it fail.

## Rejected points

| Point | Reason |
| --- | --- |
| Disputed 1: README says "If the run of the tag fails before `gh release create`, nothing is published" | No change. The Homebrew step runs after `gh release create`, so the contract words "nothing is published" hold only for a failure before it. The README text is right and gives the advice the contract asks for. The contract text is not changed. |
| Disputed 2: trial run fails off `main` | No change to the step: it makes "on `main`" true and publishes nothing. Its test is D3. |
| Empty `Next: blt-loop archive` when the release has no issues | No change: the 1.4.0 release has issues; the contract says nothing on this case. |
| Seal commit and local tag stay after `n` at step 6 | No change: the contract says "Ask, then push" and nothing more; not run, see audit-lead "Not verified". |

## Decided by the person

Nothing. No contract point is changed. The person did not answer in this session (supervised session, no one reads it); the lead decided the disputed points without a contract change.

## Sources

- `.blt/docs/5b3a08/review/round-01/handoff.md`
- `.blt/docs/5b3a08/review/round-01/audit-2.md`: 2-1 accepted (D1, raised to P2: Done when asks for this test), 2-2 accepted (D3).
- `.blt/docs/5b3a08/review/round-01/audit-lead.md`: lead-1 accepted (D2).
