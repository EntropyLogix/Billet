# Audit: B177, round 01 (lead)

## Verdict

accepted with notes: 1 finding (P3).

## Code state

Code matches the handoff (HEAD 90679978, diff c2ea85d68c37). The branch starts at an older main (9067997); main has moved on (release 1.5.2), so a rebase is needed before merge. Not a code finding.

## Findings

### lead-1 (P3) Unreadable file shows as missing heading

- Kind: forced failure
- Where: `src/loop/issue.rs` `verdict()`, the `fs::read` error branch
- Problem: a decision or report that exists but cannot be read (mode 000) gets `missing Verdict section`, and `Next:` says "no ## Verdict heading". The file may have the heading. The text is wrong, and the repair step does not help.
- Reproduce: copy the registry to a temp dir, put a decision with `## Verdict` and `accepted`, `chmod 000` it, run `blt-loop status B177`. Result: `decision: missing Verdict section` and `Next: ... no ## Verdict heading`.
- Expected: a different state or message that names the read failure, or the old `in progress`. The contract does not say; the person may accept the current result.

## Verified claims

- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked -- -D warnings`, `cargo test --locked --quiet` all pass (657 passed, 1 ignored).
- Plain `Verdict: accepted.` decision: probe in a temp copy of the registry shows `missing Verdict section` and `Next:` naming the lead repair. The same for an audit report (`audit-lead.md` with no heading). Close and accept refusals: `tests/cli.rs:9444-9461` pass.
- Untouched template shows `in progress`: `tests/cli.rs:9060`, `9104-9111` pass; the heading is in the template.
- Role text: `loop/roles/audit.md` step 4 and `loop/roles/lead.md` step 7 read; Basic English.
- Contract notes: handoff says none; the issue has no contract note IDs. Nothing missing.
- Mutants (copy in a temp dir, test `loop_review_loop`):
  - heading check always true: caught (`tests/cli.rs:9428`).
  - close refusal text falls back to the generic text: caught.
  - `summary()` no longer plain for the new state: not caught; equivalent, because the tally of an empty section is empty text. Not a finding.
- First-round cases:
  - missing file: checked by a probe (stays `in progress`, existing behavior); empty file: probe, `missing Verdict section`; unreadable file: probe, lead-1; not made by the tool (lowercase `## verdict`): probe, `missing Verdict section`; heading with trailing space: probe, accepted.
  - tool failing in the middle of a change: not used here, because the change only reads files.
  - parallel work: not used here, because it is read only; the rebase onto the new main is noted above.
  - repository (submodules, renames, long histories): not used here, because the change reads two files in the docs directory.
  - system (OS, git version, long paths, case-insensitive file system): not used here, because the code uses no OS or git feature; heading match is exact case on bytes.
  - run again or stopped: not used here, because status is read only.

## Not verified

- CRLF files: with `\r\n` line ends and `## Verdict` heading the state is `unrecognized verdict`. I did not check if this was so before the change; it looks like an older limit of the section reader. Would be confirmed by running the main binary on the same file.
- A `## Verdict` line inside a code fence counts as the heading. Rare; not checked against the contract.
