# Audit: B157, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 0207bf95d148 untracked 3ac11044e7cc`. Read the diff from the base and the new `src/loop/skill.rs`. The probes ran in fresh directories under `tmp/`. `git status --short` showed no code changes from the probes.

## Findings

### lead-1 (P1) Late refusal loses old release links

- Kind: forced failure
- Where: `install.sh:52-76`, `204-208`, `249-263`; `tests/cli.rs:24921-24966`.
- Problem: The backup follows symlinks. For a link to a directory, `cp -p` fails, but `backup_path` reports success. On refusal, rollback removes the release copy and cannot restore its link. A link to the old `blt` file becomes a plain file.
- Reproduce: Use the local archive and late conflict setup in `release_install_alias_late_refusal_keeps_old_state`. Before the second run, move the old `blt` and `share/blt/loop` to other paths and link them back. Set `--alias late`. The installer exits 1. The release link is gone and `blt` is no longer a link. The foreign skill stays.
- Expected: On refusal, keep the old links and their targets, keep the foreign skill, and end with `Next:`. If a backup fails, stop before replacing old files.

### lead-2 (P1) Repeat uninstall fails without blt on PATH

- Kind: normal use
- Where: `loop/install.sh:124-183`, `222-232`; base `loop/install.sh:125-135`.
- Problem: After uninstall removes the last skill, the script finds no binary. With no alias option it exits 1 on a repeat, where the base exits 0.
- Reproduce: Install from a checkout, take `blt` and `blt-loop` off `PATH`, then run `loop/install.sh --uninstall` twice in the same home. The first run succeeds. The second says `no blt-loop program is available to uninstall` and exits 1. The base returns 0 in that same state.
- Expected: The second uninstall without an alias exits 0 and changes no files.

### lead-3 (P1) Devin's built-in goal name is allowed

- Kind: normal use
- Where: `src/loop/skill.rs:83-154`, `478-488`.
- Problem: The list does not include `goal`. Devin's local release notes (`changelog/stable.mdx:245`, `266`) list `/goal` as a built-in command.
- Reproduce: In a fresh home, run `loop/install.sh --codex --alias=goal`. It exits 0 and makes `.agents/skills/goal/SKILL.md`.
- Expected: Refuse `goal` as a Devin built-in, print `Next:`, and change no files.

### lead-4 (P1) Devin skills outside the checked roots do not block an alias

- Kind: normal use
- Where: `src/loop/skill.rs:427-451`, `494-498`.
- Problem: The name check misses skills that Devin lists from the current project and the Windsurf global skill root.
- Reproduce: In a new git project, put a skill at `.agents/skills/team-tool/SKILL.md`. In the test home, put one at `~/.codeium/windsurf/skills/global-tool/SKILL.md`. `devin skills list` lists both. Run `loop/install.sh --codex --alias=team-tool` and `loop/install.sh --codex --alias=global-tool` from that project. Each exits 0 and puts the named alias in the home skill root.
- Expected: Refuse both names with `Next:` and change no files. Check the active project and global roots, not unrelated projects.

## Verified claims

- Round 02 D1: `tests/cli.rs:24935-24966` checks the old trees, link target, marker and foreign skill. A local release probe with plain files agrees. The probe with old links fails; see `lead-1`.
- D2: `tests/cli.rs:26627-26718` checks both PowerShell modes. A local archive probe on PowerShell 7.6.4 got exit 1 and `Next:` for `"bl"` before writes. Both modes accepted `bl` and printed `--alias='bl'` for Git Bash.
- D3: `tests/cli.rs:26387-26421` checks the old tree, link and alias, then retries. A probe with a plain file as `--bin` kept the tree and link; retry at a directory installed the new alias and link.
- D4: `tests/cli.rs:26144-26169` checks exit, text and unchanged trees. A probe refused both the Devin and cognition names under a custom `XDG_CONFIG_HOME` without writes. Other skill roots are missed; see `lead-4`.
- D5: `tests/cli.rs:26044-26059`, `26081-26085` checks `btw`, `Next:` and no writes. A probe agreed. The list still misses `goal`; see `lead-3`.
- D6: `tests/cli.rs:26455-26478` checks invalid alias refusal and one uninstall. A probe agreed for both and found the repeat failure in `lead-2`.
- Alias files: `tests/cli.rs:25842-25954`, `25956-26024` checks the four skill roots, the call text and argument placeholder, `allowed-tools`, refresh, rename and removal. A probe found only `blt-loop` on a clean no-alias install and checked all four alias files, the relative target, argument text, refresh, rename and removal.
- `README.md:125-167` and `loop/README.md:713-725` name the option, refresh and removal. The normal instructions keep the name `blt-loop`. No contract note IDs were listed or missing.
- No mutants: probes checked D1-D6 and the alias files. Text and README points need none.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet` all exited 0. Each test run passed 585 tests and ignored 1. `sh -n install.sh`, `sh -n loop/install.sh`, and `git diff --check` also exited 0.

## Not verified

- Native Windows PowerShell 5.1, the Git Bash install on Windows, and macOS. Run the release install on those platforms to check them.
- A live alias call in each agent. The test and probe check the installed text and path, not a model response.
