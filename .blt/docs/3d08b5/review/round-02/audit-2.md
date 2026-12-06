# Audit: B99, round 02 (2)

## Verdict

no findings

## Code state

`blt-loop audit B99 --extra 2` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 04db17b1b84f untracked e69de29bb2d1)`. Worktree `/config/workspace/Billet-b99`, branch `b99-refuse-a-description-update-over-a-newer-change`, base `6524163` (`git merge-base HEAD main`). Read as `git diff 6524163` (14 files, no commits on the branch, no untracked files).

## Findings

None.

## Verified claims

Gates (run by me in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: exit 0; 13 lib, 232 cli, 0 failed.

Previous decision (`round-01/decision.md`):

- D1: done. Code: `src/text.rs:55` `TextKind::Version` refuses empty and any `line_break` char (`is_control()` or U+2028/U+2029). Test `tests/cli.rs:21315` `if_version_errors_come_in_the_set_order`: values `"abc\nNext: blt close B1"`, tab, CR; IDs known and `B999`; asserts exit 2, `usage_stderr(..., "--if-version needs the version from blt show")`, empty stdout, `tree_bytes` equal. Probe (CLI, scratch registry): `\n`, ESC, DEL (0x7f), U+0085, U+2028 with `B1` and `B999`: exit 2, that usage text, tree the same. `ABC`, `a b`, ` `: exit 1, version refusal with the value as given. MCP probe (`blt mcp`): tab, U+2028 (also with `B999`), empty: `isError` true, text `--if-version needs the version from blt show`, tree the same. Test `tests/cli.rs:21410` `mcp_update_checks_the_version` has `"a\nb"`.
- D2: done. Test `tests/cli.rs:21252` `closed_issue_with_an_old_version_is_refused_with_release`: closed issue at `1.0`, `--release 2.0` and `--release 1.0` with a wrong V: exit 1, exact `refusal(...)` stderr, empty stdout, `tree_bytes` equal.
- D3: done. Probe: `blt update B999 --number x1 --if-version 00` gives `blt: invalid issue number "x1"`, exit 2. Test asserts `--number x1 --if-version WRONG` equals `--number x1`. Handoff "Disputed": None.
- D4: done. Assertion at `tests/cli.rs:9600` is in `loop_linked_worktree` (`tests/cli.rs:9390`, no other `fn` between); the test passes.
- Rejected points (CA1, stale lines in `design.md`/`architecture.md`): not changed, as decided.

Other contract points (probes with the worktree build in a scratch registry):

- `Version:` in text `show` before `Ready:`/`Documents:` for open and closed issues; JSON `version` right after `updated_at`, same value. V equals a Python FNV-1a 64 of the file bytes (`ad19571a4286653a`).
- V the same on two `show`s; V changes after `note`, `claim`, `unclaim`, `dep add`, `dep rm`, `defer --until`, `defer --clear`, `update -p`, `close`, `update --release`, and a one-byte hand edit.
- Right V: `--title`, `--body -`: `updated B1`, exit 0. No-op `--number 1` with right V: exit 0, tree the same.
- Wrong V by key (`745ed26259`): handle `B1` in the three lines, exit 1, tree the same. `--body -` with wrong V: exit 1, tree the same.
- `updated_at: "2026-12-01"` (not a full time): first line `blt: B2 is not at version 00. Nothing was written.`
- Check runs after `registry(cwd)` (`store::lock`), `load` and the `--release` check, on `l.text` (raw file bytes, `src/store.rs:938-944`) (`src/commands.rs:2738-2774`).
- No text in `loop/`, `src/`, README, SPEC, AGENTS.md has `update ... --body -` without `--if-version` (grep). Role sentence and `Write:` line as in the contract (diff read). New SPEC sentence on control characters is Basic English.

Mutants (copy of the worktree in a temporary directory, `cargo test --test cli version`):

- D1, check cut to `value.is_empty() || value.contains('\n')`: `if_version_errors_come_in_the_set_order` failed. Caught.
- D2, version check skipped when `--release` is given: `closed_issue_with_an_old_version_is_refused_with_release` failed. Caught.
- D2, version check skipped only when `--release` equals the current release: same test failed. Caught.
- No mutant: D3 (no code change; probe), D4 (handoff text), texts and SPEC (text points).

## Not verified

- Line wrap: new SPEC lines in the `update` point are 114 and 89 characters; SPEC has other lines over 80 too, and no rule for this was found. Would confirm: a repository wrap rule for SPEC.
- A refusal from two real writers at the same time (lock contention) was not run; it is checked by code reading only (one lock for every writer).
