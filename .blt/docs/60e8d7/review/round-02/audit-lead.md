# Audit: B78, round 02 (lead)

## Verdict

accepted

1 finding (P3: 1), rejected in the decision.

## Code state

`blt-loop audit B78` printed `Code: matches the handoff (HEAD 8fc26941b12266b1b36b73d7dd0b3638635ad41e diff ac708355d6d3 untracked e69de29bb2d1)`. The work is not committed: `git status --short` in `/config/workspace/Billet-b78` lists `Cargo.lock`, `Cargo.toml`, `README.md`, `SPEC.md`, `packaging/check-release.sh`, `packaging/release.sh`, `tests/cli.rs`, no new files. I read it as `git diff` against `8fc2694` (`main`). Mutants ran only in a copy (`/config/workspace/Billet/tmp/b78-r02-lead`, deleted).

## Findings

### lead-1 (P3) No test pins the default stop message of `ask`

- Where: `packaging/release.sh:22` (changed in this round: `fail "${2:-stopped: $1 not confirmed}"`).
- Problem: with the mutant `fail "$2"`, a no to any question other than the publish question prints only `release: ` and exits 1. `cargo test --locked --test cli release_` in the copy: 16 passed, so no test sees it. `grep -n 'not confirmed' tests/cli.rs` finds only `tests/cli.rs:18491`, a negative assertion; the message had no test before this work either.
- Reproduce: in a copy, change line 22 to `fail "$2"`; run `cargo test --locked -q --test cli release_`.
- Expected: a test that answers no to another question (for example `Push main and vX to origin?`) sees `release: stopped: ... not confirmed`.

## Verified claims

Gates, run in the worktree:

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: no output, exit 0.
- `cargo test --locked -q`: 210 passed in `cli`, 11 in another target, 0 failed.
- `cargo publish --dry-run --locked --allow-dirty -q`: exit 0. `cargo package --list --locked --allow-dirty`: only `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml(.orig)`, `LICENSE`, `README.md`, `SPEC.md`, `licenses/*`, `src/*`.

Previous decision (round 01):

- D1: `release_script_publishes_only_after_a_yes` (`tests/cli.rs:18397`) answers `n` only to `Publish vX to crates.io?` through `run_answering`; it asserts exit 1, the stop message, no `Next:`, no `cargo publish`, calls end with `gh release view vX`, no `gh release delete`, tag kept here and on origin (read). Mutant from the decision (the `ask` lines moved after `cargo publish --locked || fail ...`): killed, `release_script_publishes_only_after_a_yes` panics at `tests/cli.rs:18412`. Done.
- D2: the `git-log` stub logs `git fetch`; a run with a token sees `gh auth status\ngit fetch --quiet origin main\ncargo fmt --check\n`, the no-token run sees `gh auth status\n` only (read in the diff; the test passes). Mutant not run again by me: audit 2 and the handoff killed it; my reading agrees that the stub makes the call visible. Done.
- D3: `packaging/release.sh:146-148` gives `not published; $tag and its release stay; on $tag, run later: cargo publish --locked` through the new second argument of `ask`; the D1 test asserts it. README release paragraph names a not-`y` answer and a failed `cargo publish` (read in the diff). Done.
- D4: README release step 1 is wrapped; no added line in the diff is over 80 characters (read). Done.

Contract:

- 1: `Cargo.toml` package `name = "blt"`, `[lib] name = "billet"`, `[[bin]] name = "blt"`, `repository`, `homepage`, `readme`, 5 `keywords`, 2 `categories`, `include` with the 5 named paths (read); dry run passes. `Cargo.lock`, `packaging/check-release.sh` and `extract_lock_version` read the `blt` entry. `grep -i billet` in `.github`, `packaging`, `install.sh`, `install.ps1` finds only the project name in text and URLs.
- 2: README adds `cargo install --locked blt` in the install section and in the source block; the `--git --tag` form stays (read).
- 3: the token check (`CARGO_REGISTRY_TOKEN` not empty, or `${CARGO_HOME:-$HOME/.cargo}/credentials.toml`) is after `gh auth status` and before `git fetch`; publish is after `gh release view "$tag"`, after `ask`; on failure it prints the command and exits 1, with no tag or release removal (read and tests).
- 4: `release_script_publishes_to_crates_io_after_the_release`, `release_script_keeps_the_tag_when_the_publish_fails`, `release_script_publishes_only_after_a_yes`, token cases in `release_script_refuses_before_network`: pass.

Mutants:

| Point | Mutant | Result |
| --- | --- | --- |
| 3, publish only after yes (D1) | `ask` lines moved after `cargo publish --locked \|\| fail ...` | killed at `tests/cli.rs:18412` |
| `ask` default message (changed line) | `fail "${2:-...}"` changed to `fail "$2"` | not killed: lead-1 |

Points with no own mutant: the other points of 3 and 4 (audit 2 killed 7 mutants for them; I read the tests that kill them); 1 and 2 (configuration and text, checked by the dry run, the package list and reading).

Contract notes: the header has none; the handoff says so.

Basic English: the new messages in `packaging/release.sh` and the new README text are short, with one meaning (read).

## Not verified

- A real `cargo publish` with a real token: not run, nothing leaves the machine. The first real run is release 1.4.2.
- That `cargo publish` sees a clean tree after the release commit in a real run: the tests stub `cargo`. Step 2 runs `cargo package --locked` on the same files, so I expect it; the first real release would confirm it.
