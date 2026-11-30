# Audit: B19, round 04 (lead)

## Verdict

changes needed

## Code state

`blt-crew audit B19` reported `Code: matches the handoff (HEAD 85142e906ba4cd909415366ed471200d9c647187 diff 0e0424d46c11 untracked e69de29bb2d1)`. That fingerprint is of the main checkout, as the handoff explains. The B19 code is in the linked worktree `/config/workspace/Billet-b19`, branch `b19-shell-completion`. There I checked: `git status --short` prints nothing, HEAD is `d8992ed Add shell completion for blt`, `git log --oneline main..b19-shell-completion` shows only that commit, `git merge-base --is-ancestor main b19-shell-completion` exits 0, and `main` is `85142e906ba4cd909415366ed471200d9c647187`. I audited commit `d8992ed`.

## Findings

### lead-1 (P3) The value of a single-value option before an ID positional is not protected

- Where: `src/completion.rs:158-161` (the `Arity::One` arm: `pending = None; continue;`); tests `completion_engine_follows_the_command_table` and `completion_offers_ids_only_for_id_arguments` (`tests/cli.rs:7499-7660`).
- Problem: The parser accepts an option with one value before the positionals: `blt note --by dev B2 "hello"` prints `noted B2`, exit 0. The engine handles this correctly: `blt __complete 3 note --by dev ""` and `blt __complete 3 update --title X ""` both print `B1 B1.1 B2`. Mutant M10 drops the `continue;` after `pending = None;`, so the option's value is counted as a positional. Then both lines print nothing, because the cursor lands on the second positional. With M10, `cargo test --locked --no-fail-fast` passes. No test case puts a single-value option before the ID positional. Every existing case with `--by`, `--title`, `--body` or `--parent` has the ID already given, or the command has no ID positional.
- Reproduce: In a scratch copy, change `Arity::One => { pending = None; continue; }` (`src/completion.rs:158-161`) to `Arity::One => { pending = None; }`. Run `cargo test --locked --no-fail-fast`: it exits 0. In a registry with B1, B1.1 and B2, the mutant's `blt __complete 3 note --by dev ""` prints nothing. The unmutated build prints `B1`, `B1.1`, `B2`.
- Expected: An engine case where a single-value option and its value come before the ID positional gives the issue IDs. Examples: `note --by dev ""` and `update --title X ""`. The case fails for M10.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b19` on `d8992ed`: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (`11 passed`, `55 passed`, two empty harnesses); `sh -n install.sh` exit 0. bash, zsh 5.9, fish 3.7.0 and pwsh (`/config/.local/bin/pwsh`) are all installed. `cargo test --locked --test cli -- --nocapture zsh_completion fish_completion powershell_completion bash_completion` gives `4 passed`, with no skip message.

Previous decision (round 03):

- D1: done. `tests/cli.rs:7916` holds `echo "[$(complete --do-complete '{line}' | string replace -r '\t.*' '' | string join ' ')]"`. The fish probe passes. Mutant M21 (`set -e tokens[1]` removed) is killed by `fish_completion_script_completes_in_fish` at `tests/cli.rs:7845`. Mutant M19 (`compadd -a candidates` → `compadd candidates`) is killed by `zsh_completion_script_completes_in_zsh` at `tests/cli.rs:7845`.
- D2: done. The cases `show -- -` and `add -- -` are at `tests/cli.rs:7615-7616`. Mutant M11 (`!literal` dropped) is killed by `completion_offers_ids_only_for_id_arguments` at `tests/cli.rs:7618`.
- D3: done. Single commit `d8992ed` with subject `Add shell completion for blt`, which follows AGENTS.md. It changes 7 files, exactly the ones D3 lists (905 insertions, 6 deletions). Its test hunks touch only completion: new completion tests, and `completion` added to the MCP exclusion (`tests/cli.rs:1865`) and to the no-registry contract check (`tests/cli.rs:5647`). The tree is clean, the branch sits on `main`, and the gates pass after the commit. Nothing was merged into `main` or pushed: `main` is still `85142e9`.

Contract mutants. I ran each one in a scratch copy of the worktree with the full `cargo test --locked --no-fail-fast`. Each source was restored afterwards and checked with `cmp` against the worktree.

| Mutant | Contract point | Result |
| --- | --- | --- |
| M01 command list skips the first command | command names | killed (engine table, all four shell probes) |
| M02 `--help`/`-h` dropped from options | options per command | killed |
| M03 first option of the table dropped | options from the parser table | killed (`tests/cli.rs:7525`, bash probe) |
| M04 first enum value dropped | `--status` values | killed |
| M05 one issue ID dropped | IDs from the registry | killed |
| M06 no IDs for `TextList(Id)` | IDs for `--dep` | killed |
| M07 IDs for every text argument | IDs only at ID arguments | killed |
| M08 no prefix filter | candidates | killed |
| M09 registry from the parent directory | registry of the current project | killed |
| M10 value of a one-value option counted as positional | IDs at ID positionals | survived (lead-1) |
| M11 options offered after `--` | options per command (round-03 D2) | killed (`tests/cli.rs:7618`) |
| M12 `--dep` takes one value | IDs for `--dep` | killed |
| M13 no global options | options | killed |
| M14 leading `--json` not skipped | command names | killed |
| M15 `--help` does not stop completion | options per command | killed |
| M16 `--version` dropped from the global options | options | killed |
| M17 `powershell` dropped from `SHELLS` | `completion` for every shell | killed |
| M18 bash index off by one | bash script | killed (bash probe, text check) |
| M19 zsh `compadd candidates` | zsh script (round-03 D1) | killed (`tests/cli.rs:7845`) |
| M20 zsh index off by one | zsh script | killed |
| M21 fish keeps the `blt` token | fish script (round-03 D1) | killed (`tests/cli.rs:7845`) |
| M22 fish does not pass the current word | fish script | killed (text check) |
| M23 PowerShell counts the current word | PowerShell script | killed (pwsh probe, `tests/cli.rs:7819`) |
| M24 zsh gets the bash script | script per shell | killed |
| M25 fish gets the bash script | script per shell | killed |
| M26 installer: wrong fish path | installer places fish file | killed (`tests/cli.rs:7070`) |
| M27 installer skips the bash file | installer places bash file | killed |
| M28 installer appends to `~/.bashrc` | no startup file edits | killed (`tests/cli.rs:7094`) |
| M29 installer: bash file holds the fish script | installer | killed |
| M30 README without the zsh line | README zsh line | killed (`tests/cli.rs:7956`) |
| M31 README without the PowerShell line | README PowerShell line | killed |
| M32 `prior` loses its last word | completion position | killed |

Other probes, run by me with the worktree build in a scratch registry (B1, B1.1, B2):

- `blt __complete x`, `blt __complete` and `blt __complete 99 show` all exit 0. Outside a project, `blt __complete 1 show ""` prints nothing and exits 0.
- fish autoload: with a scratch `HOME`, `blt completion fish` was written to `$HOME/.config/fish/completions/blt.fish`. Without sourcing anything, `complete --do-complete` gives `B1 B1.1 B2` for `blt show `, `claimed closed` for `blt list --status c`, and `-h --help --summary` for `blt review -`.
- zsh with a real `compinit`: after `source <(blt completion zsh)`, `${_comps[blt]}` is `_blt`.

## Not verified

- Autoloading of `~/.local/share/bash-completion/completions/blt` by bash. The bash-completion package is not installed on this machine (`/usr/share/bash-completion/bash_completion` is missing). To confirm: install bash-completion, write the file under a scratch `HOME`, and press Tab after `blt show ` in a new interactive bash.
- Interactive Tab behaviour in zsh and PowerShell, beyond the probes (zsh's `compadd` is stubbed in the test; PowerShell uses `TabExpansion2`).
