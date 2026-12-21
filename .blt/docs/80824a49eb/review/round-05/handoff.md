# Handoff: B109, round 05

## Summary

Round 05 fixes D1 from round 04. The fork checks now use the host that the
configured Git SSH transport reaches, not only the host name in the URL. An
SSH alias in a push, fetch or upstream URL is resolved with the Git SSH command
and its OpenSSH config. A GitHub alias for `ssh.github.com:443` works as
GitHub; an alias to another service is refused before writes. Contract and
scope are unchanged.

## Changes

- `src/loop/remote.rs`: add `ssh_target` for SSH, `git+ssh` and `ssh+git` URLs
  and SCP-like remotes; add unit assertions for aliases, ports and non-SSH
  URLs.
- `src/loop/sync/contribute.rs`: add `core_ssh_command`, `resolve_ssh_host`,
  `resolve_remote_host` and `remote_repo_ref`. Resolve SSH hosts with `ssh -G`
  through `GIT_SSH_COMMAND`, `core.sshCommand`, `GIT_SSH` or `ssh`. Use the
  resolved hosts for the upstream, fetch and every push URL in
  `check_contribute_remotes`, and for the upstream repo ref in `pull_request`.
- `tests/cli.rs`: add offline tests for GitHub SSH aliases in separate push,
  fetch and upstream URLs with real `ssh -G -F` and a fixture SSH config, via
  `GIT_SSH_COMMAND` and `core.sshCommand`; add offline refusal tests for an SSH
  push alias to `gitlab.com` and to an unknown host with an observer of holds,
  locks, sync and pushes.
- `README.md`, `loop/README.md`: unchanged; the host text still matches the
  code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (round 04): SSH alias for a GitHub fork push works; alias to another service is refused | Code: `src/loop/remote.rs:81-104` (`ssh_target`), `src/loop/sync/contribute.rs:260-345` (`core_ssh_command`, `resolve_ssh_host`, `resolve_remote_host`, `remote_repo_ref`), `:446` and `:470-524` (resolved upstream, fetch and push hosts). Tests: `tests/cli.rs:41852` `loop_contribute_accepts_github_ssh_aliases_for_separate_urls` covers HTTPS fetch with `git@github-work:CONTRIB/REPO.git` push, SSH fetch alias with HTTPS push, and SSH upstream alias with HTTPS fetch and push; the SSH config maps `github-work` to `ssh.github.com:443`. It checks exit 0, the pushed branch, the opened stub PR, `auth status --hostname github.com`, and `pr create --repo OWNER/REPO --base main --head CONTRIB:<branch>`. Passes. `tests/cli.rs:42087` `loop_contribute_refuses_an_ssh_push_alias_for_another_service` covers an alias to `gitlab.com` and to `code.example.test`; it checks the exact refusal and manual `Next:`, no hold, lock, worktree cleanup, repo change, `gh` call, push, fetch, ls-remote or worktree add, and that the push URL preflight ran. Passes. Existing direct and Enterprise tests stay: `tests/cli.rs:41704` (`ssh.github.com:443`), `:41763` (separate HTTPS and SSH URLs), `:41961` (push host refusal cases), `:42214` (GitHub and Enterprise hosts); all pass. |
| Contract 1: message, `Next:` and no change for `gitlab.com` and unknown hosts | Unchanged; tests `tests/cli.rs:41351`, `:41466`, `:50785`, `:50846` and the push refusal tests at `:41961` and `:42087` pass. |
| Contract 2: `github.com` and GitHub Enterprise with a login work as before | Unchanged; tests `tests/cli.rs:42214`, `:51055`, `:46953` and the direct and alias SSH tests at `:41704`, `:41763`, `:41852` pass. |
| Contract 3: Git-only steps work on every host | Unchanged; `src/loop/sync.rs` has no `gh` call in standalone `sync`, and `tests/cli.rs:40594` passes with no `gh` on `PATH`. |
| Contract 4: both README texts match the code | `README.md:758-759` and `loop/README.md:653-654` match the code. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` (pass)
- `cargo clippy --locked --quiet --all-targets -- -D warnings` (pass)
- `cargo test --locked --quiet` (pass: 14, 0, 82, 895 passed + 1 ignored, 23; the first full run failed in the unrelated `loop_cruise_peak_hours_close_wait_names_the_next_free_agent` at `tests/cli.rs:15491`; the isolated test and the full retry passed)
- `git diff --check` (pass)
- `blt-loop fingerprint` in the worktree: the untracked warning is for work file `src/loop/remote.rs`; no tool-only files or links remain.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b109
Branch: b109-say-clearly-that-contribute-and-receive-work-only-with-github
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 711b6cc705ae untracked 8e109041d139
