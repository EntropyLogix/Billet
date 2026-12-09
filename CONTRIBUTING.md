# Contributing to Billet

## Report a bug or an idea

Open a [GitHub issue](https://github.com/EntropyLogix/Billet/issues/new/choose)
with the bug form or the idea form. You do not need `blt` to report. The owner
moves the issues to do into the project's `blt` registry.

Report a security problem in private. See [SECURITY.md](SECURITY.md).

## Send a change

1. Fork the repository and make a branch from `main`.
2. Make the change. Keep one change in one pull request.
3. Pass the gates from [Development](README.md#development) in the README:

   ```sh
   cargo fmt --all -- --check
   cargo test --locked --lib --test cli
   cargo +1.89 test --locked
   cargo clippy --locked --all-targets -- -D warnings
   ```

   The tests need `git` and `jq` on `PATH`.
4. Open a pull request to `main`. The `ci` checks must pass before it is
   merged. Pull requests are merged with rebase, so history stays linear.

### With `blt-loop`

If you work in a fork with [blt-loop](loop/README.md#work-in-a-fork), keep
the remote `upstream` (this repository) and the remote `origin` (your fork).
After the closer closes an issue, `blt-loop contribute ID` makes the branch
`contribute/KEY`, runs the gates, pushes it to your fork and opens the pull
request; it needs `gh`. The maintainer reviews and takes the pull request
with `blt-loop receive N` in the main checkout of upstream. After the
merge, `blt-loop sync` takes the new upstream work and gives new numbers
to the issues that are only in your fork. If sync stops at a conflict,
run `git rebase upstream/main` by hand. For each issue that is closed
upstream, take upstream's copy of its files under `.blt/`, and fix only
the files that Git names. Then run
`blt-loop sync` again. Without blt-loop, make the pull request by hand with
the steps above.

If `blt-loop receive N` asks for changes, run the commands from the
comment in the fork's main checkout. The commands use the issue key,
which stays the same when sync changes the issue number. Run sync,
reopen the issue if it is closed, and add the notes. Then start the work
and wait until the issue is closed before you run contribute.

### Commits

The commit subject is a short English imperative, capitalized, with no
trailing period, no prefix and no issue number. Example: `Add the idea form`.

### Text that agents read

Write text that agents read in Basic English: as few words as possible, clear,
one meaning. See [AGENTS.md](AGENTS.md).

### Issues in `blt`

Your pull request may add an issue with `blt add TITLE --body TEXT --proposed`,
but it does not need to. An issue added in a fork can get a number that `main`
already uses (see [Issue numbers](README.md#issue-numbers)). The owner may then
give it a new number.
