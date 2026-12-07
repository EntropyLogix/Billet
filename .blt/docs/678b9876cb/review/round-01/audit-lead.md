# Audit: B114, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 595a87784278 untracked e69de29bb2d1`. The diff changes only `tests/cli.rs`. After the probes, `git status --short` still showed only that change.

## Findings

### lead-1 (P1) Git finds the checkout when TMPDIR contains a colon

- Where: `tests/cli.rs:66-69`, `tests/cli.rs:15214`.
- Problem: On Unix, Git splits `GIT_CEILING_DIRECTORIES` at each `:`. When the run root contains a colon, Git does not use it as a limit. A test project with no checkout then finds the checkout above `tmp/`.
- Reproduce: In the worktree, create a new directory under `tmp/` and put `workspace:colon` inside it. Set `TMPDIR` to the full path of `workspace:colon` and run `cargo test --locked --test cli --quiet loop_closer_refuses_a_registry_outside_the_repository -- --exact`. The test binary exited 101: the refusal said the registry was not in the main checkout's repository, not that it was outside Git. With Git 2.43.0, `GIT_CEILING_DIRECTORIES="$root" git -C "$root/manual-probe" rev-parse --show-toplevel` returned the issue worktree when `$root` was the test run root in that path. The same probe in a plain path reported no repository.
- Expected: Git does not find the parent checkout. The test passes with both paths.

### lead-2 (P3) A clean run leaves its new scratch root behind

- Where: `tests/cli.rs:29-46`, `tests/cli.rs:62-64`.
- Problem: `TestDir` removes its project, but the root stored in `OnceLock<PathBuf>` is not removed. Each run adds a new directory and its empty `.git`, even when all of its projects are removed. Before the change, this test only left the shared `billet-tests` directory.
- Reproduce: Use a new `TMPDIR` and run `cargo test --locked --test cli --quiet init_and_nested_discovery -- --exact`, then run `find "$TMPDIR/billet-tests" -mindepth 1`. The test passed and left `run-<pid>-0/.git`, with no project in that run root.
- Expected: A successful run that removes all of its projects leaves no new run root. Keep files that tests already keep for inspection.

## Verified claims

- `blt` isolation: `init_and_nested_discovery` passed with `TMPDIR` under the worktree. Lines 205 and 219-224 check `init`, discovery from a child and the refusal to nest. In a separate probe with a parent registry, `blt init --no-hooks` refused to nest without the empty `.git` boundary. With it, `blt ready` found no registry and `blt init --no-hooks` passed.
- Git isolation for a plain path: `loop_closer_refuses_a_registry_outside_the_repository` passed under `tmp/`. Lines 15210-15220 check the exact message for a project outside Git. The probe also checked Git directly, and found the failure in `lead-1`.
- Refusal text: `loop_session_one_checks_the_loop_file_and_the_agents` passed with `workspace` in the scratch path. Lines 12475-12488 check the full error and `Next:` line, using the expected skill path.
- With `CARGO_NET_OFFLINE=true`, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and `git diff --check` passed. The full suite passed with default `TMPDIR` on stable and 1.89, and on 1.89 with `TMPDIR` set to a new `tmp/b114-workspace.*` directory. Each run passed 13 unit and 290 CLI tests.
- `Contract notes` lists no IDs. No mutants: the changes are to test setup and expected text. The isolation checks have direct probes, and the changed assertion checks message text only.

## Not verified

- The tests and probes ran on Linux only. Other platforms were not checked.
