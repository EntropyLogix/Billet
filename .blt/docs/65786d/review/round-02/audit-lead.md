# Audit: B19, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-crew audit B19` reported `Code: WARNING: CHANGED since the handoff.` The
handoff says the round was implemented in the linked worktree
`/config/workspace/Billet-b19` (branch `b19-shell-completion`, uncommitted)
and that crew computes its fingerprint in the main checkout, so the mismatch is
expected. Running `blt-crew status B19` inside the worktree does not help: the
worktree's `.blt` is the committed one, where B19 is still open with no
rounds. I therefore could not confirm the handoff fingerprint with crew. As
the handoff directs, I audited the worktree as it is now. Its `git status
--short` lists exactly the files the handoff names (README.md, SPEC.md,
install.sh, src/commands.rs, src/lib.rs, tests/cli.rs, new src/completion.rs),
and their modification times (07:29-07:33 UTC) precede the round-02
submission (07:34 UTC). The main checkout holds a different, stale B19 attempt
(see "Not verified").

## Findings

### lead-1 (P2) Multi-value `--dep` ID completion is not protected by tests

- Where: `src/completion.rs:162` (the `Arity::Many` guard in `command_slot`); `tests/cli.rs:7570-7640` (`completion_offers_ids_only_for_id_arguments`).
- Problem: The contract requires issue IDs for every argument that takes an ID. `--dep` takes several IDs (`TextList(TextKind::Id)`, parsed with `Arity::Many`). The tests only complete the first `--dep` value (`add Title --dep B1 ""`). Mutant M13 (`Arity::Many if values == 0 =>`, so `--dep` takes only one value) survived every completion, installer, README, and help test.
- Reproduce: In a copy of the worktree, apply M13 and run `cargo test --locked -- completion release_scripts readme check_command_contract help`: all pass. In a registry with B1 and B2, `blt __complete 4 add --dep B1 B2 ""` prints `B1 B2` unmutated and nothing with M13.
- Expected: A test completes a second and later `--dep` value (for example `add --dep B1 B2 ""` gives all IDs), and M13 fails it.

### lead-2 (P3) The zsh and fish scripts are protected only by their call line

- Where: `src/completion.rs:29-48` (ZSH, FISH); `tests/cli.rs:7645-7690` (`completion_scripts_delegate_to_the_engine`).
- Problem: zsh and fish are covered only by substring checks of the registration and the `blt __complete` call. Breaking another line leaves every test green: mutant M22 (`compadd -a candidates` → `compadd candidates`, zsh offers the literal word `candidates`) and mutant M25 (removing `set -e tokens[1]`, fish passes `blt` as the first word, so the engine sees no known command and returns nothing) both survived. PowerShell has a behavioural probe that skips when `pwsh` is missing. zsh and fish have no such probe, so they cannot run anywhere, not even on a machine that has these shells. Round 01 D1 asked for script coverage "where their test facilities permit it".
- Reproduce: Apply M22 or M25 in a copy and run the filtered tests above: both pass.
- Expected: zsh and fish probes, like the PowerShell one, that run when the shell is on PATH and skip otherwise. Where the shell is installed they must fail M22 and M25 and check commands, an ID argument, and a text argument.

### lead-3 (P3) Positional counting after `--` is not protected

- Where: `src/completion.rs:152-155`; `tests/cli.rs:7607`.
- Problem: The engine counts words after `--` as positionals, as the parser does. The only test (`show -- ""`) does not tell the two behaviours apart: mutant M28 (words after `--` are not counted) survived.
- Reproduce: `blt __complete 3 dep -- add ""` prints the IDs unmutated and `add rm` with M28. The filtered tests pass with M28.
- Expected: A case with a positional after `--` (for example `dep -- add ""` gives IDs, or `show -- B1 ""` gives nothing) that M28 fails.

## Verified claims

Gates, all run by me in `/config/workspace/Billet-b19`: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (11 unit and 53 CLI tests); `sh -n install.sh` exit 0.

Contract and previous decision, from code reading and test runs:

