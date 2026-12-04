# Audit: B78, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B78 --extra 2` printed `Code: matches the handoff (HEAD 8fc26941b122 diff cc4c1a9e3a61 untracked e69de29bb2d1)`. I read the worktree `/config/workspace/Billet-b78` as a diff against `8fc2694` (7 changed files, no new files). `git status --short` was the same at the end of the audit.

## Findings

### 2-1 (P2) No test checks that the publish question comes before `cargo publish`

- Where: `tests/cli.rs:18312` `release_script_publishes_to_crates_io_after_the_release`, `tests/cli.rs:18336` `release_script_keeps_the_tag_when_the_publish_fails`; product point `packaging/release.sh:146-149`.
- Problem: Contract item 3 says "ask, then run `cargo publish --locked`". The tests check that the prompt is in the output and that the publish is after `gh release view`. They do not check that the publish runs only after the answer. A mutant that runs `cargo publish --locked` (and its `fail`) first and `ask` after it passes all 15 `release_` tests. With that order, the script publishes the crate before the person confirms.
- Reproduce: in a copy of the worktree, move the line `ask "Publish $tag to crates.io?"` in `packaging/release.sh` to after the `cargo publish --locked || fail ...` lines. Run `cargo test --locked -q --test cli release_`: `15 passed; 0 failed`.
- Expected: a test fails when `cargo publish` runs before the publish question is answered (for example, an answer other than `y` gives no `cargo publish` call, or the publish call is logged only after the answer).

### 2-2 (P3) The token check is not pinned before `git fetch`, as the `gh` check is

- Where: `tests/cli.rs:17908-17926` (new token cases in `release_script_refuses_before_network`); product point `packaging/release.sh:98-99`.
- Problem: Contract item 3 says to stop on a missing token "before any change ... as for gh". The handoff says the check is after `gh auth status` and gives only `gh auth status\n` as calls. The `git` calls are not in the call log, so the test does not see where the check is among the git steps. A mutant that moves the token check to after `git fetch` and the `ls-remote` case (still in Check) passes all 15 `release_` tests. `git fetch` changes the local `origin/main` ref and uses the network.
- Reproduce: in a copy of the worktree, move the two token-check lines of `packaging/release.sh` to after `esac` of the `ls-remote` case. Run `cargo test --locked -q --test cli release_`: `15 passed; 0 failed`.
- Expected: a test fails when the token check runs after `git fetch` (for example, a `git` stub that logs `fetch`, and the no-token case expects no fetch).

### 2-3 (P3) Answering no to the publish question leaves no command and no `Next:`

- Where: `packaging/release.sh:146-147`; `README.md:530-532`.
- Problem: At this point the tag and the GitHub release are already public. When the person answers no, the script prints only `release: stopped: Publish v1.4.2 to crates.io? not confirmed` and exits 1. It prints no `cargo publish --locked` command and no `Next: blt-loop archive ...`. The README paragraph covers only "If `cargo publish` fails". The handoff (Disputed) says "The README paragraph gives the command to run later", but the README text does not name the case of a no answer.
- Reproduce: probe: the `fail`, `ask` and Publish step of `packaging/release.sh`, with a `cargo` function stub, run under `script -qec` with the answer `n`. Output: `Publish v1.4.2 to crates.io? [y/N] n` / `release: stopped: Publish v1.4.2 to crates.io? not confirmed`, exit 1.
- Expected: after a no answer, the person sees what to run next (the `cargo publish --locked` command on the tag, and `blt-loop archive ID...`), in the script message or at least in the README paragraph.

### 2-4 (P3) README release step 1 is not wrapped like the rest of the list

- Where: `README.md:513`.
- Problem: The new line `` `cargo login`, or `CARGO_REGISTRY_TOKEN`); the tree is on `main` with no changes, `main` is not behind `` is 105 characters. The other lines of the release steps are wrapped at 80 or less.
- Reproduce: `awk 'length > 80 {print FNR": "length}' README.md` lists `513: 105`; lines 509-535 have no other line over 80.
- Expected: step 1 wrapped at the same width as the other steps.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0, no output; `cargo test --locked -q` exit 0, `11 passed` and `209 passed`, 0 failed.
- Item 1, names: `Cargo.toml` diff: `name = "blt"`, `[lib] name = "billet"` and `[[bin]] name = "blt"` unchanged. `cargo publish --locked --dry-run --allow-dirty`: `Packaging blt v1.4.1`, `Verifying blt v1.4.1`, `warning: aborting upload due to dry run`, exit 0. The only other warning is `ignoring test cli as tests/cli.rs is not included`, expected from the contract `include`.
- Item 1, metadata: `repository`, `homepage` (`#readme`, see Disputed in the handoff; reasonable), `readme`, 5 keywords (each 20 characters or less), 2 categories with valid crates.io slugs. No metadata warning in the dry run.
- Item 1, `include`: `cargo package --locked --list --allow-dirty` lists only `src/*` (17), `licenses/*` (5), `LICENSE`, `README.md`, `SPEC.md`, and the files cargo makes. No `loop/README.md`, no `tests/`.
- Lock check: `sh packaging/check-release.sh 1.4.1 v1.4.1` → `release check: 1.4.1`. `grep` finds no other use of the package name `billet` in `.github`, `packaging`, `install.sh`, `install.ps1`, or `CARGO_PKG_NAME` in the code.
- Item 2: `README.md:37` and `README.md:110` give `cargo install --locked blt`; `README.md:111` keeps the `--git --tag v1.4.1` line.
- Item 3, token check: code at `packaging/release.sh:98-99`, after `gh auth status`, before `git fetch` and the gates. Tests at `tests/cli.rs:17908-17926`.
- Item 3, failed publish: `release_script_keeps_the_tag_when_the_publish_fails` checks exit 1, the message with `cargo publish --locked`, no `Next:`, no `gh release delete`, the tag local and on origin.
- `SPEC.md`: the new text (package and binary `blt`, library `billet`) matches `Cargo.toml`.
- Mutants (in a copy under a temporary directory, `cargo test --locked -q --test cli release_`; baseline 15 passed):
  - token check removed → caught (`release_script_refuses_before_network`).
  - empty `CARGO_REGISTRY_TOKEN` counts as a token (`${...+x}`) → caught (same test).
  - `credentials.toml` branch removed → caught (same test).
  - failed publish does not stop (`|| true`) → caught (`..._keeps_the_tag_when_the_publish_fails`).
  - `cargo publish` without `--locked` → caught (both new tests).
  - publish question removed → caught (`..._publishes_to_crates_io_after_the_release`).
  - question after the publish → not caught: finding 2-1.
  - token check after `git fetch` and `ls-remote` → not caught: finding 2-2.
- Points without mutants: Cargo.toml metadata, `include`, README and SPEC text (configuration and documents, checked by the dry run, package list and reading); the no answer (checked by a probe, 2-3).
- Item 4: the new tests use `release_run` and its stubs, as the other step tests do. No test for another step covers a no answer either, so a missing no-answer test is not a separate finding.

## Not verified

- That the name `blt` is free on crates.io: I sent no request to crates.io. A real `cargo publish` of 1.4.2, or `cargo search blt`, would confirm it.
- A real `cargo publish` after `blt release` in a real release (clean tree after the seal commit, token accepted): only the dry run with `--allow-dirty` and the stubbed tests ran.
- The first publish as 1.4.2: the version stays 1.4.1 in this round, as the handoff says; this is checked in the release commit.
