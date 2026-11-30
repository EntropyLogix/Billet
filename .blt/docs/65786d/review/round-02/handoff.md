# Handoff: B19, round 02

## Summary

The round-01 implementation that `decision.md` refers to was not found anywhere
(not in the main checkout, any worktree, the stash, or unreachable Git
objects); the main checkout's `src/commands.rs` held only an unrelated stub of
`cmd_completion`. With the person's agreement, B19 was re-implemented from the
current `main` (85142e9) in the linked worktree `/config/workspace/Billet-b19`,
branch `b19-shell-completion` (uncommitted), covering the contract and D1-D4.
**Audit that worktree, not the main checkout.** The fingerprint below was taken
there; `blt-crew status` computes its fingerprint in the main checkout, so it
will report a mismatch.

Design: the shell scripts hold no command, option, or value lists. On every
completion they run `blt __complete N WORD...` (the words after `blt`, `N` the
index of the word being completed). `src/completion.rs` walks the words with
the same `option_table` and `ArgSpec` positionals the parser uses and prints
the candidates for that exact slot: command names, the command's options,
`Enum` values, or registry handles only for `TextKind::Id` arguments.

## Changes

- `src/completion.rs` (new): the four scripts, the `__complete` engine, and the
  registry handle lookup (read-only, `Recovery::ReportOnly`, empty outside a
  project).
- `src/commands.rs`: `completion SHELL` command in `COMMANDS` (Setup group,
  not an MCP tool) with help page details and examples; `__complete` routed
  for CLI calls only; `Arity`, `OptionTable`, `option_table`, and
  `command_for_name` made `pub(crate)` for the engine. `src/lib.rs` exports
  the module.
- `install.sh`: generates both scripts from the downloaded binary before
  installing and writes them, through a hidden staging file, to
  `~/.local/share/bash-completion/completions/blt` and
  `~/.config/fish/completions/blt.fish`; no startup file is touched.
- `README.md`: new "Shell completion" section and a command reference line;
  `SPEC.md`: the completion contract and the `__complete` protocol.
- `tests/cli.rs`: new completion tests (below); installer test runs with a
  temporary `HOME`; the MCP tool list and the per-command contract exclude
  `completion` from MCP and from the "needs a registry" refusal.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract: `blt completion bash\|zsh\|fish\|powershell` prints a script; unknown shell is a usage error | `completion_scripts_delegate_to_the_engine`, `tests/cli.rs:7671-7672` (each shell's registration and engine call), `tests/cli.rs:7688-7689` (exit 2 for `tcsh`); passed. |
| Contract: commands, options per command, `--status` values, IDs come from the parser's table | `completion_engine_follows_the_command_table`, `tests/cli.rs:7505` (all `COMMANDS` plus `help`), `:7528` (every command's options = its `ArgSpec` CLI names, aliases, `--json`, `--help`, `-h`), `:7542` (every positional), `:7564` (every option value); passed. |
| D1: IDs only at ID arguments | `completion_offers_ids_only_for_id_arguments`, table asserted at `tests/cli.rs:7609`: IDs for `show`, `add --parent`, `add --dep`, both `dep` ID positions, `note` ID; none for `add` title, `add --body`, `note` text, `note --by`, `update --title`, `remember`; passed. Bash probe `bash_completion_script_completes_in_bash` `tests/cli.rs:7742-7756`; PowerShell probe `powershell_completion_script_completes_in_powershell` `tests/cli.rs:7816` (text arguments return no registry IDs); both passed here (bash 5.2, pwsh installed). zsh and fish are not installed on this machine, so their scripts are covered by text assertions only. |
| D2: Fish enum values only at the `dep` action | Fish script has a single `complete -c blt -f -a '(__blt_complete)'` line and no static `-a` lists: `tests/cli.rs:7682`; `dep -` offers only `--help -h`: `tests/cli.rs:7625`; `dep ""` gives `add rm` and `dep add ""` gives IDs: `tests/cli.rs:7609`; passed. |
| D3: tests kill the listed mutants | Ran each mutant, then restored the file: `STATUS_VALUES` `all`→`every` failed `completion_offers_ids_only_for_id_arguments` and the bash probe; dropping `mcp` from the engine's command list, returning no IDs, dropping `--sort` from the engine's options, and offering IDs for every text argument each failed 2-5 completion tests. |
| D4: README completion section | `readme_documents_shell_completion`, `tests/cli.rs:7845`: four shells, both installer paths, bash and fish one-off commands, the zsh `~/.zshrc` line, the PowerShell `$PROFILE` sentence and command; removing the PowerShell sentence or command each made it fail (mutant run). |
| Contract: installer places bash and fish files, edits no startup file | `release_scripts_trust_only_published_checksums`, `tests/cli.rs:7072` (file contents equal `blt completion SHELL`), `:7100` (only these two files under `HOME`), `:7127` (failed installs write no completion file); passed. `sh -n install.sh` exited 0. |
| `completion` works without a registry | `check_command_contract`, `tests/cli.rs:5649`; passed. |

## Checks run

All in `/config/workspace/Billet-b19`:

- `cargo fmt --check` exited 0.
- `cargo clippy --locked --all-targets -- -D warnings` exited 0.
- `cargo test --locked` exited 0: 11 unit tests and 53 CLI tests passed.
- `sh -n install.sh` exited 0.

## Disputed

None.

## Unrelated problems recorded

None in the code. Not a project defect, so not added to `blt`: the main
checkout `/config/workspace/Billet` carries uncommitted changes from several
issues mixed together, including a stub `cmd_completion` in `src/commands.rs`
and B19-labelled changes to `install.sh` and `tests/cli.rs`; this round
neither used nor modified them.

Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff 0be31c0ff58e untracked 276efa290c03
