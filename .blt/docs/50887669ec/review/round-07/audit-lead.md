# Audit: B129, round 07 (lead)

## Verdict

accepted (the person counts lead-1 under E1; contract changed in this round)

## Code state

`Code: matches the handoff (HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff 045f65637129 untracked 2c9b08efda01)`. Read the stage 1 diff from the stage 0 commit `83fccf3`, with the new files. Probes and mutants ran in a scratch clone and scratch folders outside the repository. After them, `git status --short` in the worktree showed the same 18 lines. Nothing was installed from the branch.

## Findings

### lead-1 (P3) Shell "git: not found" lines are not printed when Git is found only from the subfolder

- Kind: rare system
- Where: `src/loop/fingerprint.rs:72` (fallback to `git` when the lookup from the top finds none); compare `loop/bin/loop:884-898` at `v1.5.0`; contract E1.
- Problem: When a relative `PATH` entry finds `git` only from the caller's subfolder, 1.5.0 finds the top, then fails each later `git` call. It prints `.../loop: 886: git: not found` (and lines 888, 890, 891, 896), plus `tr: not found` and `cut: not found`. The port prints nothing on stderr. Stdout (`HEAD none diff  untracked `) and exit code 0 are the same. E1 allows dropped error text of `tr` and `cut`, but does not name a Git lookup failure.
- Reproduce: In a scratch repo with one commit, put a `git` wrapper in `nested/tools/` only. From `nested/`, run `env PATH=tools BLT_LOOP_INTERNAL=1 LC_ALL=C <entry> fingerprint` with the 1.5.0 script and with the Rust binary. Both exit 0 with the same stdout; only 1.5.0 has stderr.
- Expected: The person decides whether E1 covers the shell's text for a failed `git` lookup. If yes, no change. If no, the port prints the same lines on stderr for that case, with a written golden.

## Verified claims

- D1 (round 06): `src/loop/fingerprint.rs:51-75` finds Git from the caller's folder, then again from the top (`on_path("git", Some(&top))`). The probe of round 06 lead-1 (`-c diff.noprefix=true` wrapper at the top) now gives `diff 7fb014b44578` for both 1.5.0 and Rust. Absolute top path, a `./tools` entry and `tools:/usr/bin:/bin` with Git only in the subfolder also gave the same exit code, stdout and stderr. `fingerprint/unix-relative-path` is `recorded`: a new recording from `git archive v1.5.0 loop` in a scratch clone gave the same bytes for every recorded `expected.json`. Mutant: remove the lookup from the top. Only `fingerprint/unix-relative-path [handoff] call 0` failed (`tests/loop_golden.rs:754`).
- D1, unset and missing `PATH`: `fingerprint_uses_the_default_path_only_when_unset` passed in the full suite.
- D2, E2: `tests/golden/loop/flow/no-readme` is `written`; the entry is `home/loop/bin/loop.exe` with no README; it checks the full loop text, exit 0, empty stderr and no file changes. Mutant: `flow` refuses when `README.md` is missing next to the skill. `flow/no-readme [rust] call 0` failed.
- D2, E6: `tests/golden/loop/usage/built-in-version` is `written`; `VERSION` is `0.0.0`; the expected warning names `${BUILD_VERSION}`, which the replay fills only in written cases (`tests/loop_golden.rs:655-658`), and the actual stderr is compared as printed. Mutant: the skill version comes from the `VERSION` file. `usage/built-in-version [rust] call 0` failed.
- Written cases: three (`fingerprint/unix-top-path-line-break`, `flow/no-readme`, `usage/built-in-version`); the handoff gives a reason for each, matching E4, E2 and E6. The recorder left them unchanged. Written cases run only against the Rust binary (`tests/loop_golden.rs:628`).
- Gates: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `cargo run --locked --quiet -- check`, `git diff --check` and `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` all exited 0. Each suite passed 461 tests (430 CLI, 17 golden harness, 13 and 1 others).
- Contract notes: no `Contract notes:` IDs in the role header. B153 is done in stage 1 (its golden passed). B105/B138 (stages 2 and 13), B115 (stage 3) and B147 (stage 2) are not due in stage 1.
- E1 for `jq`, `setsid` and `perl`: the 1.5.0 checks are at lines 4298, 4397 and 7657-7662, in commands of stages 4, 11 and 13; not due now.
- No mutants for the gates or the written reasons (text and configuration).

## Not verified

- macOS and Windows runtime, including B153 on macOS. The Windows check only compiles. The person's CI runs would confirm them.
- Stages 2-14 and the final install and release checks are not part of stage 1.
