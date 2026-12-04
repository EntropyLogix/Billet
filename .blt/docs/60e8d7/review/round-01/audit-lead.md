# Audit: B78, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B78` printed `Code: matches the handoff (HEAD 8fc26941b122 diff cc4c1a9e3a61 untracked e69de29bb2d1)`. I read the worktree `/config/workspace/Billet-b78` as a diff against `8fc2694` (7 changed files, no new files).

My mistake: the copy for the mutants failed (`rsync` is not installed), and the shell went on in the worktree. So the three mutants below ran on `packaging/release.sh` in the worktree, with the build in a temporary target directory. After each mutant I put back a copy of the file taken before the first one. At the end `git status --short` gave the same 7 files, and `blt-loop status B78` printed `Code: matches the handoff` with the same fingerprint. No other audit was in progress then (report 2 was finished).

## Findings

None of my own. I reproduced report 2 findings 2-1, 2-2 and 2-4 (see Verified claims); 2-3 I checked in the code. The contract has no `Contract notes:` IDs, so the empty `Contract notes` in the handoff is right.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0, no output; `cargo test --locked -q` exit 0, `11 passed`, `209 passed`, 0 failed.
- Item 1: `Cargo.toml` diff: `name = "blt"`, `[lib] name = "billet"` and `[[bin]] name = "blt"` unchanged; `repository`, `homepage` (`#readme`), `readme`, 5 `keywords`, 2 `categories`, `include` with the 5 named paths. `cargo publish --locked --dry-run --allow-dirty`: exit 0, `Packaged 29 files`, `Verifying blt v1.4.1`; only warnings `ignoring test cli ...` (expected: `include` has no `tests/`) and `aborting upload due to dry run`. `cargo package --locked --list --allow-dirty`: besides `src/*` and `licenses/*` only `LICENSE`, `README.md`, `SPEC.md` and the files cargo makes.
- Package name elsewhere: `grep` in `.github/workflows`, `packaging`, `install.sh`, `TESTING.md`, `src` finds no use of the package name `billet` (only `[lib] name`, the title, and `CARGO_PKG_VERSION`). `release.yml:51` runs `cargo package --locked`, which works with the new `include` (same as the dry run).
- `packaging/check-release.sh`: reads the lock entry `name = "blt"` (diff); the test `release_metadata_check_matches_package_lock_readme_and_tag` passes in the full run.
- Item 2: `README.md:37` and `README.md:110` give `cargo install --locked blt`; `README.md:111` keeps the `--git --tag v1.4.1` line.
- Item 3, token check: `packaging/release.sh:98-99`, after `gh auth status`, before `git fetch` (read). Tests `tests/cli.rs:17908-17926` assert the calls `gh auth status\n` only, for no token and an empty token, and that `~/.cargo/credentials.toml` lets the script go on.
- Item 3, publish step: `packaging/release.sh:146-149`, after `gh release view`, before `blt list` (read). `ask` (`packaging/release.sh:14-23`) ends with `fail "stopped: $1 not confirmed"` on any answer but `y`/`Y`: this confirms 2-3 by reading.
- Item 3, failed publish: `release_script_keeps_the_tag_when_the_publish_fails` checks exit 1, the message with `cargo publish --locked`, no `Next:`, no `gh release delete`, the tag local and on origin.
- `README.md:513` is 105 characters; lines 509-535 have no other line over 80 (`awk 'length > 80'`). This confirms 2-4.
- Mutants (`cargo test --locked -q --test cli release_`, baseline 15 passed):
  - `ask "Publish $tag to crates.io?"` moved after `cargo publish --locked || fail ...` → `15 passed; 0 failed`: not caught, confirms 2-1.
  - token check moved after the `ls-remote` `esac` (after `git fetch`) → `15 passed; 0 failed`: not caught, confirms 2-2.
  - the whole Publish step moved to right after `git push --atomic` (before `wait_run release.yml` and `gh release view`) → `release_script_publishes_to_crates_io_after_the_release` failed: caught.
- Points without mutants: `Cargo.toml` metadata and `include`, README and SPEC text (configuration and documents; checked by the dry run, the package list and reading); the no answer (checked by reading, 2-3). Report 2 has mutants for the removed token check, the empty token, the removed `credentials.toml` branch, `|| true` on publish, a missing `--locked` and a removed question; I did not run them again.

## Not verified

- That the name `blt` is free on crates.io: I sent no request to crates.io. `cargo search blt` or the first real publish would confirm it.
- That crates.io shows the relative README links (`SPEC.md`, `loop/README.md`, `LICENSE`, `licenses/THIRD-PARTY.md`) as links to the GitHub repository: crates.io rewrites them with `repository`, but I did not see the page. The first publish would confirm it.
- A real `cargo publish` in a real release (clean tree after the seal commit, real token): only the dry run and the stubbed tests ran.
- The first publish as 1.4.2: the version stays 1.4.1 in this round; the release commit sets it.
