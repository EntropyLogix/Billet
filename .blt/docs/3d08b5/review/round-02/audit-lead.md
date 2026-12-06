# Audit: B99, round 02 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B99` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 04db17b1b84f untracked e69de29bb2d1)`. Worktree `/config/workspace/Billet-b99`, base `6524163` (`git merge-base HEAD main`). Read as `git diff 6524163` (14 files, no commits on the branch, no untracked files).

## Findings

None.

## Verified claims

Gates (run by me in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: exit 0; 13 lib, 232 cli, 0 failed.

Previous decision (`round-01/decision.md`):

- D1: done. Code: `src/text.rs:55` `TextKind::Version` refuses an empty value and any `line_break` char. Test `tests/cli.rs:21315` `if_version_errors_come_in_the_set_order` (read): values `"abc\nNext: blt close B1"`, tab, CR, for the known ID and `B999`; asserts exit 2, `usage_stderr(..., "--if-version needs the version from blt show")`, empty stdout, `tree_bytes` equal. MCP: `tests/cli.rs:21439` has `"if_version": "a\nb"`. Probe (worktree build, scratch registry): `""`, `\n`, tab, ESC, U+2028, U+0085, with `B1` and `B999`: exit 2, that usage text, tree hash the same.
- D2: done. Test `tests/cli.rs:21252` `closed_issue_with_an_old_version_is_refused_with_release` (read): closed issue at `1.0`, `--release 2.0` and `--release 1.0` with a wrong V: exit 1, exact `refusal(...)` stderr, empty stdout, `tree_bytes` equal.
- D3: done. No code change; handoff "Disputed" is None. Report 2 ran the probe (`invalid issue number "x1"`, exit 2); the test assertion is unchanged.
- D4: done. `tests/cli.rs:9598-9601` asserts `({rooted}update {proposal} --body - --if-version V)`, in `loop_linked_worktree`.
- Rejected points of round 01 (CA1, stale lines in `design.md`/`architecture.md`): not changed, as the person decided.

Contract notes:

- CA1: handoff says "not done" with a good reason (the person's decision in `questions/10-lead.md`, point 4). No finding.

Other points (probe in a scratch registry, worktree build):

- V of `B1` from `show` equals a Python FNV-1a 64 of the file bytes (`f9b9b31b242bfcd9`).
- After `blt note B1`, `update B1 --title z --if-version <old V>`: exit 1, the exact three lines with the time of the note. With the new V: `updated B1`, exit 0.
- Text `show`: `Version:` line right before `Ready:` and `Documents:`. JSON: `version` is the key right after `updated_at`, same value as the text.
- Code read: `src/commands.rs:2738-2774`: usage checks, then `registry(cwd)` (lock), `load`, the `--release` check, the version check on `l.text`, then `-p` and `--number`.
- Text diffs of `src/instructions.rs`, `loop/roles/*.md`, `loop/README.md`, `loop/bin/loop`, README, SPEC read: they have the contract texts; Basic English.

Mutants (copy of the worktree in a temporary directory, `cargo test --test cli version`):

- D1, check only `\n` and `\r` (tab let through): `if_version_errors_come_in_the_set_order` failed. Caught.
- D2, version check skipped for a closed issue: `closed_issue_with_an_old_version_is_refused_with_release` failed. Caught.
- No mutant: D3 (no code change; probe by report 2), D4 (handoff text), texts and SPEC (text points).

Report 2: no findings; its claims match what I ran (gates, D1-D4, mutants of the same points).

## Not verified

- Line wrap: 3 new SPEC lines and 1 new `loop/README.md` line are over 80 characters (`awk 'length>80'`: SPEC 13 lines now, 10 at the base). No repository rule for wrap was found, so this is no finding. Would confirm: a wrap rule in the repository.
- Two writers at the same time (lock contention): not run; checked by reading only.
