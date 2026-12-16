# Audit: B157, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `b19c6a7374664ee89cd2dd25374d0a289cf2ea87`,
diff `50d0576a0d95`, untracked `e69de29bb2d1`. The diff from the merge base
has six files and no product Rust changes. `git status` in the worktree
showed the same six files after the probes.

## Findings

### lead-1 (P1) Updating or removing an alias deletes other files

- Kind: normal use
- Where: `loop/install.sh:128-139`, `181-197`
- Problem: The installer knows it made the `SKILL.md`, not the whole
  directory. It deletes the whole directory.
- Reproduce: Install `--claude --alias=bl` in a new home. Add
  `.claude/skills/bl/personal-note.txt`. Reinstall with the same alias.
  The command exits 0 and the note is gone. Add the note again and
  run `--claude --remove-alias`; the note is gone again.
- Expected: Update or remove only files made by the installer. Leave
  other files in place.

### lead-2 (P1) An install failure can leave no working alias

- Kind: forced failure
- Where: `loop/install.sh:112-124`, `143-162`, `181-197`
- Problem: The installer deletes the old alias before the new one is
  ready. It also starts writing `blt-loop` before it knows the source
  `SKILL.md` is usable.
- Reproduce: Install `--claude --alias=bl`. Put a `mkdir` stub on `PATH`
  that fails only for the new `skills/short` directory. Run
  `--claude --alias=short`. It exits 73 and both aliases are absent.
  With a missing or unreadable source `SKILL.md` the install exits 2
  after it creates a partial `blt-loop` skill. With an empty source
  `SKILL.md` it exits 0 and installs an alias with no `allowed-tools`.
- Expected: An unusable source or a failed install leaves the old
  working files in place. A fresh install leaves no partial skill.
  Never report success for a broken alias.

### lead-3 (P1) A late name refusal leaves install changes

- Kind: forced failure
- Where: `loop/install.sh:81-93`, `192-197`, `307-310`, `368-380`
- Problem: A name can pass the first check, then be refused after writes
  to more than one skill root.
- Reproduce: In a new home run `--alias=bl`. Use an `install` stub that
  puts a foreign `.agents/skills/bl/SKILL.md` in place at the first
  file copy after the first check, then runs the real `install`. The
  installer exits 1 with `Next:` but leaves the Claude Code alias and
  both the Claude Code and Codex/Devin `blt-loop` skills.
- Expected: If another writer takes the name, a refusal leaves only
  that writer's changes. No partial install is left.

### lead-4 (P1) PowerShell writes files for invalid or taken names

- Kind: normal use
- Where: `install.ps1:9-27`, `82-109`
- Problem: The name check ignores case, treats an empty name as absent,
  and does not check for another installed skill before writing.
- Reproduce: Run `install.ps1` with a local release fixture and
  `-Alias Bad`, an explicit empty string, or a name ending in a line
  break. It exits 0 and writes `blt.exe` and `loop/`. Put a foreign
  `other` skill in `.claude/skills` and run `-Alias other`: the same
  files are written. Running the printed `sh` step in that home then
  refuses `other` and leaves the files from the first step.
- Expected: Detect invalid or taken names before either install step
  writes files. Exit nonzero and print `Next:`.

### lead-5 (P1) Name checks miss Devin commands and installed skills

- Kind: normal use
- Where: `loop/install.sh:14-16`, `63-93`; `install.sh:108-117`
- Problem: The list for Codex and Devin misses Devin's `/copy`. The
  directory check misses Devin's global skill path.
- Reproduce: The local Devin CLI command guide lists `/copy` under
  Utilities. Run `loop/install.sh --codex --alias=copy`; it exits 0
  and installs the alias. In a separate home put a valid `other`
  skill in `~/.config/devin/skills/other`. `devin skills show other`
  finds it there. `loop/install.sh --codex --alias=other` still exits
  0 and installs a second `other` in `~/.agents/skills`.
- Expected: Refuse both names with `Next:` and no writes. Check the
  built-in commands and installed skill paths of the agents served.

### lead-6 (P1) Uninstall skips alias validation

- Kind: normal use
- Where: `loop/install.sh:264-269`, `280-310`
- Problem: `--uninstall` runs before any name check.
- Reproduce: Install `--claude --alias=bl`, then run `--claude
  --uninstall --alias=loop`. It exits 0 and removes the skill and alias.
- Expected: Refuse a name the installer cannot use, with `Next:`
  and no file changes. An uninstall that takes no alias still works.

### lead-7 (P2) The alias logic is not in Rust

