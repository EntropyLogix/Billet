# Decision: B19, round 03

## Verdict

changes needed

## Changes

Keep working in the linked worktree `/config/workspace/Billet-b19` (branch
`b19-shell-completion`). zsh 5.9 (`/usr/bin/zsh`) and fish 3.7.0
(`/usr/bin/fish`) are now installed on this machine, so the zsh and fish
probes run instead of skipping. The engine, the four scripts, the installer,
README and SPEC are accepted as they are. D1 and D2 change tests only. D3 is
the integration step the person allowed.

### D1 (P1) Fix the fish probe so the suite passes with fish installed

- Change: The fish probe must print one bracketed line for every completed line, including `[]` when fish offers nothing. Today, `echo '['(string join ' ' (complete --do-complete '{line}' | ...))']'` uses fish's cartesian expansion: an empty command substitution removes the whole argument. So `blt note B1 ` prints an empty line, `bracketed_results` drops it, and `assert_shell_probe` sees 3 results instead of 4. Use a form that keeps the brackets for an empty list (for example a quoted string with `$(...)`, which fish 3.4+ supports, or a variable checked with `count`). The fish script in `src/completion.rs` is correct: `blt show ` completes to `B1 B2` and `blt note B1 ` completes to nothing.
- Where: `tests/cli.rs:7914`, in `fish_completion_script_completes_in_fish`.
- Done when: With zsh and fish installed, `cargo test --locked --test cli -- --nocapture zsh_completion fish_completion` prints no skip message and reports `2 passed`, and the full `cargo test --locked` passes. The fish probe fails for the mutant that removes `set -e tokens[1]` from `src/completion.rs:44`. The zsh probe fails for `compadd -a candidates` → `compadd candidates` (`src/completion.rs:34`). Report both mutant runs in the handoff, with the failing assertion line.

### D2 (P3) Test that no options are offered after `--`

- Change: Add engine cases where the current word starts with `-` and follows `--`, for example `show -- -` and `add -- -`, both giving nothing. The parser treats every word after `--` as a positional (`blt add --dep B1 -- Three` creates `Three` with `depends_on: [B1]`).
- Where: `tests/cli.rs`, `completion_offers_ids_only_for_id_arguments` (the table at `tests/cli.rs:7575-7615`); the code under test is `src/completion.rs:194` (`if !literal && current.starts_with('-')`).
- Done when: The cases pass, and they fail for the mutant that changes `if !literal && current.starts_with('-')` to `if current.starts_with('-')` (today `blt __complete 2 show -- -` then prints `--json`, `--help`, `-h`).

### D3 (P2) Commit the branch and rebase it on `main`

- Change: The person allows a commit in round 04. After D1 and D2 pass all gates, commit the B19 work on `b19-shell-completion` in the worktree as a single commit that holds only B19 (`src/completion.rs`, `src/commands.rs`, `src/lib.rs`, `install.sh`, `README.md`, `SPEC.md`, `tests/cli.rs`). Follow AGENTS.md for the subject: short English imperative, capitalized, no trailing period, no prefix, no issue number. Then run `git rebase main` in the worktree. Do not merge into `main` and do not push. The main checkout holds other issues' uncommitted changes in `README.md`, `SPEC.md`, `src/commands.rs` and `tests/cli.rs`, and the person does the `git merge --ff-only` later, once it is clean. Do not touch the main checkout.
- Where: `/config/workspace/Billet-b19`, branch `b19-shell-completion`.
- Done when: `git -C /config/workspace/Billet-b19 status --short` is empty; `git log --oneline main..b19-shell-completion` shows exactly one commit; `git merge-base --is-ancestor main b19-shell-completion` exits 0; after the commit and rebase, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` pass in the worktree with zsh and fish installed. The handoff names the commit hash and gives the fingerprint from `blt-crew dev B19`.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant C11: drop `word != "--"` from the `Arity::Many` guard (`src/completion.rs:162`) | Equivalent mutant. `is_option("--")` is already true, so `--` ends the `--dep` values either way. `blt __complete 4 add --dep B1 -- ""` prints nothing with and without the mutant. No test needed. |
| Mutant C29: the `completion` help details line removed | Help text from B18, not a B19 contract point. |
| zsh `#compdef` fpath use, interactive `compinit` behaviour | Not reproduced. The README documents only `source <(blt completion zsh)`. Not a change in this round. |
| The handoff's probe command `cargo test --locked --test cli zsh_completion fish_completion` is rejected by cargo | Handoff slip only. In the next handoff, write `cargo test --locked --test cli -- zsh_completion fish_completion`. |
| `git merge --ff-only` into `main` in this issue | The person does it later, once the main checkout no longer has other issues' uncommitted changes in the same files (see D3). |

## Decided by the person

- zsh and fish: asked whether to install them, accept skipping, or drop the probes, the person answered "zainstalowane" (installed). Both shells are now on this machine; D1 makes the probes pass with them.
- Integration: the person chose "Commit + rebase, merge later". The developer commits on `b19-shell-completion` and rebases on `main` (D3); the person or a later session does the ff-merge once the main checkout is clean.

## Sources

- `blt show B19`
- `.blt/docs/65786d/review/round-03/handoff.md`
- `.blt/docs/65786d/review/round-02/decision.md`
- `.blt/docs/65786d/review/round-03/audit-lead.md` (findings lead-1, lead-2, lead-3; mutant table C01-C29)
- `src/completion.rs`, `src/commands.rs`, `install.sh`, `README.md`, `SPEC.md`, `tests/cli.rs` in `/config/workspace/Billet-b19`
- Fresh `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `sh -n install.sh` in the worktree, before and after zsh and fish were installed
- Manual fish 3.7.0 probes of `complete --do-complete` in a scratch registry
