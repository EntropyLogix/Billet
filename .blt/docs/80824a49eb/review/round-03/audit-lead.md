# Audit: B109, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `45779a165621f40cae59cf33f821e434d22e8a7a`,
diff `759fc4a2f8a7`, untracked `2e4424f8d252`. Read the diff from the
base and the new `src/loop/remote.rs`. The worktree did not change.

## Findings

### lead-1 (P1) Contribute rejects GitHub SSH on port 443

- Kind: normal use
- Where: `src/loop/sync/contribute.rs:307-335`, `src/loop/remote.rs:62-74`.
- Problem: The fork check treats Git's SSH server name as the GitHub
  service name. `ssh.github.com` is a GitHub SSH endpoint, not a fork on a
  different service. A valid GitHub fork is refused.
- Reproduce: Use upstream `https://github.com/OWNER/REPO.git`, origin
  `ssh://git@ssh.github.com:443/CONTRIB/REPO.git`, and a `github.com` login.
  Run `contribute ID`. In an offline `Fork` fixture with local Git and a
  `gh` stub, it stopped at step 1 with `the fork host ssh.github.com:443 is
  not the upstream host github.com`. With only this host mismatch check
  bypassed for that endpoint in the scratch copy, the same run opened
  the stub pull request.
- Expected: The GitHub SSH endpoint on port 443 works with the GitHub
  HTTPS upstream. A fork on another service is still refused.

### lead-2 (P1) Contribute does not check the fork push host

- Kind: normal use
- Where: `src/loop/sync/contribute.rs:291-308`, `:520-524`, `:1333-1359`.
- Problem: Preflight reads the fetch URL of `origin`, but `git push
  origin` can use a separate push URL. The check lets the command start
  sync and build the branch even if the fork push goes to a non-GitHub
  host.
- Reproduce: Use GitHub for upstream and the fetch URL of `origin`; set
  `git remote set-url --push origin https://gitlab.com/CONTRIB/REPO.git`.
  Run `contribute ID` with a GitHub login. The offline `Fork` probe used
  local fetches and blocked external transport. It reached step 5,
  tried the push, and stopped with `fatal: transport 'https' not allowed`
  and advice to fix origin access, not a GitHub-only message.
- Expected: Name the push host and give a manual `Next:` before any
  change. Keep separate fetch and push URLs when both reach the right
  GitHub service.

## Verified claims

- No contract note IDs in `blt show B109`; the handoff lists none.
- Round 02 D1: `loop_contribute_refuses_a_fork_on_another_host_before_writes`
  (`tests/cli.rs:41595`) checks the `Next:`, no hold or lock during Git,
  and no worktree cleanup. It also keeps an existing hold and lock.
  This case passes. `lead-1` and `lead-2` cover two other fork setups.
- Round 02 D2: `loop_receive_refuses_an_unknown_host_before_the_github_path`
  (`tests/cli.rs:50275`) checks both receive forms for a subgroup path,
  an HTTP URL and an SSH URL with no user. It checks the host advice,
  manual `Next:`, no change and no pull request calls. All pass.
- Round 02 D3: `loop_receive_refuses_login_before_the_number_hold`
  (`tests/cli.rs:50336`) sees no hold or lock while `gh` checks login.
  The scratch mutant that moves the hold before the `gh` checks fails
  at `no hold during the login check`.
- Changes 1 and 2: The GitLab and unknown-host tests for `contribute`
  and both receive forms pass (`tests/cli.rs:41351`, `:41466`, `:50028`,
  `:50149`, `:50224`, `:50275`). They check the message, `Next:` and
  repo state. Git transports other than files are blocked in the
  refusal fixtures. The positive tests go on to open, list or take a
  pull request (`tests/cli.rs:41704`, `:46443`, `:49866`, `:50545`).
  A scratch mutant that stops marking GitLab as non-GitHub fails both
  `refuses_hosts_that_are_not_github` tests without network access.
  A mutant that marks the Enterprise hosts as non-GitHub fails the
  positive contribute test and the receive safety test.
- Change 3: `src/loop/sync.rs:1768-1784` uses the Git-only path.
  `loop_sync_uses_git_only_on_any_host` (`tests/cli.rs:40594`) passes with
  a GitLab URL and no `gh` on `PATH`. A scratch mutant that requires
  `gh` in `Sync::go` fails at `tests/cli.rs:40637`.
- Change 4: `README.md:758-759` and `loop/README.md:653-654` say that
  the loop works with any Git host, `contribute` and `receive` use
  GitHub, and `sync` uses Git only. The command paths match. No text
  mutant was needed.
- Files: checked by a probe. Missing and empty `origin`, unreadable
  Git config, and Git config made by hand give a clear stop or the
  expected host advice. None leaves a hold or lock.
- Tool failure and writes: checked by a probe. The failing `gh` login
  leaves state unchanged; the Git push probe finds the late failure
  in `lead-2`. The sync conflict test also checks that main stays put.
- Parallel work: checked by a probe. The refusal fixtures keep active
  holds and fork or receive locks. The receive test for another issue's
  live session checks that its staged and unstaged files stay intact.
- Repository: checked by a probe. A nested checkout uses its own
  `origin`, and the renamed-issue list test passes. Submodules and long
  histories are not used here, because host refusal reads remote
  config and does not walk history or submodules.
- System: checked by a probe on Linux with Git 2.43.0, a 533-byte
  checkout path, and `git@GitLab.COM.:group/subgroup/repo.git`.
  The parser unit test checks drive-letter paths. See "Not verified"
  for other systems.
- Restart and stop: checked by a probe. Repeated refusal gives the same
  result with no extra state. The tests for a stopped sync or contribute
  run and for a lock left by a killed run pass.
- Gates passed: `cargo fmt --all -- --check`, `cargo clippy --locked
  --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`
  (1009 passed, 1 ignored), and `git diff --check`.

## Not verified

- Proposal, not a change request: a scratch `origin` of
  `https://[2001:db8::2]/owner/repo.git` gets a path error from both
  receive forms, not host advice. It stops without changes. Check
  bracketed IP hosts in a later URL issue if needed.
- No real GitHub or GitLab calls. No run on another OS, a different
  Git version or a file system that ignores case. The host check does
  not read file names to compare host names.
