# Audit: B129, round 04 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff c87091311ad1 untracked ba3f16887ccc)`; `blt-loop fingerprint` in the worktree after the audit prints the same line. Read as the diff since the stage 0 commit `83fccf3`, with the new files; round 04 changes are in `tests/loop_golden.rs`, `tests/loop_golden/recipe.rs` (`entry`), `tests/cli.rs` and the new case `tests/golden/loop/fingerprint/unix-top-path-line-break/`. Mutants ran in a copy in the scratch folder (the worktree files with no `target` and `.git`), not in the worktree. The copy and probe folders are deleted.

## Findings

### lead-1 (P1) `rust_renamed_command_prints_real_path_when_called_through_link` fails at random: `Text file busy`

- Kind: normal use
- Where: `tests/loop_golden.rs:354` (`set_up_mode`, `Mode::Rust` with an entry: `fs::copy(exe, entry)`), run by the test at `tests/loop_golden.rs:880` (`exec_call` right after the copy).
- Problem: the test copies the Rust binary and runs it at once, while other tests of the same binary start processes in parallel threads. A child started between the copy's open and close keeps the write file descriptor until its `exec`, so Linux refuses to run the new copy: `call: spawn: Text file busy (os error 26)`. `cargo test --locked` (a README gate) then fails with no code change. The other tests that use an entry (`rust_flow_uses_embedded_readme_and_builtin_version`, `rust_version_warning_quotes_reinstall_commands`) use the same copy and have the same risk; they did not fail in these runs.
- Reproduce: in the worktree, with no change, `for i in $(seq 1 40); do cargo test --locked --quiet --test loop_golden 2>&1 | grep -E '^    [a-z_]+$|Text file busy'; done | sort | uniq -c`: 4 of 40 runs fail this test with the error above. In the copy: 2 of 30 runs. In the mutant runs below it also failed once under M4, which does not touch its code.
- Expected: the golden harness tests pass on every run; the same 40 runs give no failure. Each test that runs a copied binary is safe from this error.

## Verified claims

- Gates in the worktree: `cargo fmt --check` 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` 0; `cargo test --locked --quiet` 0 (430 CLI, 16 golden harness, 13 lib, 1 `blt-loop` unit); `cargo +1.89 test --locked --quiet` 0; `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` 0; `git diff --check` 0. These single runs passed; lead-1 shows that a run can fail.
- Previous decision, D1 (lead-1 of round 03): `tests/loop_golden.rs:804` (`rust_version_warning_quotes_reinstall_commands`) runs the Rust binary as `my skills/blt-loop/bin/loop` and checks the exact `stderr` for `~/'my skills/blt-loop/install.sh'`, `sh ~/'my skills/blt-loop/install.sh'` and a `SOURCE` installer outside `HOME` with a quote. Mutants (copy, whole `--test loop_golden` plus `--test cli -- loop_renamed loop_shows_people`): M1 (no `sh `), M2 (no `~/` form), M4 (`SOURCE` not read): each failed this test. Done.
- D2 (lead-2 of round 03): `tests/loop_golden.rs:854` checks empty `stderr` for a failed `blt --version` and for `BLT_LOOP_INTERNAL=1`, and that the second `blt` reply was not used. M3 and M12 each failed it. `tests/loop_golden.rs:879` checks the exact `Next:` path through a link on `PATH`. M13 of round 03 (no `fs::canonicalize` on `current_exe`): passed this test alone 3 times, as the handoff says (Linux `current_exe` is already the real path; no other behavior on Linux). M13 with the invoked path (`argv[0]`) failed it. Done on Linux; macOS below.
- D3 (lead-3 of round 03): `fingerprint/unix-top-path-line-break` is `written`, `unix_only`, `ported`; `expected.json` has exit 0, `HEAD <commit:base>`, the two empty-tree hashes, empty `stderr`, no files. The handoff gives its reason (1.5.0 drops the end line break and `cd` fails; E4). A mutant that trims all end white space from the top path failed `loop_goldens` (this case). Probe: in `nl<line break>/nested`, the Rust binary and the shell hand-off (`BLT_LOOP_RUST` set) print the same fingerprint, exit 0. Done.
- D4 (lead-4 of round 03): `tests/cli.rs:19745` uses `loop_command_at`, which now sets `BLT_LOOP_RUST` (`tests/cli.rs:7774`), and checks exit 0. My mutants dropped `sync` and `flow` from the Rust usage: each failed `loop_shows_people_only_the_usage_forms` (and `loop_goldens`). Done.
- Mutants: the points above are the only behavior points with new tests in this round; all caught. The handoff says no product code changed; I could not diff `src/loop` against round 03 (it is untracked and the round 03 state was not kept), so the stage 1 code was read again where the mutants touch it.
- `version_warning_records_and_replays` failed in every run in the copy, also with no mutant: the copy has no tag `v1.5.0` (the recorder needs it). In the worktree (tag present) it passed. Not a finding.
- Contract notes: the header lists no `Contract notes:` IDs. The handoff gives B153 done (stage 1), B105/B138 (stages 2, 13), B115 (stage 3), B147 (stage 2) not done with their stage. That is the plan of `## Steps`; no finding.
- `written` cases: one (`fingerprint/unix-top-path-line-break`), with a reason in the handoff (Done when 2).
- First-round cases (QA) for the code of this round (tests only):
  - files missing, unreadable, not made by the tool, empty: not used here, because this round adds no product code; round 03 probes cover stage 1;
  - a tool failing in the middle: not used here, same reason;
  - parallel work: checked by repeated runs of the test binary (lead-1);
  - the repository: top folder name with an end line break, checked by a probe (D3 above);
  - the system: no macOS or Windows here (below);
  - a run started again or stopped: checked by 40 repeated runs (lead-1).
- AGENTS.md: no comments in the added test lines or in `src/loop`.
- Nothing was installed from the branch; `git status --short` in the worktree is the same as at the start.

## Not verified

- macOS: whether `rust_renamed_command_prints_real_path_when_called_through_link` catches M13 (no `canonicalize`) there, and the B153 case at runtime. Confirm with the person's CI.
- Windows runtime of all goldens (only a compile check). Confirm with CI.
- Whether `tests/cli.rs` has the same `Text file busy` risk: not run many times (one run takes about 53 s).
