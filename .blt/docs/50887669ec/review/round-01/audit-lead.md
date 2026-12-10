# Audit: B129, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD 67a8f6bf3caef0d7bcd782ddabf8b9c58866b904 diff 7ed4483f62ff untracked 820d09e7d83f)`. Stage 0: diff against the branch base (`main` 67a8f6b): `.gitattributes` and the new `tests/loop_golden.rs`, `tests/loop_golden/*.rs`, `tests/golden/loop/usage/no-args/*`. Probes and mutants ran in a clone in a temp folder, not in the worktree; `git status --short` of the worktree is the same after the audit.

## Findings

### lead-1 (P2) A recording holds a temp path of its own run; the version warning can not be a golden

- Kind: normal use
- Where: `tests/loop_golden.rs:523-541` (`release_script`, line 530, writes `VERSION` 1.5.0 into `store/src/loop`, outside the case folder), `tests/loop_golden.rs:566` (replay runs the work tree's `loop/bin/loop`, whose skill version comes from `../Cargo.toml`)
- Problem: 1.5.0 prints the version warning on every command (`loop/bin/loop:11280-11283`, `warn_skill_version`). Its text has the skill folder's `install.sh` path. On record this is `<temp>/billet-loop-golden/rec-PID-N/store/src/loop/install.sh`, which the normalizer does not change, so two recordings differ. On replay the skill folder is the checkout's `loop/`, with a different path and a different version source. So no golden can show the warning (Done when 8, E6, stage 1), and after `Cargo.toml` goes to 1.5.1 every new recording gets a warning that replay does not give.
- Reproduce: in a clone with the stage 0 files, add `tests/golden/loop/probe/ver/recipe.json` = `{"source":"recorded","stubs":{"blt":[{"args":["--version"],"stdout":"blt 1.5.1\n"}]},"calls":[{"args":["flow"]}]}`; run `BLT_LOOP_GOLDEN=record cargo test --locked --quiet --test loop_golden loop_goldens` two times. The stderr is `... install the skill again: /tmp/billet-loop-golden/rec-1381781-1/store/src/loop/install.sh` and then `.../rec-1381868-1/...`. Then `cargo test --locked --quiet --test loop_golden loop_goldens` fails: replay stderr names `<clone>/loop/install.sh`.
- Expected: recording the same recipe two times gives the same bytes; the skill folder of record and replay gives the same skill version and a path the normalizer changes to a token (or the recipe fixes both); a case with the version warning records and replays; a test shows it.

### lead-2 (P2) The normalizer makes `~/` and the full HOME path the same

- Kind: normal use
- Where: `tests/loop_golden/normalize.rs:32-33`; the test asserts it at `tests/loop_golden.rs:891-901` (`{home}/b` gives `<home>/b`, and `~/d` gives `<home>/d`)
- Problem: `~/` is not a changing value, but it gets the same token as the HOME path. 1.5.0 prints `~/...` on purpose (A4: "with `~` for HOME"; the reinstall path of the version warning). A port that prints `/home/u/...` where 1.5.0 prints `~/...` gives the same normalized bytes and passes. Done when 2: "the same bytes after the one normalizer"; G4: "Nothing else is changed".
- Reproduce: `cargo test --locked --test loop_golden normalizer_kinds_and_anchors` passes with the assertion at `tests/loop_golden.rs:901`: both forms end as `<home>/`.
- Expected: `~/` and `~\` stay as printed (or get a token other than the HOME path's); a test shows that `~/x` and `<HOME>/x` stay different after normalization.

### lead-3 (P2) No test shows that the recorder checks the script it runs

- Kind: normal use
- Where: `tests/loop_golden.rs:525` (`verify_release_script(&script)?;` in `release_script`)
- Problem: `release_script_is_verified` tests only the function. Mutant: remove the call at line 525. `cargo test --locked --test loop_golden`: 7 passed. Done when 2: "the recorder refuses any other script".
- Reproduce: in a copy, delete line 525; run `cargo test --locked --quiet --test loop_golden`.
- Expected: a test runs the recorder path (`release_script` or `record_case`) with a script that is not the `v1.5.0` blob and sees the refusal, with no `expected.json` written.

### lead-4 (P2) No test shows that the recorder leaves `written` cases alone

- Kind: normal use
- Where: `tests/loop_golden.rs:659` (`Source::Written => Ok(())`)
- Problem: Mutant: record `written` cases like recorded ones. `cargo test --locked --test loop_golden`: 7 passed. Done when 2 and G3: hand-written cases are marked `written`; the recorder does not touch them.
- Reproduce: in a copy, change line 659 to `Source::Written => record_case(&dir, &recipe, &stub, &name),`; run `cargo test --locked --quiet --test loop_golden`.
- Expected: a test runs record mode on a `written` case and shows its `expected.json` bytes do not change.

### lead-5 (P2) A recorded case that runs in no mode passes

- Kind: normal use
- Where: `tests/loop_golden.rs:551-580` (`modes`), `tests/loop_golden.rs:582-598` (`replay_case`)
- Problem: Mutant: drop `out.push(Mode::Shell(...))` (line 566). The sample then runs against nothing, and `cargo test --locked --test loop_golden` gives 7 passed. So "the sample passes against the shell" has no proof that it ran. Stage 0 check: "one sample case ... passes against the shell twice in a row".
- Reproduce: in a copy, delete line 566; run `cargo test --locked --quiet --test loop_golden`.
- Expected: on Linux each recorded case runs at least against the shell, and a case with no mode where it must run fails; a test shows it.

### lead-6 (P3) No test shows that an unexpected tool call fails a case

- Kind: normal use
- Where: `tests/loop_golden.rs:436-438` (`stubs::violations` in `run_case`)
- Problem: `stub_dispatches_and_refuses` tests the stub alone. Mutant: replace the check with `None`. `cargo test --locked --test loop_golden`: 7 passed. The handoff claims (G6) "refusal for a call with no reply"; a case with such a call would pass when the shell and Rust both get the stub's error.
- Reproduce: in a copy, change line 436 to `if let Some(bad) = None::<String> {`; run `cargo test --locked --quiet --test loop_golden`.
- Expected: a test runs a case whose call makes a stub call with no reply and sees the case fail with `unexpected tool call`.

## Verified claims

- Gates (run in the worktree): `cargo fmt --check` 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` 0; `cargo test --locked --quiet` 0 (13 + 430 + 7 passed); `cargo +1.89 test --locked --quiet` 0 (13 + 430 + 7). The handoff's "437" is `tests/cli.rs` + `loop_golden`; the 13 unit tests come in addition.
- `cargo check --locked --quiet --target x86_64-pc-windows-msvc --test loop_golden` (in the clone): no output, pass.
- `git check-attr text -- tests/golden/loop/usage/no-args/expected.json`: `text: unset`.
- Sample recorded on Linux: `BLT_LOOP_GOLDEN=record ...` two times in the clone; `expected.json` bytes the same as the worktree's both times; replay passes (7 passed) after each.
- Recorder refuses another script (probe): tag `v1.5.0` moved to `0a3edad` (blob `16f07b2`): `script is not the v1.5.0 loop blob 83d9728...`, `expected.json` not changed. Tag removed: `git archive ... v1.5.0 loop failed: fatal: not a valid object name`. Replay does not need the tag (passes without it).
- Commit tokens (read and run): `commit_names_from_two_repos` covers recipe pin, refs of two repositories, `~N`, `^2`, short ids, unknown and ambiguous ids, a swapped id failing `compare`, blob and tree ids as printed, a moved ref in a later call (`call1:a/main`).
- Mutants (each in a copy; only the named test, or all of `loop_golden` where marked):
  - record only on Linux (`record_requested` accepts any OS): caught by `record_flag`.
  - script check always passes: caught by `release_script_is_verified`.
  - recorder skips the check: not caught (all) → lead-3.
  - recorder records `written` cases: not caught (all) → lead-4.
  - no shell mode in replay: not caught (all) → lead-5.
  - no unexpected-call check in `run_case`: not caught (all) → lead-6.
  - two commits get one name on a clash: caught by `commit_names_from_two_repos`.
  - ambiguous short id gives the first commit: caught.
  - unnamed commit passes as printed: caught (all; 2 failed).
  - one `<commit>` token for all commits: caught (all; 1 failed).
  - only the first parent named: caught.
  - any text is a duration: caught by `normalizer_kinds_and_anchors`.
  - snapshot drops deletions: caught by `snapshot_reports_what_changed`.
  - stub reuses a reply: caught by `stub_dispatches_and_refuses`.
  - stub ignores args: caught.
  - `compare` checks only the exit code: caught (all).
  - HOME root not normalized: caught.
- Points without mutants: `.gitattributes` (configuration); recipe parsing refusals (no contract point; read only).
- First-round cases:
  - files: missing `expected.json` gives `expected.json missing (record first)`; an empty `recipe.json` gives `EOF while parsing`; a FIFO in the case gives `unsupported file type` (test): checked by a probe. Files not made by the tool: a changed `expected.json` fails `compare` (mutant above).
  - failing in the middle: checked by a probe; a failed recording (moved tag, missing tag) leaves `expected.json` as it was, because it is written only after all calls end.
  - parallel work: checked by a probe; two `cargo test --test loop_golden` at the same time both pass (temp names have PID and counter).
  - the repository: not used here, because stage 0 has no command that reads a registry or git state; the sandbox's broken `.git` file and `GIT_CEILING_DIRECTORIES` were read only.
  - the system: Windows checked by `cargo check --target x86_64-pc-windows-msvc`; macOS and a case-insensitive file system not used here, because no such machine is here; another git version not used here (one git on this machine).
  - a run started again or stopped: checked by a probe for "again" (record two times, same bytes); "stopped" not used here: a kill leaves only folders under `<temp>/billet-loop-golden`, and a new run takes new names (read in `sandbox.rs:12-30`).
- Contract notes: the handoff lists every note item of Done when 3 as not done in stage 0, with the stage that does it; this is the plan of `## Steps`, so no finding.
- `tests/loop_golden/sandbox.rs:81-82` has a comment; it names a git rule the code can not show (AGENTS.md allows that).

## Not verified

- macOS and Windows runs of `loop_golden` (only a Windows compile check here). Confirm with the person's CI.
- Whether `rustc` from `PATH` (the stub build in `tests/loop_golden/stubs.rs:8`) is the toolchain of `cargo +1.89` on every CI system; here both toolchains pass.
- A commit id printed without a `commit` rule stays as printed and is not found; no case of stage 0 prints one. A later stage's case would show whether this hides a difference.
