# Audit: B109, round 02 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `45779a165621f40cae59cf33f821e434d22e8a7a`, diff `39ad6f6ad4bb`, untracked `208b76282e2e`. `git diff --check` passed. The probes left the worktree unchanged.

## Findings

### lead-1 (P1) Contribute misses an unknown fork host

- Kind: normal use
- Where: `src/loop/sync/contribute.rs:282-303`, `:377-390`, `:469-473` and `:1345-1352`.
- Problem: `contribute` checks both remotes for GitLab, but once `upstream` supplies a host, it checks login only there. The pull request still needs the fork on that GitHub host: the command uses the owner from `origin` as the head owner in the upstream repo's pull request. An unknown host on `origin` can get past the check, take the fork lock, and prune worktree records.
- Reproduce: In a temp repo with closed `B15`, set `upstream` to `https://github.com/OWNER/REPO.git` and `origin` to `https://code.example.test/FORK/REPO.git`. Use a `gh` stub logged in only on `github.com` and block external Git transport. Move a linked worktree out of place and set `gc.worktreePruneExpire` to `now`. Run `contribute B15`. The stub saw only the `github.com` login check; the command stopped on `git ls-remote upstream failed` and the prunable record was gone.
- Expected: Refuse a fork on the wrong host before lock, hold or cleanup. Name the host and explain how to use a fork on the upstream GitHub host, with Git and its web page. Keep working forks on `github.com` and on Enterprise.

### lead-2 (P2) Receive path checks can hide an unknown host

- Kind: normal use
- Where: `src/loop/receive/list.rs:64-126`, `src/loop/receive/preflight.rs:241-328`.
- Problem: Both forms give the host advice with no `gh`, but with `gh` installed they validate the GitHub URL before checking login on an unknown host. An unsupported host without a login gets URL advice instead of the contract's two cases and manual `Next:`.
- Reproduce: In a temp repo, use a `gh` stub that fails login on `code.example.test`. Set `origin` in turn to `https://code.example.test/ORG/SUBGROUP/REPO.git`, `http://code.example.test/ORG/REPO.git` and `code.example.test:ORG/REPO.git`. Run `receive` and `receive 7` for each. All six runs stop with `origin is not a GitHub URL that receive can use.` and `Next: use https://HOST/OWNER/REPO, git@HOST:OWNER/REPO or ssh://git@HOST/OWNER/REPO as the url of origin`. A two-part HTTPS path on the same host gives the expected host advice.
- Expected: Give the Enterprise login case, the unsupported-host case and manual `Next:` for a host with no login. Keep URL checks for a host that can go on.

### lead-3 (P2) Tests miss an early receive hold before login

- Kind: forced failure
- Where: `src/loop/receive/preflight.rs:265-330`, `tests/cli.rs:49973-50002` and `:50155-50215`.
- Problem: The test for writes during refusal covers GitLab only. The unknown-host test checks for a hold after the command has already cleaned up. It can pass if `receive N` takes a hold before `gh` checks login.
- Reproduce: In a scratch copy, move only `self.acquire_hold()?` from after the login test to just before `self.require_gh` after the repo URL is parsed. `cargo test --locked --quiet --test cli refuses_a_host_before` still passes the numbered receive test, and `cargo test --locked --quiet --test cli loop_receive_refuses_hosts_that_are_not_github` also passes.
- Expected: An offline test for a GitHub-shaped URL on an unknown host sees no hold during the failing login check. The test fails with this early-hold change.

## Verified claims

- `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` passed. Each final full test run passed 1,006 tests with one ignored. The first stable run hit a `Broken pipe` at `tests/cli.rs:51461` in `loop_navigator_brainstorm_chapters_and_paused_edges`; the exact test and the full stable rerun both passed.
- D1: The tests at `tests/cli.rs:41455` and `:50155` check for writes during GitLab refusal and check active and left-behind holds and existing locks. The `contribute` test also checks the prunable worktree record. In a separate probe, `receive 7` on a GitHub-shaped URL at `code.example.test` with no login gave host advice even with an active hold. The mixed-host `contribute` case fails in lead-1. The unknown-host `receive N` code puts the hold after login, but its test misses the fault in lead-3. The normal hold refusal test at `tests/cli.rs:3234` also passed.
- D2 and D3: `tests/cli.rs:50029` checks no-`gh` advice and unchanged state for both receive forms on `github.com`, `gitlab.com` and `example.test`. `tests/cli.rs:50104` checks a GitLab subgroup and HTTP URL. The same GitLab refusal passed in a probe with a no-user SSH URL and with `GITLAB.COM.:8443`. The unknown-host variants in lead-2 fail with `gh` present.
- D4: `src/loop/remote.rs:83` and `src/loop/sync/contribute.rs:1642` test no-user SSH and local paths. `tests/cli.rs:41423-41450` checks the no-user GitLab SSH refusal in `contribute`.
- D5: `tests/cli.rs:40261` blocks external Git transport. Direct Git checks stopped both HTTPS and SSH. When the known-host check was skipped in a scratch copy, the contribute and receive tests both failed with `transport 'https' not allowed`, without a network request.
- D6 and contract change 3: `tests/cli.rs:40583-40628` gives `sync` a GitLab URL, checks that `gh` is not on `PATH`, and checks success. Standalone `sync` does not call the `gh` checks in `src/loop/sync.rs:633-657,1778-1786`. The Git-only check from round 01 still holds.
- Contract changes 1 and 2: The host-refusal tests at `tests/cli.rs:41340` and `:49908` passed for the simple GitLab and unknown-host URLs. `tests/cli.rs:41584` checks `contribute` on both GitHub hosts. `tests/cli.rs:50284`, `:45284` and `:49746` check receive flows on the public and Enterprise fixtures; the Enterprise fixture URL is at `tests/cli.rs:44707`.
- Contract change 4: `README.md:758-759` and `loop/README.md:653-654` match the code: `contribute` and `receive` use `gh` for pull requests; standalone `sync` uses Git. There are no contract notes in `blt show B109` or the handoff.
- Mutants: Moving only the `contribute` fork lock ahead of the host check breaks `tests/cli.rs:41520` (the prunable record goes away). Moving only the numbered receive hold ahead of login survives (lead-3). Skipping the known GitLab check fails both host-refusal tests (D5). The login and host path cases in lead-1 and lead-2 had direct offline probes; the no-tool, SSH and Git-only checks use exact output or path checks, and the README text needs no mutant.

## Not verified

No live GitHub or Enterprise account was used. The positive checks use a `gh` stub and local Git repos.
