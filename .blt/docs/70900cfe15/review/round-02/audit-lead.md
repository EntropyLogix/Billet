# Audit: B157, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `b19c6a7374664ee89cd2dd25374d0a289cf2ea87`,
diff `feee71638d5a`, untracked `d50fec6cafd9`. I read the diff from
the base, including `src/loop/skill.rs`. Worktree status stayed the
same after the probes.

## Findings

### lead-1 (P1) The shell release installer writes files on late refusal

- Kind: forced failure
- Where: `install.sh:119-129`, `132-165`, `169-180`.
- Problem: The first check can pass and the skill install can still
  refuse the alias. By then the release installer has replaced `blt`
  and written completions and the release copy of `loop`. It exits 0.
- Reproduce: Use a local release with a `blt` fixture that writes a
  foreign `.agents/skills/late/SKILL.md` when asked for the Bash
  completion, after the first alias check. Start with an old `blt` and
  run `install.sh --version 9.9.9 --dir DIR --alias late`. The probe
  printed `refusing alias "late"` and `Next:`, exited 0, kept the
  foreign skill, and still replaced `blt` and wrote the other files.
- Expected: Exit nonzero with `Next:`. Keep the old install state and
  the foreign skill.

### lead-2 (P1) PowerShell can change the name before checking it

- Kind: normal use
- Where: `install.ps1:81-104`, `107-111`, `132-134`.
- Problem: Legacy native argument passing strips literal quotes from
  the input sent to Rust. The install writes files and puts the
  original, invalid name in the Git Bash command.
- Reproduce: On `pwsh` 7.6.4, set
  `$PSNativeCommandArgumentPassing = 'Legacy'` and run `install.ps1`
  against a local release with `-Alias '"bl"'`. The probe exited 0,
  replaced the old `blt.exe`, wrote `loop/`, and printed
  `--alias='"bl"'`. The same input with `Standard` exited 1 with
  `Next:` and kept the old files.
- Expected: Both modes refuse the original name with `Next:` and no
  writes to the install state.

### lead-3 (P1) A failed command link leaves the new alias installed

- Kind: forced failure
- Where: `loop/install.sh:38-44`, `69-70`, `211-212`;
  `src/loop/skill.rs:1301-1309`.
- Problem: The skill install is final before the script makes the
  `blt-loop` command link. If that write fails, the script exits 1 but
  the old alias is gone and the new one is in place.
- Reproduce: Install with `loop/install.sh --claude --alias=old`.
  Create a plain file at `BLOCKED`. Run
  `loop/install.sh --claude --alias=new --bin=BLOCKED`. The probe
  exited 1 at `mkdir`; `old/SKILL.md` was gone and `new/SKILL.md`
  existed. The file at `BLOCKED` stayed.
- Expected: A failed install keeps the old skill, alias, and command
  link. It does not add the new alias.

### lead-4 (P1) The installer misses the Devin global path in use

- Kind: normal use
- Where: `src/loop/skill.rs:400-408`, `456-460`.
- Problem: The check uses fixed paths under `HOME`. It misses a
  foreign skill that Devin loads from `XDG_CONFIG_HOME`.
- Reproduce: Set `XDG_CONFIG_HOME` to a new directory and put a valid
  skill named `taken` in `devin/skills/taken/` under it. The probe ran
  `devin skills --process-model in-process show taken` and saw the
  foreign skill. `loop/install.sh --codex --alias=taken` then exited 0
  and installed a second `taken` skill.
- Expected: Refuse the name with `Next:` and no install writes.

### lead-5 (P1) The installer accepts the Devin built-in `btw`

- Kind: normal use
- Where: `src/loop/skill.rs:83-153`, `440-449`.
- Problem: Devin lists `/btw` as a built-in slash command in its
  Commands guide. The check for Devin does not include `btw`.
