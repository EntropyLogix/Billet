# Audit: B124, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `43ce80f`, diff `a4a238707307`, no untracked files.
The diff from `main` changes only `loop/SKILL.md` and `tests/cli.rs`.

## Findings

### lead-1 (P2) The fallback path can split at a space

- Where: `loop/SKILL.md:11-16`; `loop/install.sh:5,59-63`.
- Problem: The installer can put a Claude Code skill in a path with spaces.
  The new form tells the agent to put that path in the shell command with
  no quotes. The shell tries to run only the part before the first space,
  so the form runs blt-loop zero times.
- Reproduce: In a fresh scratch directory, install with `sh loop/install.sh
  --claude`, a fresh `HOME` and an absolute `CLAUDE_CONFIG_DIR` ending in
  `claude config`. In a shell with no `blt-loop` on `PATH`, use the form
  from the installed `SKILL.md` with its Claude Code path and `ARGS` set
  to `flow`. Both `/bin/sh` and `/bin/bash` exit `127`. With the fallback
  executable path in quotes, the same commands print the flow table and
  exit `0`.
- Expected: The form runs the installed fallback once, even when its path
  has spaces. The default home paths still work.

## Verified claims

- `loop/SKILL.md:8-21` gives one `command -v` form, lists all four paths
  and warns against `||`. A probe ran 32 cases with `/bin/sh` and
  `/bin/bash`: all four default paths, with and without blt-loop on
  `PATH`, with no arguments or with `receive 2` and a nonzero stub exit.
  Each case made one call with the same arguments and exit code. The
  custom Claude Code path needs the change in `lead-1`.
- `tests/cli.rs:16892-16897` reads the skill and checks that no `||`
  remains after removing the warning. `tests/cli.rs:21106-21121` checks
  the installed text for a custom Claude Code path. Both tests passed
  in both suite runs. No mutant: these tests check text, and the shell
  form was checked by a probe.
- `cargo fmt --all -- --check`, `cargo clippy --quiet --locked
  --all-targets -- -D warnings` and `git diff --check` passed.
  `cargo test --quiet --locked --lib --test cli` and `cargo +1.89 test
  --quiet --locked` each passed 13 library tests and 321 CLI tests.
- `blt show B124` lists no contract notes; the handoff lists none.

## Not verified

None.
