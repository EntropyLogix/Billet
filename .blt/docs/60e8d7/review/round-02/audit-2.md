# Audit: B78, round 02 (2)

## Verdict

no findings

## Code state

`blt-loop audit B78 --extra 2` printed `Code: matches the handoff (HEAD 8fc26941b12266b1b36b73d7dd0b3638635ad41e diff ac708355d6d3 untracked e69de29bb2d1)`. The work is not committed: `git status --short` in `/config/workspace/Billet-b78` lists `Cargo.lock`, `Cargo.toml`, `README.md`, `SPEC.md`, `packaging/check-release.sh`, `packaging/release.sh`, `tests/cli.rs` as changed, no new files. I read it as `git diff` against `8fc2694` (`main`). I made mutants and probes only in a copy (`/config/workspace/Billet/tmp/b78-r02-audit2`, ignored `tmp/`).

## Findings

None.

## Verified claims

Gates, run in the worktree:

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: no output, exit 0.
- `cargo test --locked -q`: 210 passed in `cli`, 11 in another target, 0 failed.
- `cargo publish --dry-run --locked --allow-dirty -q`: exit 0. `cargo package --list --locked --allow-dirty`: only `Cargo.lock`, `Cargo.toml(.orig)`, `.cargo_vcs_info.json`, `LICENSE`, `README.md`, `SPEC.md`, `licenses/*`, `src/*`.

Previous decision (round 01):

- D1: `tests/cli.rs:18397` `release_script_publishes_only_after_a_yes` passes; it answers `n` only to `Publish vX to crates.io?`, asserts exit 1, the stop message, no `Next:`, no `cargo publish`, calls end with `gh release view vX`, no `gh release delete`, local tag and 2 tag lines on origin. Mutant from the decision (ask moved after `cargo publish --locked || fail ...`): the test fails at `tests/cli.rs:18412` (`!calls.contains("cargo publish")`). Done.
- D2: `tests/cli.rs:17842` `git-log` stub logs `git fetch`; with a token the calls include `git fetch --quiet origin main` (`tests/cli.rs:17921-17926`), so the stub works; with no token the calls are `gh auth status\n` only (`tests/cli.rs:17935`). Mutant from the decision (token check moved after the `ls-remote` `esac`): fails at `tests/cli.rs:17935`, left `"gh auth status\ngit fetch --quiet origin main\n"`, right `"gh auth status\n"`. Done.
- D3: `packaging/release.sh:147-148` gives `not published; $tag and its release stay; on $tag, run later: cargo publish --locked`; the D1 test asserts it with the `release: ` prefix. `README.md:531-534` names both the not-`y` answer and the failed `cargo publish`. Done.
- D4: `awk 'NR>=505 && NR<=545 && length > 80' README.md` prints nothing; no added line in `README.md` or `SPEC.md` is over 80 characters (checked on `git diff -U0`). Done.

Contract:

- 1: `Cargo.toml` package `name = "blt"`, `[lib] name = "billet"`, `[[bin]] name = "blt"`; `repository`, `homepage`, `readme`, 5 `keywords`, 2 `categories`, `include` with the 5 named paths (read). Dry run passes (above). No other place uses the old package name: `grep` for `-p billet`, `--package billet`, `name = "billet"` in the tree finds only `[lib]`; `packaging/check-release.sh` and the test helper `extract_lock_version` now read the `blt` lock entry.
- 2: `README.md:34-38` and `README.md:110` add `cargo install --locked blt`; the `--git --tag` form stays (read).
- 3: token check at `packaging/release.sh:98-99`, after `gh auth status` and before `git fetch` and every later step; publish at `packaging/release.sh:146-150`, after `gh release view "$tag"`, after `ask`; on failure it prints the command and exits 1, with no `gh release delete` or tag removal (read and tests).
- 4: tests `release_script_publishes_to_crates_io_after_the_release`, `release_script_keeps_the_tag_when_the_publish_fails`, `release_script_publishes_only_after_a_yes`, and the token cases in `release_script_refuses_before_network`; `cargo test --locked --test cli release_`: all pass.

Mutants (in the copy; each one run only with the tests for its point):

| Point | Mutant | Result |
| --- | --- | --- |
| 3, publish only after yes | `ask "Publish ..."` lines removed | killed: `release_script_publishes_only_after_a_yes` at `tests/cli.rs:18402` |
| 3, token from file | `credentials.toml` branch removed | killed: `release_script_refuses_before_network` at `tests/cli.rs:17945` |
| 3, empty token | `-n "${CARGO_REGISTRY_TOKEN-}"` changed to `-n "${CARGO_REGISTRY_TOKEN+x}"` | killed: `release_script_refuses_before_network` at `tests/cli.rs:17939` |
| 3, failed publish stops | `cargo publish --locked \|\| true \|\| fail ...` | killed: `release_script_keeps_the_tag_when_the_publish_fails` at `tests/cli.rs:18375` |
| 3, publish runs | `cargo publish --locked` replaced by `true` | killed: `release_script_publishes_to_crates_io_after_the_release` at `tests/cli.rs:18362` |
| 3, publish after release | `cargo publish --locked` moved before `step "Push main and $tag"` | killed: `release_script_publishes_to_crates_io_after_the_release` at `tests/cli.rs:18352` |
| 1, lock entry name | `check-release.sh` reads `name = "billet"` | killed: `release_metadata_check_matches_package_lock_readme_and_tag` at `tests/cli.rs:17657` |

Probe (a test added only in the copy): with `run_answering(None, Some("Push main to origin?"))` the script exits 1 with `release: stopped: Push main to origin? not confirmed` and no `git push`; with a no to `Push main and vX to origin?` it exits 1 with `release: stopped: Push main and vX to origin? not confirmed` and no `cargo publish`. So the default message of `ask` (`packaging/release.sh:22`) is as before. Passes.

Points with no mutant: 2 and README/SPEC text (text, read); `Cargo.toml` metadata (configuration, checked by the dry run and the package list).

Basic English: the new messages in `packaging/release.sh` and the new README text are short, with one meaning (read).

## Not verified

- A real `cargo publish` to crates.io and a real token: not run, the work sends nothing off the machine. The first real run is release 1.4.2.
- Credentials from a cargo credential provider (for example `cargo:libsecret`) with no `credentials.toml` and no `CARGO_REGISTRY_TOKEN`: the script would stop. The contract names only the file and the variable, so I did not count it.
