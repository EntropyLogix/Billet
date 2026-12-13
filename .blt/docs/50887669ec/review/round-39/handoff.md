# Handoff: B129, round 39

## Summary

No code changed for round-38 `D1`. The two round-38 macOS failures (`tmp/remote/billet-mac-20261212-230118.log`, `-230713.log`) came from transient loose-object loss on `billet-mac` under `/private/var/folders/.../T/billet-tests/`, not from a fault in `tests/cli.rs` or the product. On the same fingerprint (`HEAD 118b0b45bffdbb859cbc4279db708564af78497d diff 02b0f3eb0e5f untracked 280686b25d25`), the navigator's later macOS runs passed both the two `renamed_file` tests alone (`--test-threads=1`) and full `cargo test --locked`.

## Changes

None.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (P1) macOS `cargo test --locked` passes | Cause is host-side transient object loss on `billet-mac` (no code change): (1) `tests/cli.rs:14-60` (`TestDir`, `dir`) isolates each test in `run-<pid>-<n>` and `Drop` removes only `self.1`; `rg` over `tests/`, `src/`, and `loop/` finds no `std::env::set_var`/`remove_var`, no `remove_dir_all` on another test's `TestDir`, and no `git gc`/`prune` on `f.owner`. (2) `tests/cli.rs:9845-9874, 28468-28475, 30383-30462` (`closer_git`, `commit_all`, `owner_push`, `contribute_replays_two_receives_in_order`) run `git add -A`, `git commit`, and `git push` synchronously in `f.owner` (~771 loose objects in 257 commits, under `gc.auto` 6700); round 38 touched none of those helpers or `src/` or `loop/bin/loop`. (3) Both round-38 macOS logs failed with silent missing-object errors on `f.owner` (`tmp/remote/billet-mac-20261212-230118.log`: `git push` `fatal: unable to read 0e22638610185ff9f39f1455256ccec27cc15c27`; `tmp/remote/billet-mac-20261212-230713.log`: `git commit` right after `git add -A` `error: invalid object 100644 766f4d141bc154d423fc88f180b9a843fff94c29 for 'moved.txt'`, with no `EMFILE`/`ENOSPC` error). (4) Later macOS runs on the same fingerprint passed: `tmp/remote/billet-mac-20261213-031142.log` (`r38-mac-alone.out`: `cargo test --locked --test cli renamed_file -- --test-threads=1`, `2 passed; 0 failed` in `42.71s`, exit `0`) and `tmp/remote/billet-mac-20261213-031302.log` (`r38-mac3.out`: `cargo test --locked`, `13` lib + `0` `blt` + `39` `blt-loop` + `464` `cli` in `394.64s` + `28` `loop_golden` in `565.86s` + `0` doc-tests, exit `0`). Windows stayed green in `tmp/remote/billet-win-20261212-230118.log` (`r38-win.out`, exit `0`). Host free disk space on `billet-mac` during `23:01`-`23:13` was not logged in `tmp/remote/`. |

## Contract notes

None.

## Checks run

In `/config/workspace/Billet-b129`:
- `cargo fmt --check`: exit `0`
- `cargo clippy --locked -q --all-targets -- -D warnings`: exit `0`
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit `0`
- `git diff --check`: exit `0`
- `cargo test --locked -q`: exit `0` (`13` lib + `0` `blt` + `39` `blt-loop` + `485` `cli` + `31` `loop_golden` + `0` doc-tests)
- `cargo +1.89 test --locked -q`: exit `0` (`13` lib + `0` `blt` + `39` `blt-loop` + `485` `cli` + `31` `loop_golden` + `0` doc-tests)
- `PATH="$(dirname "$(rustup which cargo)"):/usr/bin:/bin" sh -c '! command -v blt && cargo test --locked -q --test cli'`: exit `0` (`485` passed, `0` failed)

Remote logs in `tmp/remote/` on the same fingerprint (`118b0b4 + worktree changes`):
- `tmp/remote/billet-mac-20261213-031142.log`: exit `0` (`2` passed)
- `tmp/remote/billet-mac-20261213-031302.log`: exit `0` (`13` + `39` + `464` `cli` + `28` `loop_golden`)
- `tmp/remote/billet-win-20261212-230118.log`: exit `0`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 118b0b45bffdbb859cbc4279db708564af78497d diff 02b0f3eb0e5f untracked 280686b25d25
