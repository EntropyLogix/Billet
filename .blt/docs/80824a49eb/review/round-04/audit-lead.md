# Audit: B109, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `45779a165621f40cae59cf33f821e434d22e8a7a`,
diff `3cd7e0ac304c`, untracked `e779ebfb8827`. Read the diff from the
base and the new `src/loop/remote.rs`. Worktree status did not change.

## Findings

### lead-1 (P1) Contribute refuses an SSH alias for the GitHub fork

- Kind: normal use
- Where: `src/loop/sync/contribute.rs:381-405`, `src/loop/remote.rs:69-79`.
- Problem: The push check compares the name in the SSH URL, not the
  service that SSH uses. It refuses a GitHub fork when an SSH alias
  selects an account or port on GitHub. Before round 04, this setup had
  matching HTTPS fetch hosts and did not hit a push host check.
- Reproduce: Use `https://github.com/OWNER/REPO.git` and
  `https://github.com/CONTRIB/REPO.git` for fetch. Set the push URL to
  `git@github-work:CONTRIB/REPO.git`. Set `Host github-work` with
  `HostName ssh.github.com` and `Port 443` in the SSH config.
  `ssh -G` showed `hostname ssh.github.com` and `port 443`. With local
  Git transport and a `gh` stub, `contribute` stopped at step 1 with
  `the fork push host github-work is not the upstream host github.com`.
  Changing only the push URL to
  `ssh://git@ssh.github.com:443/CONTRIB/REPO.git` pushed the branch and
  opened the stub pull request.
- Expected: Separate HTTPS fetch and SSH push URLs still work when
  they reach the same GitHub service, as required by round 03 D2.
  A push to a different service is still refused before writes.

### lead-2 (P1) A failed push URL check lets contribute push to GitLab

- Kind: forced failure
- Where: `src/loop/sync/contribute.rs:289-305`, `:381-405`, `:1415-1419`.
- Problem: If Git fails to list push URLs, preflight uses the fetch URL
  instead. That URL does not prove where `git push origin` will go.
- Reproduce: Use GitHub fetch URLs and the push URL
  `git@gitlab.com:CONTRIB/REPO.git`. In the local Git and `gh` probe,
  make `git remote get-url --push --all origin` exit 1 and let other
  Git calls run. `contribute` exited 0, passed the push step, and opened
  the stub pull request. The local SSH stub saw a receive-pack call for
  `gitlab.com`.
- Expected: If the tool cannot read the push URLs, stop before writes
  and tell the person how to check the remote. Proposal only for this
  round: the probe needed a forced Git failure.

## Verified claims

- No contract note IDs in `blt show B109`; the handoff lists none.
- Round 03 D1: `tests/cli.rs:41704` checks the direct SSH endpoint on
  port 443. It checks the pushed ref, `gh auth status --hostname
  github.com` and the PR head owner. The unrelated fork refusal still
  passes (`:41595`). The unit assertions in `src/loop/remote.rs:159-164`
  also pass. The scratch mutant that drops the GitHub SSH endpoint
  fails the port 443 test at `tests/cli.rs:41741`.
- Round 03 D2: The direct GitLab, unknown and second push URL cases at
  `tests/cli.rs:41852` check exact advice, no hold or lock, no cleanup,
  no Git writes, no `gh` and no repo change. The direct HTTPS and SSH
  pairs work in all three cases at `:41763`. A mutant that reads only
  the first URL fails the second URL case at `:41938`. See `lead-1` for
  the SSH alias case and `lead-2` for the forced Git failure.
- Contract 1: `tests/cli.rs:41351`, `:41466`, `:50302`, `:50498`,
  `:50549` and `:50610` check the host advice, manual `Next:` and no
  change for GitLab and unknown hosts, for both forms of `receive`
  where used. A mutant that stops marking GitLab as non-GitHub in
  `receive` fails at `:50326`.
- Contract 2: On the named hosts, `tests/cli.rs:41978` checks both
  GitHub and Enterprise login hosts and the PR target. `:50819`
  checks the merge on `github.com`; `:46717` reaches the audit on
  the Enterprise fixture and checks refusal on a bad login. See
  `lead-1` for the GitHub setup with an SSH alias.
- Contract 3: `src/loop/sync.rs:1768-1784` uses no `gh` for standalone
  `sync`. `tests/cli.rs:40594` runs it with GitLab URLs and no `gh` on
  `PATH`; it checks success and unchanged state. A mutant that adds
  GitHub preflight to standalone `sync` fails at `:40637`.
- Contract 4: `README.md:758-759` and `loop/README.md:653-654` match
  the Git and `gh` paths in the code. No mutant for text.
- Files: checked by a probe. Missing `origin`, an empty URL, and
  unreadable Git config stopped. A URL set by hand gave the GitLab
  advice.
- Tool failure and writes: checked by a probe. The push URL read
  failure reached a write path (`lead-2`). The failed-step fixture
  at `tests/cli.rs:43407` checks that no branch is sent after a
  failed build step. The sync conflict fixture at `:40879` checks
  rollback.
- Parallel work: checked by a probe. The fixtures at `tests/cli.rs:3234`,
  `:41466`, `:41595` and `:50690` keep live holds and locks. A change
  to the source checkout's `main` is not used here, because the audit
  uses the fixed worktree and host preflight uses its remote config.
- Repository: checked by a probe. A nested checkout used its own
  `origin`; `tests/cli.rs:50210` lists a renamed issue. Submodules and
  long history are not used here, because host preflight reads a
  remote URL, not submodule files or history.
- System: checked by a probe on Linux with Git 2.43.0, a 552-byte
  checkout path, and `git@GitLab.COM.:group/subgroup/repo.git`.
  Drive paths are covered by `src/loop/remote.rs:132-143`. See
  "Not verified" for other systems.
- Restart and stop: checked by a probe. A repeated refusal had the
  same output. The fixtures at `tests/cli.rs:43407` and `:43733`
  check a retry after a failed step or a killed run.
- Gates passed: `cargo fmt --all -- --check`, `cargo clippy --locked
  --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`,
  `cargo +1.89 test --locked --quiet` and `git diff --check`. Each full
  test suite passed 1012 tests with 1 ignored. The first `+1.89` run
  failed in the unrelated cruise test at `tests/cli.rs:15491`. It read
  a wait line from `Issues:` instead of `Step: closer`. The isolated
  test and the full retry passed.

## Not verified

- No real service calls. No run with another OS, another Git version
  or a file system that ignores case. Host name case does not depend
  on file name case.
- The bracketed IP proposal from round 03 was not reopened.
