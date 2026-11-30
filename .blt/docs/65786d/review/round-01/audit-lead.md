# Audit: B19, round 01 (lead)

## Verdict

changes needed

## Code state

The `Code:` line from `blt-crew` says the handoff fingerprint matches the current code state. The audited code is HEAD `1b271b374eee4216e0bd0694d93458f037bccc12` with diff `d9dace5a8ce0` and untracked `e69de29bb2d1`.

## Findings

### lead-1 (P2) ID completion is selected by command, not by the ID argument

- Where: `src/commands.rs:1744-1758`, with generated dispatch at `src/commands.rs:1829-1833`, `1862-1866`, `1914-1917`, and `1963-1971`.
- Problem: `completion_id_commands` marks a command when any argument has `TextKind::Id`, then all four generated scripts offer registry IDs for every non-option argument of that command. The generated scripts do not track the positional index or the option whose value is being completed. This offers issue IDs for free text such as an `add` title or `--body`, and for the `note` text argument.
- Reproduce: In a temporary initialized registry containing `B1` and `B2`, source the generated Bash script, set `COMP_WORDS=(blt note B1 "")` and `COMP_CWORD=3`, then call `_blt_completion`. `COMPREPLY` is `B1 B2`. `COMP_WORDS=(blt add --body "")` also returns `B1 B2`.
- Expected: Offer registry IDs only at arguments declared as `TextKind::Id` or `TextList(TextKind::Id)`. `note` text, the `add` title, and `add --body` must not use the issue-ID provider.

### lead-2 (P2) Fish attaches dependency actions to help options

- Where: `src/commands.rs:1893-1903`.
- Problem: The `find` predicate treats `--help` and `-h` as matching any argument with no CLI option. For `dep`, the first positional argument is the enum `add|rm`, so the generated help-option lines incorrectly carry `-a 'add rm'`.
- Reproduce: `target/debug/blt completion fish | grep "__fish_seen_subcommand_from dep.*-a"` prints `complete` lines for `-l help` and `-s h`, each with `-a 'add rm'`.
- Expected: `--help` and `-h` are boolean options with no value suggestions. `add|rm` should be offered only for the first positional argument of `dep`.

### lead-3 (P2) Completion tests do not protect complete metadata or runtime behavior

- Where: `tests/cli.rs:6949-6970`.
- Problem: The test checks one command substring, one option substring, unqualified status words, and the text of the ID lookup command. It does not assert the complete command and option sets, that status values are attached to the status argument, or that the generated dispatch actually invokes the ID provider.
- Reproduce: In isolated copies, each of these plausible mutants passed `completion_scripts_cover_shells_commands_options_and_ids` with exit 0. Replacing `STATUS_VALUES` entry `"all"` with `"all-broken"`, filtering `mcp` out of `completion_command_names`, replacing the Bash ID dispatch list with an empty list, and replacing `names.extend(["--help", "-h"])` with `names.extend(["--help"])` all survived. The installer-path mutant failed its installer test, so that test does exercise its asserted paths.
- Expected: The completion test must enumerate every command and every parser option for every shell, assert status values in the `list --status` value branch, and execute a shell completion probe that proves a registry ID is returned for an ID argument and not for a text argument.

### lead-4 (P2) README completion instructions are not covered by tests

- Where: `README.md:62-93`; no test currently asserts this section.
- Problem: The required documentation can be removed without a test failure. In an isolated copy, removing the PowerShell setup sentence and command still allowed the complete `cargo test --locked` suite to pass, 47 integration tests and all unit and doctests.
- Reproduce: Replace `Add this line to \`$PROFILE\` for PowerShell:` in the README with an unrelated heading, then run `cargo test --locked`.
- Expected: A documentation test must assert the four shell names, the Bash and Fish installer paths, the Zsh startup line, and the PowerShell profile line required by B19.

## Verified claims

- Fresh `cargo fmt --check` passed.
- Fresh `cargo clippy --locked --all-targets -- -D warnings` passed.
- Fresh `cargo test --locked` passed 11 unit tests, 47 integration tests, and 0 doctests.
- `blt completion bash|zsh|fish|powershell` generates output with the expected shell registration marker. The generated status branches contain `proposed`, `open`, `claimed`, `review`, `closed`, and `all`. The generated scripts contain `blt list --status all` for dynamic lookup.
- `completion_option_names` obtains options from `option_table`, which is also used by the parser and per-command help. `completion_command_names` obtains commands from `COMMANDS` and adds `completion`.
- `sh -n install.sh` passed. The installer test passed for Bash and Fish placement and for leaving `.bashrc`, `.zshrc`, `config.fish`, and the PowerShell profile untouched.
- The README currently documents all four shells, both installed completion paths, one-off Bash and Fish setup, and the Zsh and PowerShell configuration lines.
- The generated Bash script passed `bash -n`.
- `blt tree B19` has no subtasks outside the issue contract.

## Not verified

- Zsh, Fish, and PowerShell runtime parsing and completion behavior could not be executed because `zsh`, `fish`, and `pwsh` are unavailable in the audit environment. Their generated text was inspected. The Bash runtime probe is covered by lead-1.
- Automatic loading of the installed Bash and Fish files by the host shell packages was not exercised. The installer test verifies the required paths and untouched startup files.
