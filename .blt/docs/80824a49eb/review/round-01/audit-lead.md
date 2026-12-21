# Audit: B109, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `45779a165621f40cae59cf33f821e434d22e8a7a`, diff `9eeceed5e59e`, untracked `eb9933c2c879`. The probes left the worktree unchanged.

## Findings

### lead-1 (P1) Host refusal can change the repository

- Kind: normal use
- Where: `src/loop/sync/contribute.rs:468-470`, `src/loop/sync.rs:304-325`, `src/loop/receive/preflight.rs:233-267`.
- Problem: `contribute` and `receive N` take the number hold before checking the host. An active or left-behind hold hides the host refusal. `contribute` also takes the fork lock; its cleanup runs `git worktree prune` even when it refuses the host. This removes worktree records on a path that must change nothing.
- Reproduce: Use a temporary repo with valid GitLab `origin` and `upstream`. A Git shim sees `.blt/.hold.tmp-hold` when the commands read the remote. With an active or left-behind hold already there, both stop on the hold instead of naming GitLab. Add a linked worktree, move its directory, and set `gc.worktreePruneExpire` to `now`. Run `contribute` for a closed issue. It prints the GitLab refusal, but the prunable worktree entry disappears from `git worktree list --porcelain`.
- Expected: Decide the host and login refusal before taking a hold or lock or running cleanup. Leave refs, files, holds and worktree records as they were.

### lead-2 (P2) Missing gh hides the host advice in receive

- Kind: normal use
- Where: `src/loop/receive/list.rs:32-47`, `src/loop/receive/preflight.rs:189-205`.
- Problem: Both receive forms check for `gh` before they read `origin`. When `gh` is absent they tell people on GitLab to install it. On an unknown host they omit both the Enterprise and unsupported-host cases.
- Reproduce: With Git and `blt` on `PATH` but no `gh`, set `origin` to `https://gitlab.com/OWNER/REPO.git`, then to `https://ghe.example/OWNER/REPO.git`. Run `receive` and `receive 7` for each. All four runs print `Next: install gh: https://cli.github.com/`.
- Expected: Name the host, explain the GitHub limit, and give a manual `Next:` for both hosts. For the unknown host, explain when to install and log in with `gh`, and when it cannot help. Keep install advice on `github.com`.

### lead-3 (P2) GitLab paths can hide a known host in receive

- Kind: normal use
- Where: `src/loop/receive/preflight.rs:249-267`, `src/loop/receive/list.rs:74-92`, `src/loop/receive.rs:851-879`.
- Problem: Both receive forms validate the GitHub repository path before they check the host. A GitLab project in a subgroup never reaches the host check. A GitLab URL with `http://` has the same result.
- Reproduce: With a `gh` stub on `PATH`, set `origin` to `https://gitlab.com/GROUP/SUBGROUP/REPO.git` or `http://gitlab.com/OWNER/REPO.git`. Run `receive` and `receive 7`. Both tell the person to set a GitHub-shaped URL and give no manual `Next:`.
- Expected: Name `gitlab.com` and give the manual Git and web page steps without requiring a GitHub-shaped repository URL.

### lead-4 (P2) Contribute misses a GitLab SSH URL without a user

- Kind: normal use
- Where: `src/loop/remote.rs:7-11`, `src/loop/sync/contribute.rs:281-301`.
- Problem: Git allows `HOST:PATH` with the SSH user set in SSH config. The host check needs an `@` and misses `gitlab.com` in that form.
- Reproduce: Set `upstream` to `gitlab.com:OWNER/REPO.git` and `origin` to `gitlab.com:OWNER/FORK.git`. Run `contribute` for a closed issue with no `gh` on `PATH`. It asks to install `gh` and does not name the host.
- Expected: Give the same refusal and manual `Next:` as for `git@gitlab.com:OWNER/REPO.git`. Keep local paths distinct from remote URLs.

### lead-5 (P2) The refusal tests can use the network

