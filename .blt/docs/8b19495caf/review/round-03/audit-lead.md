# Audit: B151, round 03 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B151` printed: "Code: matches the handoff (HEAD 84bf41a3cc560e06e712c6d56abc9ad9de918064 diff 85e8a7445bd1 untracked e69de29bb2d1)". The round-02 handoff had `diff 06213ff0dc67` on the same HEAD; the handoff says only `loop/README.md` changed.

## Findings

None.

## Verified claims

- Previous decision D1 (Git version in the README): in the worktree, `grep -n "Git 2.38" loop/README.md` prints nothing; `grep -n "Git 2.40" loop/README.md` prints line 1003: "needs Git 2.40 or newer; with an older Git only the hash counts". `grep -rn "2\.38" loop src tests README.md` prints nothing. The rest of the rule (diff of `loop/README.md` against the base, read by me) is the text of round 02. Basic English is fine. Text point: no mutant.
- "With an older Git only the hash counts" (code read, `loop/bin/loop`): `moved_tree` returns 1 when `git merge-tree --write-tree --merge-base=...` fails (stderr to `/dev/null`); `same_change` then compares an empty string with the tip tree, which is false, so only the `Change:` hash check at the start of `same_change` can accept.
- Gates (run by me in the worktree, default `TMPDIR`): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0, all test results ok, 408 passed in the cli test.
- Code of `loop/bin/loop` and `tests/cli.rs`: the mutants and probes of round 02 (`round-02/audit-lead.md`, "Verified claims") cover them; the handoff says they did not change in round 03, and the full suite passes again. No new mutant: the only change of this round is text.
- `Contract notes`: "None." in the handoff, and `blt-loop audit` printed no `Contract notes:` IDs.

## Not verified

- That Git 2.40 is the first Git with `git merge-tree --merge-base`: no Git release notes are on this machine, and only Git 2.43.0 is installed. The Git 2.40.0 release notes would confirm it; a run of `git merge-tree --write-tree --merge-base=X A B` with Git 2.39 (expected: unknown option) would confirm the fallback.
- Speed of the tree check with a long main (as in round 02): not timed; the contract sets no time limit.
