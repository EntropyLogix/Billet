# Handoff: B29, round 03

## Summary

Round 03 implements D1-D4 of the round-02 decision: crew's client invocation forms are listed only in "The loop", the Windows note moved to `crew/README.md` "Install", the README basics say what project memory is, and the round is handed over from `/config/workspace/Billet-b29`.

## Changes

- D1: `crew/README.md` "Install", last paragraph: the parenthesis listing the client forms is replaced by "as shown in [The loop](#the-loop)". "The loop" is unchanged.
- D2: removed "The crew skill uses POSIX shell scripts; on Windows run it from Git Bash or WSL." from `README.md` "Installation details"; `crew/README.md` "Install" now says, after the requirements: "The skill uses POSIX shell scripts; on Windows run it from Git Bash or WSL."
- D3: `README.md` "Everyday workflow" ends with one sentence: `blt remember TOPIC TEXT` records a durable project fact, and `blt recall [TOPIC]` reads one fact or, without a topic, lists the topic names. Quick start is unchanged.
- D4: `blt-crew dev B29` was run in `/config/workspace/Billet-b29` (it recorded the worktree and branch below); gates and fingerprint were run there after the last edit.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `grep -c 'agents:blt-crew' crew/README.md` → `1`; the link is at `crew/README.md:92` and targets `## The loop` (`crew/README.md:10`, anchor `the-loop`); `crew/bin/crew flow` output equals the "The loop" section, whose sha256 is the same before and after the edits (`83435102e91c…`, compared with the awk extraction `crew/bin/crew:181` uses) |
| D2 | `grep -n -i 'git bash' README.md` → nothing; `grep -n -i 'git bash' crew/README.md` → one line, `69` in "Install" (`## Install` at line 65); `crew/bin/crew flow` unchanged (see D1) |
| D3 | `README.md:71-73`, before `## Reference`; `blt remember TOPIC TEXT` appears otherwise only in "Command reference" (`README.md:217`), `blt recall [TOPIC]` only at `README.md:218`; "Everyday workflow" is 21 lines; full test suite passes (below) |
| D4 | Worktree and Branch lines below written by `blt-crew dev B29` in `/config/workspace/Billet-b29`; fingerprint from `blt-crew fingerprint` there after the last check; counts below are from that worktree |

## Checks run

In `/config/workspace/Billet-b29`, after the last edit:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets --locked -- -D warnings` → exit 0
- `cargo test --locked` → exit 0; `ok. 11 passed`, `ok. 0 passed`, `ok. 47 passed`, `ok. 0 passed` (58 passed, 0 failed)
- `cargo +1.89 test --locked` → exit 0; `ok. 11 passed`, `ok. 0 passed`, `ok. 47 passed`, `ok. 0 passed` (58 passed, 0 failed)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b29
Branch: b29-readme-structure
Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff 374016b5aa76 untracked e69de29bb2d1
