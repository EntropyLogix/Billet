# Handoff: B129, round 34

## Summary

Fixed D1-D5 of the round 33 decision. This is still stage 9. Stage 10
did not start. The next CI run must still prove D1 on Windows.

## Changes

- Use long, non-verbatim Windows drive and UNC paths for registry and
  checkout checks, Git and output. Keep the Unix path rules.
- Stop `sync` before the number commit when `git add` fails. Read and
  print issue numbers as text; compare the upstream maximum as a number.
- Test two replay steps and a conflict on an issue not open upstream.
  No change to the replay map or conflict code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: paths sent to Git | `fs::canonicalize` gave Windows verbatim paths to archive file hashing and to temporary Git indexes. `src/loop/status.rs:209-221,382-394` now uses a plain top and a plain `hash-object` path. `src/loop/archive.rs:1241-1251,1277-1288,1423-1430,1477-1492` and `src/loop/close.rs:1046-1073`, `src/loop/close/git.rs:124-144` avoid the prefix in Git environment paths. `src/loop/sync.rs:398-424,1049-1086,1113,1619-1659` does the same for Git `-C` and indexes. |
| D1: checkout and registry | `src/loop/close.rs:245-295,508-520` compared the resolved top with the path read from the handoff, which could use `RUNNER~1`. Now both sides use `src/loop/paths.rs:6-20,30-72`, which resolves the path, expands 8.3 names with `GetLongPathNameW`, and drops the verbatim prefix. `src/loop/issue.rs:125,232-241,353-359` and `src/loop/status.rs:608-623` use the same form for registry and top checks. |
| D1: tests and CI | `src/loop/paths.rs:104-138` checks drive and UNC prefix removal and compares the long path with a real 8.3 alias. The alias check reports a skip if neither the test directory nor the OS temp path has an alias. Windows Clippy checks this code. The tests and the 13 archive and close cases from lead-3 plus `sync/*` were not run on Windows here. The navigator's next CI run after the stage 9 commit is the proof. |
| D2: failed add | `src/loop/sync.rs:972-999` runs the number commit only after `git add -- PATHS` passes. `tests/cli.rs:30948,30981-30985,31068-31146` fails just that add in both modes and checks stdout, exit 2, the refusal and its `Next:`, the rebased `Close B2` at HEAD, and the unstaged issue file. The pre-fix mutant runs the commit and still refuses. It fails at `tests/cli.rs:31118` because Git status is empty (test exit 101). |
| D3: number text | `src/loop/sync.rs:137-148,759-773,805-855,861-884,1424-1442` keeps the digits for sort ties, text checks and output; only the upstream maximum uses a parsed number. `tests/cli.rs:31427-31471` checks `number: 02` in both modes: `blt update KEY --number 2 failed.`, its `Next:`, exit 2, and no change to HEAD or the number. |
| D4: replay map | `tests/cli.rs:31249-31353` moves upstream twice in each mode. It checks every line of the map, in order, and makes shell `contribute` use both steps by changing the recorded change ID. The picked tree matches the second replay. M7 fails the full map check: three lines instead of six. |
| D5: closed issue conflict | `tests/cli.rs:31475-31528` edits a closed issue file while upstream removes it. Both modes give exit 2, name `.blt/closed/KEY.md` in the refusal, print the same `Next:` and leave HEAD and the file unchanged. M5 fails by naming `.blt/open/KEY.md` instead. |
| Done when 2, 4 and 10 | All local gates passed. `loop_goldens` ran the shell and the hand-off on Linux. No golden recipe or expected file changed in this round. |
| Other contract items | No new stage, release, install or prompt work. The session-start table, prompt snapshots and release checks are for later stages. Native macOS and Windows runs were not done in this round. |

## Contract notes

None in the role header. No contract change.

## Checks run

- `cargo test --locked -q --test cli loop_sync`: 23 passed.
- `cargo fmt --check` and `git diff --check`: exit 0.
- `cargo clippy --locked -q --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: 537
  tests passed in each run (13 binary, 23 library, 475 CLI, 26 golden).
  After the Windows-only alias test change, format, diff and Windows
  Clippy checks passed again.
- The three mutants ran in new scratch copies. The copies were removed.
  `git status` showed only the stage 9 work and this round's changes.
- No commit, push, CI run or install from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 9a450cc99b4fb1b0e2b76c290afa0a761385aa88 diff 93ba82126216 untracked 4e288f70c16a
