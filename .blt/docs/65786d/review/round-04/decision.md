# Decision: B19, round 04

## Verdict

changes needed

## Changes

Keep working in the linked worktree `/config/workspace/Billet-b19` (branch `b19-shell-completion`, today one commit `d8992ed Add shell completion for blt` on `main` `85142e9`). The engine, the four scripts, the installer, README and SPEC are accepted as they are. Round-03 D1-D3 are done. Only one test change is left.

### D1 (P3) Test ID completion after a single-value option that comes before the ID positional

- Change: Add engine cases where an option with one value, and that value, come before the ID positional, and the cursor is on that positional. For example `note --by dev ""` and `update --title X ""`, both expecting all issue IDs (`ids`). The parser accepts this order: `blt note --by dev B2 "hello"` prints `noted B2`. The engine already gets it right: `blt __complete 3 note --by dev ""` prints `B1`, `B1.1`, `B2`. Do not change `src/completion.rs`.
- Where: `tests/cli.rs`, in the table of `completion_offers_ids_only_for_id_arguments` (`tests/cli.rs:7575-7617`). The code under test is the `Arity::One` arm at `src/completion.rs:158-161` (`pending = None; continue;`).
- Done when: The new cases pass, and they fail for mutant M10, which removes `continue;` from that arm so the option's value counts as a positional (`note --by dev ""` then prints nothing). Report the mutant run in the handoff, with the failing assertion line.

### D2 (P2) Fold the change into the single B19 commit

- Change: The person allowed this for round 05: after D1 passes all gates, add the test change to commit `d8992ed` with `git commit --amend` (keep the subject `Add shell completion for blt`). Then run `git rebase main` in the worktree. The branch must still hold exactly one commit with only B19 work. Do not merge into `main`, do not push, and do not touch the main checkout.
- Where: `/config/workspace/Billet-b19`, branch `b19-shell-completion`.
- Done when: `git -C /config/workspace/Billet-b19 status --short` is empty. `git log --oneline main..b19-shell-completion` shows exactly one commit, subject `Add shell completion for blt`. `git merge-base --is-ancestor main b19-shell-completion` exits 0. After the amend and the rebase, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` pass in the worktree, with bash, zsh, fish and pwsh installed and no skip messages. The handoff is written through `blt-crew dev B19` and names the new commit hash.

## Rejected points

| Point | Reason |
| --- | --- |
| Interactive autoloading of the bash file by bash-completion | Not reproduced: the bash-completion package is not installed here. The installer test checks the path and content, and the README says it needs the bash-completion package. Not a change in this round. |
| `git merge --ff-only` into `main` | The person does it later, once the main checkout no longer has other issues' uncommitted changes (decided in round 03). |

## Decided by the person

- Integration of D1: asked whether to amend `d8992ed`, add a separate commit, or leave the change uncommitted, the person chose "Amend d8992ed". The developer amends the single B19 commit and rebases on `main` (D2).
- Still in force from round 03: commit and rebase only, no merge into `main` and no push. The person does the ff-merge later.

## Sources

- `blt show B19`
- `.blt/docs/65786d/review/round-04/handoff.md`
- `.blt/docs/65786d/review/round-03/decision.md`
- `.blt/docs/65786d/review/round-04/audit-lead.md` (finding lead-1; mutant table M01-M32)
- Commit `d8992ed` in `/config/workspace/Billet-b19`: `src/completion.rs`, `src/commands.rs`, `install.sh`, `README.md`, `SPEC.md`, `tests/cli.rs`
- Fresh `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `sh -n install.sh` in the worktree; manual `blt __complete` probes, plus fish autoload and zsh `compinit` probes in a scratch registry