- Kind: normal use
- Where: `blt show B157`; `loop/install.sh`, `install.sh`, `install.ps1`
- Problem: The contract says the change is in the Rust code after
  B129. The scripts implement the feature and duplicate name checks.
- Reproduce: `git diff --name-only "$(git merge-base main HEAD)"` in
  the B157 worktree lists the scripts, both README files, and
  `tests/cli.rs`. No product Rust file changes.
- Expected: Put the alias behavior in Rust. The install entry points
  use that behavior. Keep `blt-loop` as the product name.

### lead-8 (P2) Tests miss two required no-write cases

- Kind: normal use
- Where: `tests/cli.rs:24487-24500`, `25287`; `install.sh:111-118`;
  `loop/install.sh:169-179`
- Problem: The tests miss a new alias made without an alias option
  and an install that writes files before refusing a taken name.
- Reproduce: In a source copy, make the no-option branch create an
  `unasked` alias. Both `loop_install_and_uninstall` and
  `release_scripts_trust_only_published_checksums` still pass. In a
  separate copy, skip only the foreign-skill check in `install.sh`.
  The release installer test still passes.
- Expected: Tests assert that a fresh install without an alias option
  makes no alias, and that a taken name passed to the release installer
  changes no files. Both mutants fail.

## Verified claims

- Stable and 1.89: `cargo test --locked --quiet` and
  `cargo +1.89 test --locked --quiet` each pass (576 passed, 1 ignored).
  `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets -- -D warnings`, both `sh -n`
  checks and `git diff --check` all exit 0.
- `tests/cli.rs:25625-25792` checks the four skill roots (including a
  custom Claude Code path), the one-file alias, matching `allowed-tools`,
  the same-arguments and relative-path lines, explicit and implicit
  refresh, rename, and removal. `devin skills show bl` finds the alias
  in a separate home. This checks the installed instruction, not a
  live model turn. `tests/cli.rs:25798-25855` checks refusal and the
  unchanged tree for the names in that test.
- `tests/cli.rs:24487-24549` checks shell release forwarding and an
  early built-in refusal. A local fixture run of `install.ps1` forwards
  a valid `bl` to the Git Bash step and refuses `loop` before writing.
  The remaining PowerShell refusal claims fail as in lead-4.
- Existing installer tests pass without an alias option; they do not
  prove that no alias was created (lead-8). `README.md:30-37`,
  `132-166` and `loop/README.md:690-725` name the options.
  The handoff has no contract note to check.
- Files (missing, unreadable, foreign, empty): checked by a probe.
  All four kinds at the alias target were refused without a new path.
  A dangling target symlink was also refused. Source file errors and
  extra files in an alias directory expose lead-1 and lead-2.
- Tool failure in the middle: checked by a probe. The `mkdir` failure
  loses the old alias (lead-2).
- Parallel work: checked by a probe for a competing write to a skill
  root (lead-3). Other loops and changes to `main` do not share these
  install paths.
- Repository layouts (submodules, nested checkouts, renames, old
  history): not used here, because the installer reads its source
  files and checks for `git` on `PATH`. It does not query Git.
- System: checked by a probe on Linux with `git 2.43.0`, long paths
  with spaces, and PowerShell 7.6.4 for the Windows installer script.
  All four aliases installed in the long path. Native macOS,
  Windows, other Git versions, and case-insensitive filesystems were
  not used here; those environments were not available locally.
- Repeat or stop: checked by a probe. After the forced failure in
  lead-2, retry installs the new alias. Retry does not undo the loss
  from the failed run.
- Mutants killed in a source copy: omit one skill root, replace
  `$ARGUMENTS` with fixed arguments, change `allowed-tools`, accept a
  long name, accept a built-in name, skip the foreign-skill check in
  the skill installer, omit `Next:`, skip refresh, skip removal, drop
  release alias forwarding, and skip release built-in validation.
  The matching tests fail at assertions, not at build time.
- Mutants that survive: create an alias without an option (with or
  without refresh), and skip the foreign-skill guard in the release
  shell installer (lead-8). No mutants for the README or Rust location
  rule, which are checked directly. PowerShell uses the local fixture
  probe; there is no PowerShell install test to run a mutant against.

## Not verified

- Live alias invocation with a model in each agent. There was no
  model call; running the same alias with the same arguments in each
  client would check its dispatch and prompt expansion.
- Native Windows PowerShell 5.1 and macOS install runs; run on those
  systems to check native path and filesystem behavior. The PowerShell
  results here use the real script and cmdlets on Linux with a local
  release fixture in place of the downloads.
