# Audit: B129, round 42 (2)

## Verdict

no findings

## Code state

The code line matches the handoff: HEAD
`fd0a9f0476ec2781a778c64b6adb77674b9d8c77`, diff `d582b391ebaa`, untracked
`7eda44c192ed`. On top of the round 41 handoff (diff `09cee7c48499`) the
only change is `tests/cli.rs:30391-30393` in
`contribute_replays_two_receives_in_order`: one comment and
`fork_git(&f.owner, &["config", "maintenance.auto", "false"])`, before
`f.receive_setup()`. HEAD and the untracked hash are the same in both
handoffs. The rest of the diff against HEAD is the uncommitted stage 12 work
from round 40, unchanged since round 41.

## Findings

None.

## Verified claims

Each handoff claim, checked by me unless it names another host:

- The change is test-only and placed in the owner checkout before the 257
  commits. `Fork::new` clones the upstream into `f.owner` (a git repo) and
  `receive_setup` does not re-init or reset it (`tests/cli.rs:28312-28394`,
  `32381-32440`). So the config is written to `f.owner/.git/config`, local
  scope only. Checked by a probe in a throwaway repo outside the worktree:
  the default `maintenance.auto` is unset (effective true on Git >= 2.31),
  after `git config maintenance.auto false` the value is `false` with origin
  `file:.git/config`, and `git maintenance run --auto` then does no repack.
  Temp dir removed.
- The four cases, the 257 steps, and the assertions stay. The four
  `loop_contribute_again_replays_two_receives_*` tests still call the one
  helper, `for i in 0..257` is unchanged, and no assertion line was removed.
  The final checks still cover both receives and the final replay of
  `moved.txt` (`tests/cli.rs:30464-30536`). The only added lines are the
  comment and the config call.
- The four tests pass on Linux: `cargo test --locked --test cli
  loop_contribute_again_replays_two_receives` -> 4 passed, 0 failed.
- Gates, run by me on Linux: `cargo fmt --check` exit 0; `cargo clippy
  --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit
  0 (13 lib, 45 loop unit, 488 cli, 31 golden, 0 doc-tests); `git diff
  --check` exit 0; clean-PATH cli run (no `blt` or `blt-loop` on PATH) 488
  passed; `cargo clippy --locked --all-targets --target
  x86_64-pc-windows-msvc -- -D warnings` exit 0; `cargo +1.89 test
  --locked` exit 0.
- The D1 cause and control evidence is in the handoff from `billet-mac`
  (Git 2.54.0 Apple Git-157, no maintenance or gc override, `git fsck`
  missing object, Trace2 failed geometric repacks, and control repos with
  `maintenance.auto=false` passing fsck). I could not run that host.
- Mutants: none. The change is a configuration line in a test fixture, and
  the rules exempt text and configuration points. The race it fixes
  reproduces only on `billet-mac` with Git 2.54; this machine is Linux with
  Git 2.43.0.

## Not verified

- The macOS Git 2.54 race and the navigator's macOS and Windows runs: I did
  not run `billet-mac` or `billet-win`. I read the navigator note
  `09:36:30`: 3 full `billet-mac` runs, `renamed_file` passed in all 3, the
  20 alone runs passed, `billet-win` green. Reading
  `tmp/remote/billet-mac-20261213-*.log` would confirm.
- One point for the lead: the same note says macOS run 3 was not fully
  green, because goldens were red on `receive/ci-gates [shell] call 12`
  ("rule commit anchor not found"), the same 1.5.0-shell-on-macOS flaky as
  round 37. It is not a `renamed_file` failure and not from the round 42
  change or the Rust code, but the round 41 D1 wording "pass three times"
  may need the lead's judgment. I did not count it as a finding against this
  fix.
