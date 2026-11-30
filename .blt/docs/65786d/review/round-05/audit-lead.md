# Audit: B19, round 05 (lead)

## Verdict

accepted

## Code state

`blt-crew audit B19` reported `Code: matches the handoff (HEAD 1c8db005f96cfcdae7cbef2beefd6db0beda862b diff e69de29bb2d1 untracked e69de29bb2d1)` for the linked worktree `/config/workspace/Billet-b19`, branch `b19-shell-completion`. I checked there: `git status --short` prints nothing; `git log --oneline main..b19-shell-completion` shows only `1c8db00 Add shell completion for blt`; `git merge-base --is-ancestor main b19-shell-completion` exits 0; `main` is `85142e906ba4cd909415366ed471200d9c647187`. `git diff d8992ed 1c8db00` changes only `tests/cli.rs` (2 insertions, the two D1 cases); `src/completion.rs` and every other file are as accepted in round 04. The main checkout holds only registry changes under `.blt/` and no B19 code. I audited commit `1c8db00`.

## Findings

None.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b19` on `1c8db00`, with bash, zsh, fish (`/usr/bin`) and pwsh (`/config/.local/bin/pwsh`) installed:

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked -- --nocapture`: exit 0; `11 passed`, `55 passed`, two empty harnesses; `grep skipping` on the output finds nothing.
- `sh -n install.sh`: exit 0.

Previous decision (round 04):

- D1: done. `tests/cli.rs:7608` holds `(&["note", "--by", "dev", ""][..], ids.clone())` and `tests/cli.rs:7610` holds `(&["update", "--title", "X", ""][..], ids.clone())`, both asserted by the `assert_eq!` at `tests/cli.rs:7620`. Mutant M10 (`continue;` removed from the `Arity::One` arm, `src/completion.rs:158-161`) is now killed by `completion_offers_ids_only_for_id_arguments` at `tests/cli.rs:7620`; it survived in round 04.
- D2: done. One commit `1c8db00` with subject `Add shell completion for blt`, on `main` `85142e9`, clean worktree, touching only `README.md`, `SPEC.md`, `install.sh`, `src/commands.rs`, `src/completion.rs`, `src/lib.rs`, `tests/cli.rs` (907 insertions, 6 deletions). Nothing merged into `main`, nothing pushed.

Contract mutants. I ran each in a scratch copy of the commit (`git archive HEAD`, under the ignored `tmp/` of the main checkout, deleted afterwards) with the full `cargo test --locked --no-fail-fast`, restoring the source after each one.

