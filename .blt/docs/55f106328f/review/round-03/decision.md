# Decision: B298, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Give each extra directory to the agent as one whole path

- Change: a real extra path with a tab or a newline must not be split or cut. Either keep the list in `info` in a form that holds any path, or refuse such an entry with a message that names it (in `config --show` as a refused entry, and as a role start refusal).
- Where: `src/loop/write_dirs.rs` (`encoded`, `decode`, `resolve`), `src/loop/session.rs:1557`, `src/loop/session/worker.rs:89`.
- Done when: a test with a link to a directory named `a<TAB>b` shows that the dev session gets no `--add-dir` for a part of that path (it gets the whole path, or the entry is refused). From lead-1.

### D2 (P2) Test the refusal of `session start`

- Change: add a test: with a refused `write` entry, `session start ID dev` and one read role (for example `design`) exit with the `blt-loop:` message and the `Next: fix "write" ...` line, and no agent is called.
- Where: `tests/cli.rs`.
- Done when: the test passes, and it fails when both `crate::write_dirs::refuse` blocks in `src/loop/session.rs` are removed. From lead-2. Contract point 3.

### D3 (P3) Make the navigator warning match the refusal

- Change: the warning at `src/loop/navigate.rs:2636` must not say that only dev and closer do not start. It says that role starts for this project are refused until `write` is fixed, in Basic English.
- Where: `src/loop/navigate.rs:2636`, the test `loop_write_dirs_refused_entry_only_warns_the_navigator`.
- Done when: the changed test asserts the new text. From lead-3.

### D4 (P3) Test the `Extra:` header of the auditor roles and the closer

- Change: the header test also checks `Extra: DIR (read)` for `audit ID` on an issue in review, and `Extra: DIR (write)` for `close ID`.
- Where: `tests/cli.rs` (`loop_write_dirs_show_in_role_headers` or a new test).
- Done when: the test fails with `header(true)` in `src/loop/review_role.rs:588`, and fails when the header line in `src/loop/close.rs:1967` is removed. From lead-4.

### D5 (P3) Test that a directory that is not a linked worktree gives no Git warning

- Change: add a case: a repository made with `git init --separate-git-dir DIR`, DIR outside every directory the role gets, gives no `Git warning` in `config --show`.
- Where: `tests/cli.rs` (`loop_write_dirs_warn_about_the_git_directory_of_a_linked_worktree`).
- Done when: the case fails when the `common == own` condition in `git_warning` is removed. From lead-5.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 02 navigator note: "Only the start of a role that writes (developer, closer) and the preparation stop refuse." | Not taken as a contract change. The issue description (point 3) was not changed and still says that every command that starts or prints a role refuses; point 7 says the preparation stop shows the lines. The code follows the description (the preparation stop shows the refused entry and does not refuse, probe). If the navigator wants the narrower rule, it must change point 3 of the description; then D3 changes with it. |

## Decided by the person

None. No contract point is changed in this round.

## Sources

- `blt show B298`
- `.blt/docs/55f106328f/architecture.md`
- `.blt/docs/55f106328f/review/round-03/handoff.md`
- `.blt/docs/55f106328f/review/round-02/decision.md`
- `.blt/docs/55f106328f/review/round-03/audit-lead.md` (the only report of this round)
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` in the worktree
- probes and mutants in a temporary copy (see the audit report)
