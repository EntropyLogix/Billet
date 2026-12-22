# Audit: B273, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` line of `blt-loop audit B273`: matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 648c2d0a201d untracked e69de29bb2d1). Read as `git diff` in `/config/workspace/Billet-b273` (base ea660dd; changes not committed in `src/loop/navigate.rs` and `tests/cli.rs`, no new files). Product code is the same as in round 01; round 02 adds only the test `loop_navigator_shared_refuses_files_file_and_link_and_place_refuses_files_folder`.

## Findings

None.

## Verified claims

- Round-01 decision D1, case (1) regular file `files`: read `tests/cli.rs` (new test): `shared` refused with the exact new two-line message, `files` content equal to `keep this\n`, no `index.md`, `open.md`, `topics`. Test passes (full suite run, see below).
- D1, case (1) symlink `files` to a directory: same test: exact message, `read_link` equal to target, `snapshot_tree` of target unchanged, no notebook files. Passes.
- D1, case (2) `place DIR` with only `files/`: same test: exact old message with `Next: blt-loop navigate place DIR`, `files/` snapshot unchanged, no notebook files. Passes.
- D1 "Done when", mutants (made in a copy of the worktree under the project `tmp/`, only the new test run):
  - M1 `self.shared && name == b"files"` (no `plain_dir`): fails, `shared-files-is-file` gives exit 0, not 2.
  - M2 `name == b"files" && plain_dir(...)` (no `self.shared`): fails, `place-with-files` gives exit 0, not 2.
  - M3 (mine) `is_dir` in place of `plain_dir` (links not excluded): fails, `shared-files-is-link` gives exit 0, not 2. So the link case is checked on its own, not only through the file case.
- Case group of lead-1 (guard of `shared_files_dir`, `src/loop/navigate.rs:815-817`), checked by a probe with the worktree build (`target/debug/blt-loop`, own HOME and git project in a temporary directory):
  - dangling symlink `files`: exit 2, new message, link stays;
  - symlink `files` to a file: exit 2, new message;
  - `Files/` (other letter case): exit 2, new message naming `Files`;
  - empty `files/`: accepted, `index.md`, `open.md`, `topics` made, `files/` stays;
  - `shared DIR` again on that attached notebook: exit 0, nothing else changed;
  - `files/` that has `index.md` and `topics/` inside: accepted, inner files unchanged;
  - `.DS_Store` next to `files/`: exit 2, new message (as decided in round 01, rejected point).
- Earlier cases still hold: `tests/cli.rs` `loop_navigator_shared_accepts_only_files_folder_and_keeps_it` (only `files/` accepted and kept; `files/` plus `notes.txt` refused with exact message) and the changed exact assertion in `loop_navigator_shared_setup_refusal_config_and_compatibility` pass.
- Gates, run by me in the worktree:
  - `cargo fmt --all -- --check`: exit 0.
  - `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
  - `cargo test --locked -q`: run two times. All navigator tests pass. Each run had one other failure in a cruise timing test (`loop_cruise_peak_hours_close_wait_names_the_next_free_agent`, then `loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs`); each passes when run alone. Load average was about 40 on 22 cores (other loops running). Not from this change: the new code acts only when `self.shared` is true (`src/loop/navigate.rs:816`, `:961`), and those tests set up no shared notes.
- Contract notes: the contract has no `Contract notes:` IDs; the handoff says `None`. No finding.
- Not used here: Windows clippy and `cargo +1.89 test` from the handoff were not run by me; the round-02 change is a `#[cfg(unix)]` test only.

## Not verified

- A green full suite in one run: not seen on this machine under load because of the cruise timing tests above. A run of `cargo test --locked` on a machine without other loops would confirm it.
