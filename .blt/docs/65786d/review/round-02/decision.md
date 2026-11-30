# Decision: B19, round 02

## Verdict

changes needed

## Changes

The round-02 implementation lives in the linked worktree
`/config/workspace/Billet-b19` (branch `b19-shell-completion`). Keep working
there. The engine, scripts, installer, README, and SPEC are accepted as they
are; D1-D3 add tests only, and D4 cleans the main checkout.

### D1 (P2) Test completion of later `--dep` values

- Change: Add engine cases that complete the second and later values of `--dep`. Examples: `add --dep B1 B2 ""` gives all IDs; `add Title --dep B1 B2 -` gives the `add` options.
- Where: `tests/cli.rs`, `completion_offers_ids_only_for_id_arguments` (near line 7570); the code under test is `src/completion.rs:162`.
- Done when: The new cases pass, and the mutant that changes `Arity::Many if values == 0 || (word != "--" && !is_option(word)) =>` to `Arity::Many if values == 0 =>` fails them.

### D2 (P3) Behavioural probes for the zsh and fish scripts

- Change: Add zsh and fish probes like `powershell_completion_script_completes_in_powershell`. Each loads the generated script in a non-interactive shell with the built `blt` first on PATH. Each completes `blt `, `blt show `, `blt dep `, and a text argument (`blt note B1 `), and asserts commands, IDs, `add rm`, and no IDs. Each skips with a message when the shell is not on PATH. For fish, `complete --do-complete 'blt show '` is one way to do this. For zsh, use any mechanism that runs `_blt` and captures what it passes to `compadd`.
- Where: `tests/cli.rs`, next to the bash and PowerShell probes.
- Done when: On a machine with zsh and fish, the probes run and pass. They fail for the mutant `compadd -a candidates` → `compadd candidates` (zsh) and for the mutant that removes `set -e tokens[1]` (fish). Without the shells, they skip and the suite passes. In the handoff, say which shells were installed and which probes actually ran.

### D3 (P3) Test positional counting after `--`

- Change: Add an engine case where a positional follows `--`, for example `dep -- add ""` gives the IDs or `show -- B1 ""` gives nothing.
- Where: `tests/cli.rs`, `completion_offers_ids_only_for_id_arguments`; the code under test is `src/completion.rs:152-155`.
- Done when: The case passes, and it fails for the mutant that removes `taken += 1;` from the `if literal` branch.

### D4 (P2) Remove the stale B19 changes from the main checkout

- Change: The main checkout `/config/workspace/Billet` holds uncommitted leftovers of an earlier B19 attempt. Remove only these leftovers: the completion installation lines in `install.sh`, the `completion` dispatch and the `cmd_completion` stub in `src/commands.rs`, any B19 completion tests in `tests/cli.rs`, and any completion text in `README.md` or `SPEC.md`. Leave every hunk that belongs to other issues untouched. Then integrate the B19 branch as AGENTS.md describes: commit on `b19-shell-completion`, `git rebase main`, `git merge --ff-only`. Commit only when a person asks for it in that session.
- Where: `/config/workspace/Billet` (`install.sh`, `src/commands.rs`, `tests/cli.rs`, `README.md`, `SPEC.md`).
- Done when: In the main checkout, `git diff` of these files has no hunk with `completion` that is not part of another issue. All other hunks are byte-for-byte as before; list the hunks you removed in the handoff. Nothing in the main checkout blocks `git merge --ff-only` of the B19 branch on these files.

## Rejected points

| Point | Reason |
| --- | --- |
| zsh `#compdef` fpath use (first Tab only registers the function) | Not reproduced, because zsh is not installed here, and the README documents only `source <(blt completion zsh)`. Not a change in this round. If the D2 zsh probe runs, the developer may note in the handoff what it shows. |
| Installer paths ignore `XDG_DATA_HOME` / `XDG_CONFIG_HOME` | The contract names the exact paths `~/.local/share/bash-completion/completions/blt` and `~/.config/fish/completions/blt.fish`; the code follows it. |

## Decided by the person

- Stale B19 changes in the main checkout: the person answered "usun" (remove). They are removed as D4, keeping other issues' changes intact.

## Sources

- `blt show B19`
- `.blt/docs/65786d/review/round-02/handoff.md`
- `.blt/docs/65786d/review/round-01/decision.md`
- `.blt/docs/65786d/review/round-02/audit-lead.md` (findings lead-1, lead-2, lead-3; mutant table M01-M28)
- `src/completion.rs`, `src/commands.rs`, `install.sh`, `README.md`, `SPEC.md`, `tests/cli.rs` in `/config/workspace/Billet-b19`
- `git diff` of the main checkout `/config/workspace/Billet`
- Fresh `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `sh -n install.sh` in the worktree