- `blt completion bash|zsh|fish|powershell` prints a script; an unknown shell exits 2 with `unknown shell "tcsh"` (`tests/cli.rs:7688-7689`). A probe showed that no argument or an extra argument exits 2 with the command usage, and that `blt help completion` and the grouped summary list the command.
- Same source as the parser and help: the engine uses `commands::COMMANDS`, `command_for_name`, and `option_table` (`src/completion.rs:77-96`, `130-140`), the same table the parser uses (`src/commands.rs:622-646`). The scripts contain no command lists (`tests/cli.rs:7673-7680`). `GLOBAL_OPTIONS` and `HELP_OPTIONS` are local constants that match the literals in `run_inner` and `asks_for_help`.
- Round 01 D1 (IDs only at ID arguments): done in the engine (`src/completion.rs:91-95`). Tested through the engine table and through real bash and pwsh probes. pwsh 7 is installed here, and the PowerShell test ran.
- Round 01 D2 (fish values only at the `dep` action): the fish script has one `complete -c blt` line and no static lists (`tests/cli.rs:7682`); `dep -` gives only `--help -h`.
- Round 01 D3 (mutants): STATUS_VALUES `all`→`every` (M06), `mcp` dropped (M03), no IDs (M08), `--sort` dropped (M04): each killed.
- Round 01 D4 (README): removing the PowerShell sentence (M26) or the zsh line (M27) is killed by `readme_documents_shell_completion`.
- Installer: wrong fish path (M17), fish script in the bash file (M18), and an extra write to `~/.bashrc` (M19) are each killed by `release_scripts_trust_only_published_checksums`. `install.ps1` and `packaging/homebrew/formula.sh` do not touch a profile or startup file (grep).
- `completion` works without a registry (`tests/cli.rs:5647-5654`). It is not an MCP tool: the `tools/list` probe does not list it, and `__complete` is routed only when `cli` is true (`src/commands.rs:1544`).

Mutant table (scratch copy of the worktree, filtered tests `completion release_scripts readme check_command_contract help`):

| Mutant | Contract point | Result |
| --- | --- | --- |
| M01 zsh returns the bash script | script per shell | killed |
| M02 no PowerShell script | script per shell | killed |
| M03 `mcp` dropped from commands | command names | killed |
| M04 `--sort` dropped from options | options per command | killed |
| M05 `--help`/`-h` dropped | options per command | killed |
| M06 STATUS_VALUES `all`→`every` | `--status` values | killed |
| M07 enum values without `all` | `--status` values | killed |
| M08 no IDs | IDs | killed |
| M09 IDs for every text argument | IDs only at ID arguments | killed |
| M10 no IDs for `TextList(Id)` | IDs for `--dep` | killed |
| M11 closed issues hidden | IDs from the registry | killed |
| M12 subtasks hidden | IDs from the registry | killed |
| M13 `--dep` takes one value | IDs for `--dep` | survived (lead-1) |
| M14 `help` among help topics | command names | killed |
| M15 no prefix filter | candidates | killed |
| M16 registry looked up from the parent directory | registry of the current project | killed |
| M17 fish file at a wrong path | installer | killed |
| M18 bash file holds the fish script | installer | killed |
| M19 installer appends to `~/.bashrc` | no startup file edits | killed |
| M20 bash index off by one | bash script | killed |
| M21 PowerShell counts the current word as prior | PowerShell script | killed |
| M22 zsh `compadd candidates` | zsh script | survived (lead-2) |
| M23 zsh index off by one | zsh script | killed (text only) |
| M24 fish drops the current word | fish script | killed (text only) |
| M25 fish keeps the `blt` token | fish script | survived (lead-2) |
| M26 README without the PowerShell sentence | README | killed |
| M27 README without the zsh line | README | killed |
| M28 words after `--` not counted | positional slots | survived (lead-3) |

Other probes: completion from a subdirectory of the project finds its IDs; `add --dep B1 Title ""` gives IDs, as the parser consumes `Title` as a `--dep` value; in pwsh, `blt show -- `, `blt add '-x' --parent ` and `blt list --st` complete correctly; `__complete` on the main checkout's registry took 16 ms.

## Not verified

- zsh and fish behaviour. Neither shell is installed. My attempt to unpack them into a scratch directory was blocked by the session's permission policy. To confirm: run the zsh script via `source <(blt completion zsh)` and the fish script via `blt completion fish | source`, then complete `blt `, `blt show `, `blt note B1 `.
- zsh fpath use: the script starts with `#compdef blt`. If it is installed as `_blt` in `fpath`, the first Tab would only register the function and offer nothing. The README documents only `source <(...)`, so this matters only for unsupported use. Confirm with zsh.
- Integration: the main checkout `/config/workspace/Billet` has uncommitted, stale B19 changes (`install.sh` +12 lines with completion installation, a `cmd_completion` stub in `src/commands.rs:1703`, and B19 tests in `tests/cli.rs`), mixed with other issues' changes. They overlap the worktree's files, so `git merge --ff-only` of the B19 branch into `main` will refuse until they are resolved. This is a decision for the person, not a code finding.
