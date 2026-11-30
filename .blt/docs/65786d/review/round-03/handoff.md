# Handoff: B19, round 03

## Summary

D1 and D3 add engine cases to `completion_offers_ids_only_for_id_arguments`; both required mutants now fail them. D2 adds zsh and fish probes next to the bash and PowerShell probes; neither shell is installed on this machine, so both probes skipped and their mutants were not run (see Disputed). D4 removed the stale B19 hunks from the main checkout and left every other hunk byte-for-byte as it was; no commit or integration was made, because nobody asked for a commit in this session. The code stays in the linked worktree `/config/workspace/Billet-b19` (branch `b19-shell-completion`, still uncommitted on `85142e9`). The engine, scripts, installer, README and SPEC are unchanged since round 02.

## Changes

- D1 (`/config/workspace/Billet-b19/tests/cli.rs`): new table cases `add --dep B1 B2 ""` and `add Title --dep B1 B2 B1.1 ""` (all IDs), and an assertion that `add Title --dep B1 B2 -` gives the same candidates as `add -`.
- D3 (`tests/cli.rs`): new table cases `dep -- add ""` (all IDs) and `show -- B1 ""` (nothing).
- D2 (`tests/cli.rs`): new tests `zsh_completion_script_completes_in_zsh` and `fish_completion_script_completes_in_fish`, plus helpers `bracketed_results` (the bracketed-line parser the PowerShell probe already had inline, now shared by all three probes) and `assert_shell_probe`. Each probe runs the generated script in a non-interactive shell with the built `blt` first on PATH and completes `blt `, `blt show `, `blt dep ` and `blt note B1 `, asserting commands, IDs, `add rm`, and no IDs. Each prints `<shell> is not installed; skipping ...` and returns when the shell is not on PATH.
  - zsh: `zsh -f -c`. It stubs `compdef`, and defines a `compadd` function that expands `-a` array names (`${(@P)name}`) and otherwise prints its arguments as given. It then evals `blt completion zsh`, sets `words`/`CURRENT` and calls `_blt`. With the mutant `compadd candidates`, the stub prints the literal word `candidates`.
  - fish: `fish --no-config -c`, `blt completion fish | source`, then `complete --do-complete '<line>'` with descriptions stripped. `XDG_CONFIG_HOME` and `XDG_DATA_HOME` point into the test directory.
- D4 (main checkout `/config/workspace/Billet`). Removed hunks:
  - `install.sh`: all of its diff: the two `"$binary" completion bash|fish` generation lines and the 9 lines that install into `~/.local/share/bash-completion/completions` and `~/.config/fish/completions`. The file is now identical to `HEAD`.
  - `src/commands.rs`: the `if cmd == "completion" { return cmd_completion(&tail); }` dispatch in `run_inner`, and the whole `fn cmd_completion` stub.
  - `tests/cli.rs`: the test `completion_scripts_cover_shells_commands_options_and_ids`, the `.env("HOME", d.join("home"))` line, and the 12 completion-file and startup-file asserts in `release_scripts_trust_only_published_checksums`.
  - `README.md`: the `### Shell completion` section (33 lines), and `blt completion SHELL` in the command reference.
  - `SPEC.md`: contained no completion text; unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | Cases at `tests/cli.rs:7580` and `tests/cli.rs:7582`, compared by the loop assertion at `tests/cli.rs:7616`. The option case is at `tests/cli.rs:7630`. `cargo test --locked` passes. Mutant `Arity::Many if values == 0 =>` (applied with `sed`, then restored; `cmp` with the saved copy is identical): `cargo test --locked --test cli completion_offers_ids_only_for_id_arguments` → `panicked at tests/cli.rs:7616:9`, `left: []`, `right: ["B1", "B1.1", "B2"]`, `test result: FAILED`. |
| D2 | Tests `tests/cli.rs:7859` (zsh) and `tests/cli.rs:7904` (fish); shared assertions are in `assert_shell_probe` (`tests/cli.rs:7839`). Installed shells: `bash` (`/usr/bin/bash`) and `pwsh` (`/config/.local/bin/pwsh`). `zsh` and `fish` are not installed (`which zsh fish` prints nothing). `cargo test --locked --test cli -- --nocapture zsh_completion fish_completion` → `zsh is not installed; skipping the zsh completion probe`, `fish is not installed; skipping the fish completion probe`, `2 passed`. **Not verified**: the probes have never run in a real zsh or fish, and the `compadd candidates` and `set -e tokens[1]` mutants were not run. |
| D3 | Cases at `tests/cli.rs:7613` and `tests/cli.rs:7614`, compared at `tests/cli.rs:7616`. Mutant without `taken += 1;` in the `if literal` branch (applied with a script, then restored and checked with `cmp`): same test → `panicked at tests/cli.rs:7616:9`, `left: ["add", "rm"]`, `right: ["B1", "B1.1", "B2"]`, `test result: FAILED`. |
| D4 | Before the edit I saved `git diff` of the five files. Then, for `README.md`, `src/commands.rs` and `tests/cli.rs`, I rebuilt each pre-edit file (`git show HEAD:file` plus `patch` with the saved diff) and ran `diff` against the current file. The only differences are the lines listed under Changes. `git diff -- install.sh src/commands.rs tests/cli.rs README.md SPEC.md \| grep -i complet` prints nothing. `git diff --stat -- install.sh` is empty. `SPEC.md` was not touched. |

## Checks run

In `/config/workspace/Billet-b19`, after the last edit:

- `cargo fmt`: no remaining changes.
- `cargo clippy --locked --all-targets -- -D warnings`: `Finished`, no warnings.
- `cargo test --locked`: exit 0; `11 passed`, `55 passed`, plus two empty suites, `0 failed`.

In the main checkout I did not run a build or tests. The leftover changes there belong to other issues, and B19 only removed lines from them.

## Disputed

- D2 "Done when", which asks for the probes to run and pass with zsh and fish, and to fail for the two mutants: **not met on this machine**. Neither shell is installed and there is no root access. I tried to download the `zsh` and `fish` Debian packages with `apt-get download` and extract them into the project's `tmp/` to run them without installing. The session's permission guard refused that step, and I did not work around it; the downloaded files were deleted. So the probes and the zsh `#compdef` observation the lead allowed have not run. A person with zsh and fish installed needs to run `cargo test --locked --test cli zsh_completion fish_completion`, plus the two mutants.
- D4 "Nothing in the main checkout blocks `git merge --ff-only`": the B19 leftovers are gone, but the main checkout still has uncommitted changes from other issues in `README.md`, `SPEC.md`, `src/commands.rs` and `tests/cli.rs`. The B19 branch also changes these files. As long as those changes stay uncommitted, git refuses the merge ("local changes would be overwritten"). Removing them is outside B19's scope, so a person has to commit those issues' work or set it aside first. The commit on `b19-shell-completion`, `git rebase main` and `git merge --ff-only` were not done: AGENTS.md and D4 allow a commit only when a person asks.

## Unrelated problems recorded

None.

Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff b20afc04edca untracked 276efa290c03
