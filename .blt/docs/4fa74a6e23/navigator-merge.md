# Rebase of B296 on main: how to join the two sides

The navigator says yes to this conflict, also for a new key, for the files `src/loop/help.rs`, `src/loop/navigate/load.rs`, `src/loop/navigate/talk.rs`, `src/loop/navigate/hook.rs`, `src/loop/navigate.rs`, `loop/roles/navigator.md`, `loop/README.md`, `tests/cli.rs` and the snapshots. Another file: ask.

Main has B301 (read its description and `.blt/docs/0297f2a367/review/`), B298, B294, B280. Keep both sides whole:

- From B301: the owner of a session (one project only, `root` file, `--list` registers nothing, the one line in another project), the talk part before the notes and the read line once more at the end, the first line for a long output, the hook with `--days 1` at 60 KB or more, `[image]` parts, `started` is not written any more.
- From B296: everything of `navigate compact`, `--full`, the kept forms, the two sizes in `--list`, the draft notices, also in a refusal.
- Where they meet: `load --list` in another project shows compact sizes and registers nothing. `navigate compact` in another project does not register this session there and says so, as `load` does. The size that the hook uses for 60 KB is what a load reads: with a compact file its size. The draft notice stands with the lists, before the notes. The long-output line and the read line first hold for `navigate compact` too.
- `loop/roles/navigator.md`: the sentence of B301 on days after a compaction stays; the points of B296 on compact and draft stay.
- Snapshots: make them again from the merged code in the way the repository does it, then read the diff.

Add a test for each point under "Where they meet" that has none. No amend after the rebase. Then all gates. Push nothing.