- Kind: forced failure
- Where: `tests/cli.rs:41297-41335`, `tests/cli.rs:49684-49730`.
- Problem: The GitLab refusal fixtures point real Git at `gitlab.com`. They rely on the code under test to avoid network access.
- Reproduce: In a scratch copy, skip the known-host check (mutant M1). Both tests reach `git ls-remote` on `https://gitlab.com/OWNER/REPO.git/` and get a remote project-not-found response. I did not block Git transport for this mutant. It made read requests for the fake fixture URL; it did not call push.
- Expected: Block external Git transport in the fixtures. The tests must fail offline when the host check is gone.

### lead-6 (P3) The sync test does not remove gh

- Kind: normal use
- Where: `tests/cli.rs:40547-40585`, `tests/cli.rs:42774-42794`, `tests/cli.rs:40054-40071`.
- Problem: The handoff says the test runs without `gh`. The helper puts the fixture `gh` on `PATH`, and the stub does not log `--help` or `--version`, so the empty log also cannot prove no calls.
- Reproduce: Follow `contribute_shim` to `f.command(&f.fork, &[], true)`. The success case uses that command and checks only that `gh.log` was not written.
- Expected: Test a successful GitLab sync with no `gh` on `PATH`, and state what the test proves in the handoff.

## Verified claims

- `cargo fmt --all -- --check` and `cargo clippy --locked --quiet --all-targets -- -D warnings` passed. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed 1,001 tests with one ignored fixture.
- The full suite ran the handoff tests. Exact `Next:` and post-run state checks are at `tests/cli.rs:41326-41335`, `41365-41375`, `49707-49744` and `49762-49798`. They pass with the fixture tools. They do not check for changes during preflight or the cases in the findings.
- `contribute` opened PRs on both host fixtures (`tests/cli.rs:41420-41439`). `receive 7` passed on `github.com` and on Enterprise fixture `example.test` (`tests/cli.rs:49826-49837`, `45324`). The list form passed on `example.test` (`tests/cli.rs:49565-49588`).
- `src/loop/sync.rs:618-635` calls the `gh` preflight only for `contribute`. A local Git probe rewrote the GitLab URL to a local remote and used a `PATH` without `gh`: `sync` took 15 commits including a rename, then ran again with no new commits.
- `README.md:758-768` and `loop/README.md:653-675,711-719` match the GitHub PR scope and the Git-only remote steps of standalone `sync`. The text points need no mutant. The handoff has no contract notes.
- Mutants in a scratch copy: M1 skipped the known-host check; both refusal tests failed (`tests/cli.rs:41326`, `49707`). M2 forced auth failure on Enterprise after a good login; the `contribute` and `receive` list success tests failed (`41420`, `49565`). M3 ran the PR host check for standalone GitLab `sync`; the Git-only test failed (`40582`). M4 used public GitHub login advice for unknown hosts; both refusal tests failed (`41365`, `49762`).
- Files: checked by a probe. With `gh` present, a missing origin, a failed Git config read and empty URL output refused without a lasting change. The active and left-behind hold cases are in lead-1.
- A tool failing in the middle: checked by a probe. Forced failure of the Git config read did not leave a hold, ref or worktree change. The successful `contribute` refusal still pruned worktree data in lead-1.
- Parallel work: checked by a probe with an active hold from another loop. Other issues changing project `main` are not used here, because the host check needs only the selected checkout and remote URLs; the sync probe used new commits on an upstream `main`.
- Repository: checked by a probe with a linked checkout, a prunable worktree, a rename and 15 incoming commits. Submodules are not used here, because the new checks read only the top repo's remotes and do not walk its tree.
- System: checked by a probe on Linux and Git 2.43.0, with a long checkout path and mixed-case `GITLAB.COM.`. Another OS, Git version and a case-insensitive file system were not used here, because the new checks compare host text rather than file names.
- Run again or stopped in the middle: checked by a probe. The host refusal repeated with unchanged refs and files in a clean repo. A hold left by an earlier process hides the refusal (lead-1). A successful sync also ran again with no new commits.

## Not verified

No live GitHub or Enterprise account was used. The positive cases use a `gh` stub and local Git repos.
