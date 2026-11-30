# Decision: B19, round 05

## Verdict

accepted

## Changes

None. Commit `1c8db00 Add shell completion for blt` on branch `b19-shell-completion` in `/config/workspace/Billet-b19`, on `main` `85142e9`, meets the contract. Round-04 D1 and D2 are done, the gates pass, and every contract point has a mutant that the tests kill (`.blt/docs/65786d/review/round-05/audit-lead.md`).

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant M12a (`values == 0 ||` dropped from the `Arity::Many` arm, `src/completion.rs`) survives | Equivalent on valid input: it only changes completion after a first `--dep` value that starts with `-`, which the parser always rejects as an invalid issue reference. No test needed. |
| Interactive autoloading of the bash file by bash-completion | Not reproducible here: the bash-completion package is not installed. The installer test checks the path and content, and the README names the package. |

## Decided by the person

- Still in force from round 03: commit and rebase only, no merge into `main` and no push by the developer. The person does `git merge --ff-only` of `b19-shell-completion` into `main` and closes B19.

## Sources

- `blt show B19`
- `.blt/docs/65786d/review/round-05/handoff.md`
- `.blt/docs/65786d/review/round-04/decision.md`
- `.blt/docs/65786d/review/round-05/audit-lead.md` (mutant table M01-M37)
- Commit `1c8db00` in `/config/workspace/Billet-b19` and `git diff d8992ed 1c8db00`
- Fresh `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `sh -n install.sh` in the worktree; manual `blt __complete` probes in a scratch registry
