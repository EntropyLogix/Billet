# Handoff: B298, round 01

## Summary

The global loop file has a new top-level key `write`: project root to a list of directories. The developer and the closer get them (`--add-dir`, codex `writable_roots` on resume). Other roles see them in the header as `Extra: DIR (read)`. Wide and hidden-home paths are refused. `config --show` and the preparation stop show `Write dirs:` and Git warnings.

## Changes

- `src/loop/write_dirs.rs` (new): one resolver `resolve(root, worktree)` (real paths, refused kinds, Git warnings), `refuse(root)` (stops a role start with `blt-loop:` and `Next:`), header and show lines.
- `src/loop/config.rs`: `write` is a known key; `loop_problems` checks the form; `config --show` prints the `Write dirs:` lines after `Listen:`.
- `src/loop/session.rs`, `session/worker.rs`: info field `write` for `dev` and `closer` only; the worker adds the directories after root, worktree and tmp (agent_args then gives `--add-dir` or `writable_roots`); one `Write dirs:` line for opencode, devin and pi; refusal in `session start` and in `launch_session`.
- `review_role.rs` (dev, lead, gate, extra auditor), `contract_role.rs`, `close.rs` (`load_close`), `work.rs`: refusal before any claim or session; header `Extra:` lines (write for dev and closer, read for the rest); navigator header the same.
- `engine/driver.rs`: preparation stop gets the `Write dirs:` lines.
- `loop/roles/common.md` (one sentence for read roles), `loop/roles/config.md` (`write` key kept), `loop/README.md` (section Write directories), `README.md`.
- Tests: 9 new CLI tests and 1 unit test; existing exact `config --show` texts and snapshots got the line `Write dirs: none (not set)` and the new role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 Setting, form check | `loop_write_dirs_form_problems_are_loop_file_problems` (not object, value not list, non-text, empty, control char) |
| 2 No access from repository | `loop_write_dirs_come_only_from_the_global_loop_file`: `.blt/loop.json` gives `unknown key "write"`; `.blt/config.json` loop section gives no `Extra:` and no `Write dirs:` entry |
| 3 Refused paths | `loop_write_dirs_refuse_wide_and_hidden_paths`: missing, file, `/`, `~/`, home, a parent of home (two levels), `~/.secret`, a directory inside it, a link to home, a link to a hidden directory, a parent of the root (HOME set elsewhere); each stops dev, design, arch, audit, work and close with message and `Next:`, and shows in `config --show` |
| 4 Agent options | `loop_write_dirs_reach_dev_sessions_of_claude_and_not_read_roles` (claude, design gets none), `..._reach_agy_and_codex_dev_sessions` (agy, codex new `--add-dir`, codex resumed `writable_roots`), `..._have_one_line_for_agents_with_no_option` (opencode, devin, pi). Closer: same info field by `key_writes_extra` (unit test `write_dirs_tests`); no closer session test, because no existing test starts one |
| 5 Headers | `loop_write_dirs_show_in_role_headers`: design (read), dev (write), work (read); `loop/roles/common.md` sentence; snapshots |
| 6 Git warning | `loop_write_dirs_warn_about_the_git_directory_of_a_linked_worktree`: warning; no warning with the Git dir in `write`; no warning for the main repo |
| 7 Visible access | `Write dirs:` in `config --show` (the tests above, and the existing exact texts). Preparation stop: `loop_write_dirs_show_in_the_preparation_stop` (none, and set) |
| README and help | `loop/README.md` section Write directories, `README.md`; the help usage lines have no loop file keys, so they are unchanged |
| Gates | `cargo fmt --check` ok; `cargo clippy --all-targets -- -D warnings` ok; `cargo test` all pass (cli 1097 before the last test, then the new test alone; loop_prompts 23) |

## Contract notes

None.

## Checks run

`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

## Disputed

None. Not verified: the Git warning does not count the temporary directory (it differs for each session); the Windows drive root rule is the same check as `/` (no parent) and was not run on Windows.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b298
Branch: b298-let-a-project-give-its-roles-more-directories-to-write-to
Fingerprint: HEAD fa38d30e8fbeeacb4229839f18f33db5f24c458b diff 3040509c5656 untracked bfadb158f1d9
