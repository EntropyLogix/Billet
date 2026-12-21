# Audit: B109, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `45779a165621f40cae59cf33f821e434d22e8a7a`,
diff `711b6cc705ae`, untracked `8e109041d139`. Read the diff from the
base and the new `src/loop/remote.rs`. Worktree status did not change.

## Findings

### lead-1 (P1) An SSH fetch alias with an underscore loses the fork owner

- Kind: normal use
- Where: `src/loop/remote.rs:1-9,81-97`,
  `src/loop/sync/contribute.rs:32-35,73-96,1563-1570`.
- Problem: `scp_like` now requires the alias to pass the DNS host
  check. OpenSSH accepts `github_work` as an alias, but the check rejects
  `_`. The old code read the fork owner from this URL. The new code
  leaves the owner off the PR head after pushing the branch.
- Reproduce: In a scratch copy, change `github-work` to `github_work`
  in the offline test at `tests/cli.rs:41852`. The case with
  `git@github_work:CONTRIB/REPO.git` for fetch and HTTPS for push gets
  through the push and calls `gh pr create` with `--head contribute/...`.
  The owner assertion fails at `tests/cli.rs:41950`.
- Expected: Resolve a valid SSH alias and keep the fork owner in
  `--head CONTRIB:contribute/...`.

### lead-2 (P1) The SSH push check drops the user from the URL

- Kind: normal use
- Where: `src/loop/remote.rs:81-97`,
  `src/loop/sync/contribute.rs:270-306,323-331,489-511`.
- Problem: Git passes the URL user to SSH. The host check passes only
  the alias, so SSH can pick a different host when the config matches
  the user. This refuses a GitHub push that worked with matching HTTPS
  fetch URLs before the new push check.
- Reproduce: In the same offline test, keep `git@github-work` and
  replace `Host github-work` in the SSH config with
  `Match originalhost github-work user git`. With this config,
  `ssh -G` for `git@github-work` reports `ssh.github.com:443`; for
  `github-work` it reports `github-work:22`. The push case stops at
  step 1 with exit 2 and says the fork push host is not `github.com`
  (`tests/cli.rs:41934`).
- Expected: Check the host that SSH selects for the URL user. Keep
  same-service push working and still refuse a push to another service
  before writes.

## Verified claims

- No contract note IDs in `blt show B109`; the handoff lists none.
- Round 04 D1: The named alias test at `tests/cli.rs:41852` passes for
  the plain `Host` rule in push, fetch and upstream URLs. It checks
  the pushed ref, login host and PR head owner at `:41934-41955`.
  `:42087` checks both wrong-service aliases, exact advice, and no
  hold, lock, cleanup, `gh`, Git write or repo change. Direct SSH on
  port 443, separate URLs and wrong-service push URLs also pass
  (`:41704`, `:41763`, `:41961`). The two scratch cases above show
  what still breaks in D1.
- Contract 1: `tests/cli.rs:41351`, `:41466`, `:50785` and `:50846`
  pass. They check the host, manual `Next:` and repo state, including
  a check for holds during login. `:50734` checks GitLab before URL
  path checks, for list and numbered receive. Scratch mutants that
  drop GitLab from the known hosts fail at `:41381` and `:50765`.
- Contract 2: `tests/cli.rs:42214`, `:51055` and `:46953` pass.
  They check the login and repo for `contribute` on GitHub and
  Enterprise, the merge on `github.com`, and the normal Enterprise
  receive path to audit. `:50376` lists PRs on the Enterprise fixture.
  A scratch mutant that checks the `github.com` login for every
  `contribute` remote fails at `:42259`. A mutant that runs `ssh -V`
  in place of `ssh -G` fails at `:41934`.
- Contract 3: standalone `sync` has no `gh` step
  (`src/loop/sync.rs:640-659,1768-1785`). `tests/cli.rs:40594` passes
  on GitLab URLs with no `gh` on `PATH`. A scratch mutant that makes
  standalone `sync` need `gh` fails at `:40637`.
- Contract 4: `README.md:758-759` and `loop/README.md:653-654` match
  the Git and `gh` paths in the code. No mutant for text.
- Files: checked by a probe. `tests/cli.rs:40922` removes remotes; the
  alias tests make their own SSH files and the host tests set URLs by
  hand. Unreadable or empty SSH files are not used here, because they
  do not give an alias to check in the normal-use repair.
- Tool failure and writes: checked by a probe. `tests/cli.rs:43643`
  stops at failed steps and does not push; `:44830` checks refs after a
  failed fetch. The push URL read failure is still a prior proposal.
- Parallel work: checked by a probe. `tests/cli.rs:41466`, `:41595`,
  `:50846` and `:50926` check no new hold or lock and keep those of
  other runs. An outside move of `main` is not used here, because the
  host check reads the remote config in the current checkout.
- Repository: checked by a probe. `tests/cli.rs:47508` checks a nested
  checkout and `:50446` lists a renamed issue. Submodules and long
  history are not used here, because the new host check reads the
  remote config, not the tree or log.
- System: checked by a probe on Linux with Git 2.43.0 and OpenSSH 9.6.
  Host case and drive paths have unit checks in `src/loop/remote.rs`.
  Windows Clippy passes. Long paths and file name case are not used
  in the alias comparisons.
- Restart and stop: checked by a probe. `tests/cli.rs:43643`, `:43969`
  and `:49161` check retry, stale lock cleanup and stop cleanup.
- Gates passed: `cargo fmt --all -- --check`,
  `cargo clippy --locked --quiet --all-targets -- -D warnings`,
  `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings`,
  `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`
  and `git diff --check`. Both full runs passed 1,014 tests with one
  ignored. The cruise test named in the handoff passed in both runs.

## Not verified

- No real service calls or run on another OS, Git version or file
  system that ignores file name case.
- The round 03 bracketed IP proposal and round 04 failed push URL
  read proposal were not reopened.
