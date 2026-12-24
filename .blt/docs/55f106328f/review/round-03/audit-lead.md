# Audit: B298, round 03 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B298`: matches the handoff (HEAD fa38d30, diff 2a9b2e1a146b, untracked bfadb158f1d9). All work is not committed; the base is `main` at fa38d30. I read `git diff` and the new file `src/loop/write_dirs.rs`.

## Findings

### lead-1 (P1) A real path with a tab is split into two write directories

- Kind: rare system
- Where: `src/loop/write_dirs.rs` (`encoded` joins with `\t`, `decode` splits on `\t`), `src/loop/session.rs:1557` (`info_field(&mut info, "write", ...)`), `src/loop/session/worker.rs:89`.
- Problem: `loop_problems` refuses control characters only in the entry text. A link or a `..` entry can resolve to a real path with a tab. The worker splits that path into two parts and gives each one to the agent as `--add-dir`. The parts are not checked by the refused-path rules, so a part can be the home directory (real path `~/\tx` gives `~/` and `x`). A newline in the real path is the same group (the `info` file is line based); I did not reproduce it.
- Reproduce: probe test in a temporary copy: make `ROOT/../a\tb`, a link `tablink` to it, `write` = `["<link>"]`, `work` then `session start ID dev`. The `--add-dir` values of the claude call are `[root, tmp, ".../a", "b"]`.
- Expected: the agent gets each extra directory as one whole path, or the entry is refused with a message that names it (for example: a real path with a control character is refused), with a test.

### lead-2 (P2) The refusal of `session start` has no test

- Kind: normal use
- Where: `src/loop/session.rs:1436` (`launch_session`) and `src/loop/session.rs:1765` (`session_start`); `tests/cli.rs` `loop_write_dirs_refuse_wide_and_hidden_paths` tests `dev`, `design`, `arch`, `audit`, `work`, `close` only.
- Problem: contract point 3 names `session start`. A mutant that removes both refusals in `session.rs` is not caught by `cargo test --test cli loop_write_dirs`. The code works today: probe `session start ID dev` and `session start ID design` with `write` = `["nowhere"]` exit 2 with the `blt-loop:` message and `Next: fix "write" ...`, and no agent is called.
- Reproduce: in a temporary copy, remove the two `crate::write_dirs::refuse(&run.issue.root)` blocks in `src/loop/session.rs`; `cargo test --test cli loop_write_dirs` passes.
- Expected: a test that `session start ID ROLE` with a refused entry exits with the message and `Next:` line and starts no agent.

### lead-3 (P3) The navigator warning names only dev and closer, but every role start is refused

- Kind: normal use
- Where: `src/loop/navigate.rs:2636`.
- Problem: the warning says `write directory refused, so dev and closer do not start`. The code refuses every role start (contract point 3): the test `loop_write_dirs_refuse_wide_and_hidden_paths` asserts the refusal of `design`, `arch`, `audit`, `work`, and my probe saw `session start ID design` refused. A navigator that reads the warning can start a read role and get a refusal.
- Reproduce: `write` = `["nowhere"]`, `blt-loop navigate`: the line above; then `blt-loop design ID`: refused.
- Expected: the warning says that role starts for this project are refused (no list of only dev and closer), in Basic English, with the test changed.

### lead-4 (P3) `Extra:` header lines are not tested for the auditor roles and the closer

- Kind: normal use
- Where: `src/loop/review_role.rs:588` (`header(role == "developer")`), `src/loop/close.rs:1967`.
- Problem: case group "role header paths with no test": (a) the read header of review roles (audit, lead, gate, extra auditor): mutant `header(true)` in `review_role.rs` is not caught by `loop_write_dirs_show_in_role_headers`; (b) the closer header: a mutant that removes the line in `close.rs` is not caught by `cargo test --test cli loop_write_dirs`. Today the code prints them right (code read; the snapshot change in `tests/snapshots/loop/close/*` has no extra directory).
- Reproduce: the two mutants above in a temporary copy.
- Expected: the header test also checks `Extra: DIR (read)` for `audit ID` on review and `Extra: DIR (write)` for `close ID`.

### lead-5 (P3) The linked-worktree condition of the Git warning has no test