| Mutant | Contract point | Result |
| --- | --- | --- |
| M01 command list skips the first command | command names | killed (`tests/cli.rs:7505`, bash and fish probes) |
| M02 `--help`/`-h` dropped from options | options per command | killed (`tests/cli.rs:7525`) |
| M03 first option of the parser table dropped | options from the parser table | killed (`tests/cli.rs:7525`, bash probe) |
| M04 first enum value dropped | `--status` values | killed (`tests/cli.rs:7561`, `7620`, fish probe) |
| M05 one issue ID dropped | IDs from the registry | killed (`tests/cli.rs:7620`) |
| M06 no IDs for `TextList(Id)` | IDs for `--dep` | killed (`tests/cli.rs:7561`, `7620`) |
| M07 IDs for every text argument | IDs only at ID arguments | killed (`tests/cli.rs:7620`) |
| M08 no prefix filter | candidates | killed (`tests/cli.rs:7510`, `7620`) |
| M09 registry looked up from the parent directory | registry of the current project | killed (`tests/cli.rs:7539`, `7620`) |
| M10 value of a one-value option counted as positional | IDs at ID positionals (round-04 D1) | killed (`tests/cli.rs:7620`) |
| M11 options offered after `--` | options per command | killed (`tests/cli.rs:7620`) |
| M12b `--dep` stops after one value | IDs for `--dep` | killed (`tests/cli.rs:7620`) |
| M12a first `--dep` value not taken unconditionally (`values == 0 ||` dropped) | IDs for `--dep` | survived, equivalent on valid input (see below) |
| M13 no global options | options | killed (`tests/cli.rs:7511`) |
| M14 leading `--json` not skipped | command names | killed (`tests/cli.rs:7530`) |
| M15 `--help` does not stop completion | options per command | killed (`tests/cli.rs:7620`) |
| M16 `--version` dropped from the global options | options | killed (`tests/cli.rs:7511`) |
| M17 `powershell` dropped from `SHELLS` | `completion` for every shell | killed (`tests/cli.rs:7708`) |
| M18 bash index off by one | bash script | killed (`tests/cli.rs:7691`, bash probe) |
| M19 zsh `compadd candidates` | zsh script | killed (`tests/cli.rs:7847`) |
| M20 zsh index off by one | zsh script | killed (`tests/cli.rs:7691`, zsh probe) |
| M21 fish keeps the `blt` token | fish script | killed (`tests/cli.rs:7847`) |
| M22 fish does not pass the current word | fish script | killed (`tests/cli.rs:7691`) |
| M23 PowerShell counts the current word | PowerShell script | killed (`tests/cli.rs:7821`) |
| M24 zsh gets the bash script | script per shell | killed (`tests/cli.rs:7690`, zsh probe) |
| M25 fish gets the bash script | script per shell | killed (`tests/cli.rs:7690`, fish probe) |
| M26 installer: wrong fish path | installer places fish file | killed (`tests/cli.rs:7070`) |
| M27 installer skips the bash file | installer places bash file | killed (`tests/cli.rs:7070`) |
| M28 installer appends to `~/.bashrc` | no startup file edits | killed (`tests/cli.rs:7094`) |
| M29 installer: bash file holds the fish script | installer | killed (`tests/cli.rs:7069`) |
| M30 README without the zsh line | README zsh line | killed (`tests/cli.rs:7958`) |
| M31 README without the PowerShell line | README PowerShell line | killed (`tests/cli.rs:7958`) |
| M32 `prior` loses its last word | completion position | killed (`tests/cli.rs:7506`, `7620`) |
| M34 `__complete` not dispatched | engine reachable from the scripts | killed (`tests/cli.rs:7457`, bash probe) |
| M35 no IDs for `Text(Id)` | IDs at ID positionals | killed (`tests/cli.rs:7620`, bash and fish probes) |
| M36 unknown shell accepted by `completion` | `completion` for the four shells | killed (`tests/cli.rs:7707`) |
| M37 help topics omit the first command | `help` topics | killed (`tests/cli.rs:7506`) |

M12a is not a finding. The parser (`parse_tail`, `src/commands.rs`, `Arity::Many` arm, `taken == 0 ||`) takes the first word after `--dep` as its value even when it starts with `-`, and the unmutated engine mirrors that. With M12a built, `__complete 4 add T --dep --approved ""`, `add T --dep -- ""` and `add T --dep -x ""` print nothing, where the original prints `B1 B1.1 B2`. But every such line is rejected by the parser: `blt add T --dep --approved B1` exits 2 with `invalid issue reference "--approved"`. An issue ID never starts with `-`, so no valid command line tells the two apart, and the contract (IDs for arguments that take an ID) holds under both.

Other probes, run by me with the worktree build in a scratch registry (B1, B1.1, B2):

- `note --by dev ""`, `update --title X ""`, `show ""`, `dep add B1 ""`, `add --parent ""`, `add T --dep B1 ""`, `--json show ""`, `show -- ""`: all print `B1 B1.1 B2`. `note --by dev B` prints the same three.
- `list --status ""` prints `proposed open claimed review closed all`; `list --sort ""` prints `oldest newest`; `dep ""` prints `add rm`; `completion ""` prints `bash zsh fish powershell`.
- `""` and `--json ""` print every command plus `help`; `help ""` prints every command; `-` prints `--json --help -h --version`; `claim -` prints `--by --force --help -h`; `add T --dep B1 -` prints the options of `add`.
- `review B1 --summary ""` and `note B1 ""` print nothing (text arguments).
- `blt note --by dev B2 hello` prints `noted B2`. `blt completion tcsh` exits 2 with `unknown shell "tcsh"; expected bash|zsh|fish|powershell`. Outside a project, `__complete 1 show ""` prints nothing and exits 0.
- `install.ps1`, `install.sh` and `packaging/homebrew/formula.sh` contain no `profile`, `bashrc` or `zshrc` (grep exit 1).
- `blt tree B19` lists no subtasks.

## Not verified

- Autoloading of `~/.local/share/bash-completion/completions/blt` by an interactive bash. The bash-completion package is still not installed here (`/usr/share/bash-completion/bash_completion` is missing). To confirm: install bash-completion, write the file under a scratch `HOME`, and press Tab after `blt show ` in a new interactive bash. The README states that the package is required.
- Interactive Tab behaviour in zsh and PowerShell beyond the probes (the zsh test stubs `compadd`; the PowerShell test uses `TabExpansion2`).
