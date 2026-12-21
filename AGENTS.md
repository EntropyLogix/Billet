# Working in this repository

- Commit only when explicitly asked in the current conversation; push only
  when asked separately. A commit contains only the current task. Subject: a
  short English imperative, capitalized, no trailing period, no prefix, no
  issue number.
- No AI attribution in commits or pull requests (no `Co-authored-by`,
  `Claude-Session`, or "Generated with" lines). Many models write the code,
  so who did what is in `blt-loop stats` and issue documents.
  `.githooks/commit-msg` removes these lines from commit messages; run
  `git config core.hooksPath .githooks` once in each clone.
- Every issue is worked on its own branch in a linked worktree next to the
  main checkout (`../Billet-bN`), created from the current `main`, and
  integrated with `git rebase main` and `git merge --ff-only`. Create new
  issues with `blt add` in the `main` checkout, so numbers are not duplicated.
- Put temporary files in the project's `tmp/`, not in `/tmp`. Run tests and
  gates with the default `TMPDIR`. Send nothing from the repository off this
  machine without an explicit request.
- Wait for a long process to finish instead of polling it; then check its exit
  code once.
- Before handing work over, pass the gates from the README: `cargo fmt`,
  `cargo clippy -D warnings` and the full test suite.
- No comments in code, except for an external constraint the code cannot
  express.
- Write all text that agents read in Basic English, also when you change it.
  Goal: as few tokens as possible, clear, one meaning. Examples:
  `loop/SKILL.md`, `loop/roles/*.md`, `loop/templates/*.md`,
  `src/instructions.rs`, help and messages in `src/*.rs`, issue descriptions
  and notes. Auditors: check it.

This project tracks work with `blt` (https://github.com/EntropyLogix/Billet): if the `blt` workflow is not already in your context, run `blt start` and follow its rules; if `blt` is missing, ask a person to install it.