- Reproduce: In a fresh home, run
  `loop/install.sh --codex --alias=btw`. The probe exited 0 and wrote
  `.agents/skills/btw/SKILL.md`.
- Expected: Refuse `btw` for Devin with `Next:` and no install writes.

### lead-6 (P1) No-alias uninstall now needs `blt` on `PATH`

- Kind: normal use
- Where: `loop/install.sh:92-113`, `160-168`.
- Problem: Uninstall from a checkout looks for a matching tool pair
  before it removes anything. It no longer works after `blt` has
  been removed from `PATH`.
- Reproduce: Install from a checkout with `--claude` and no alias.
  Set `PATH=/usr/bin:/bin` on a host with no `blt` there. Run
  `loop/install.sh --claude --uninstall`. The probe exited 1 with
  `blt-loop: blt is not on PATH` and kept the skill. The base script
  ran with the same `PATH` and removed the skill and command link.
- Expected: Uninstall with no alias still removes the skill and link
  when the installer from a checkout is run after `blt` leaves `PATH`.

## Verified claims

- D1: A probe kept notes next to the alias through update, rename,
  `--remove-alias`, and `--uninstall`. Empty old alias directories
  went away. `tests/cli.rs:25777-25891` checks these cases.
- D2: Probes kept the full tree with missing, empty, and unreadable
  source and with a write blocked by permissions. Retry worked. A
  probe put a foreign skill in place during staging and the direct
  skill installer restored the tree and kept that skill. The tests
  check these cases at `tests/cli.rs:26017-26180` and
  `src/loop/skill.rs:1607-1643`. The release and link cases still
  fail (`lead-1`, `lead-3`).
- D3: A PowerShell probe with `Standard` refused empty, uppercase,
  line-break, built-in, and taken names with `Next:` and did not
  change the install state. `tests/cli.rs:26321-26355` also checks
  the valid name in the Git Bash command. A shell probe confirmed
  uninstall refuses an invalid alias before writes. The `Legacy`
  path fails (`lead-2`), and the old no-alias uninstall has a
  regression (`lead-6`).
- D4: A probe confirmed `--codex --alias=copy` refuses before writes.
  The tests check the two fixed Devin paths and `Next:`
  (`tests/cli.rs:25944-25969`). These paths and the built-in list miss
  real cases (`lead-4`, `lead-5`).
- D5: The diff shows Rust name checks, alias file creation, refresh,
  and removal via `__skill`. Both release scripts use its check; the
  skill installer calls it for install and removal. A probe checked
  all four skill roots, equal `allowed-tools`, the same-arguments
  text, and the link to `../blt-loop/SKILL.md`. The README and loop
  guide name the option; the product command stays `blt-loop`.
- D6: Probes found no new alias on a clean no-alias install or two
  no-alias release installs. A release refused for a pre-existing
  foreign skill wrote nothing. `tests/cli.rs:24498-24576` and
  `25432-25442` check these cases.
- No contract notes are listed. I used the handoff and previous
  decision; `blt-loop status B157` listed no other auditor reports.
- No mutants: the behavior points above were checked by probes. The
  check of where the code lives and the guide text need no mutant.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked
  --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`,
  `cargo +1.89 test --locked --quiet`, both `sh -n` checks, and
  `git diff --check` passed. Each test run passed 14 lib, 47 loop,
  498 CLI, and 22 prompt tests (1 CLI test ignored). `pwsh` 7.6.4
  was on `PATH`, so the PowerShell test did not skip for lack of it.

## Not verified

- Native Windows PowerShell 5.1, Git Bash on Windows, and macOS
  installs were not run. The PowerShell argument bug was reproduced
  in `Legacy` mode on Linux.
- No live model call from an alias was run. The probes checked the
  installed skill text and tools, not agent use of the prompt.
- For `--alias=true`, PyYAML read `name: true` as a bool, but the
  installed Devin CLI still loaded `/true`. Whether another agent
  fails to load it needs a local load test for that agent.