- Kind: normal use
- Where: `src/loop/write_dirs.rs` `git_warning` (`common == own`).
- Problem: mutant `if allowed.iter().any(...)` without `common == own` is not caught by `loop_write_dirs_warn_about_the_git_directory_of_a_linked_worktree`: its "no warning" case is a plain repository whose `.git` is inside the directory. With the mutant, a repository made with `git init --separate-git-dir OUTSIDE` gets a warning that wrongly calls it a linked worktree. Today the code gives no warning (probe: `Git warning` not in `config --show`).
- Reproduce: mutant above; `cargo test --test cli loop_write_dirs_warn` passes.
- Expected: a test that a directory that is not a linked worktree, with its Git directory outside the list (`--separate-git-dir`), gives no Git warning.

## Verified claims

- Round 02 D1 (navigator only warns): `loop_write_dirs_refused_entry_only_warns_the_navigator` passes in the full suite; probe: `navigate load` with a refused entry exits 0 and shows the warning. Done.
- Round 02 D2 (Write dirs for an invalid global file): `loop_write_dirs_show_in_config_with_an_invalid_global_file` passes. Done.
- Round 02 D3 (snapshot): `tests/snapshots/loop/config/json-encoding/expected.json` call 3 has `Write dirs: none (not set)` (diff read); full suite passes. Done.
- Gates (my runs in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo test`: 14 + 189 + 1100 (1 ignored) + 23 passed, 0 failed.
- Point 4: `agent_args` (`src/loop/session/process.rs:102`) gets the extra directories from `info` `write`, set only when `key_writes_extra` (dev, closer). Claude, agy, codex new and resumed are tested (`loop_write_dirs_reach_*`); the opencode, devin, pi line is tested.
- Point 7 and the preparation stop: probe `navigate cruise` with a refused entry: the stop shows `Write dirs: none (not set)` and `Write dirs: "nowhere": the directory does not exist`, exit 0.
- Help: `blt-loop help` lists no loop file keys, so it does not disagree with README; `loop/README.md` and `README.md` have the new section; `loop/roles/config.md` keeps `write`.
- Contract notes: the issue has no `Contract notes:` IDs; the handoff section is empty. Nothing missing.
- Mutants (temporary copy, only the tests of the point):
  - point 1 form: drop the control character check: killed.
  - point 2: accept `write` as a key in `.blt/loop.json`: killed.
  - point 3: drop hidden-home check, parent-of-root check, parent-of-home check, not-a-directory check: all killed. Drop the `session_start` refusal only: survived, because `launch_session` also refuses; drop both: survived (lead-2).
  - point 4: extra dirs for every role (`if true`): killed; drop `closer` from `key_writes_extra`: killed (unit test); drop `pi` from the no-option line: killed; worker takes only the first extra dir: killed.
  - point 5: `header(true)` in `review_role.rs`: survived (lead-4); drop the closer header line: survived (lead-4).
  - point 6: drop the `allowed` check: killed; drop the linked-worktree check: survived (lead-5).
  - point 7: drop the preparation stop lines: killed.
  - The README, help and `common.md` sentence are text: no mutant.
- Case list:
  - files: checked by a probe. Empty global loop file: `Write dirs: none (not set)`. Unreadable extra directory (mode 000): accepted and shown as `Extra: DIR (read)`. Unreadable global loop file (mode 000): `design` starts with no `Extra:` line and no message (the same as other settings before this change; dev gets no extra directory, so it fails closed). Missing file and not a directory: tested.
  - a tool failing in the middle: not used here, because the change writes no files; the only tool is `git rev-parse`, and when it fails `git_line` gives no warning (code read).
  - parallel work: not used here, because the resolver keeps no state; each launch writes its own `info` file.
  - the repository: checked by a probe. A linked worktree is tested; a `--separate-git-dir` repository gives no warning (probe). A submodule as an extra directory gets no warning, as the contract asks only about linked worktrees (code read: `common == own`).
  - the system: checked by a probe for a tab in a real path (lead-1). Windows drive root: not used here, no Windows; the code uses `parent().is_none()`. Letter case: the root key is the same text as for `navigator` entries (`navigator_entry`), as the architecture says.
  - a run started again or stopped: codex resume reads the same `info` `write` field (tested); a change of the global file applies to the next launch, as the architecture says.

## Not verified

- A newline in a real extra path (lead-1 group): would be confirmed by the same probe with `a\nb`.
- The Git warning does not count the session tmp directory as allowed (`resolve` gets root, worktree and extra dirs). The tmp directory is new and random for each session, so a Git directory cannot be in it; no effect found.
