# Handoff: B19, round 04

## Summary

Round 04 implements decision items D1-D3 of round 03 in the linked worktree
`/config/workspace/Billet-b19` (branch `b19-shell-completion`). The fish probe
now keeps `[]` for an empty completion list, two `--` engine cases were added,
and the B19 work is committed as one commit `d8992ed` ("Add shell completion
for blt") on top of `main` (`85142e9`). No merge into `main`, no push; the main
checkout was not touched. The person confirmed the commit and rebase in this
session.

## Changes

- D1: `tests/cli.rs:7916` (`fish_completion_script_completes_in_fish`): the
  probe line is now
  `echo "[$(complete --do-complete '{line}' | string replace -r '\t.*' '' | string join ' ')]"`.
  The command substitution sits inside a double-quoted string, so fish keeps
  the brackets when the list is empty and prints `[]` for `blt note B1 `.
  `src/completion.rs` is unchanged.
- D2: `tests/cli.rs:7615-7616`: two cases in the table of
  `completion_offers_ids_only_for_id_arguments`: `show -- -` and `add -- -`,
  both expecting nothing.
- D3: commit `d8992edc7015f5196d33c34b54fe824f75b04133`, subject
  `Add shell completion for blt`, files `README.md`, `SPEC.md`, `install.sh`,
  `src/commands.rs`, `src/completion.rs`, `src/lib.rs`, `tests/cli.rs`
  (7 files, 905 insertions, 6 deletions). `git rebase main` printed
  `Current branch b19-shell-completion is up to date.` (exit 0), since `main`
  is still at `85142e9`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 probes run, no skip | `cargo test --locked --test cli -- --nocapture zsh_completion fish_completion`: no skip message, `test result: ok. 2 passed; 0 failed` (run before and after the commit). Assertions in `assert_shell_probe`, `tests/cli.rs:7842-7854`, including `results.len() == 4` at `tests/cli.rs:7842`. |
| D1 fish mutant | Removed `set -e tokens[1]` (`src/completion.rs:44`): `fish_completion_script_completes_in_fish` FAILED at `tests/cli.rs:7845` (`fish: blt`, left `[]`, right the command list); zsh probe ok. Source restored, `cmp` identical. |
| D1 zsh mutant | `compadd -a candidates` → `compadd candidates` (`src/completion.rs:34`): `zsh_completion_script_completes_in_zsh` FAILED at `tests/cli.rs:7845` (`zsh: blt`, left `["candidates"]`); fish probe ok. Source restored. |
| D2 cases | `cargo test --locked --test cli -- completion_offers_ids_only_for_id_arguments`: ok. Assertion `tests/cli.rs:7618`. |
| D2 mutant | `if !literal && current.starts_with('-')` → `if current.starts_with('-')` (`src/completion.rs:194`): FAILED at `tests/cli.rs:7618` for `["show", "--", "-"]`, left `["--help", "--json", "-h"]`, right `[]`. Source restored. |
| D3 clean tree | `git -C /config/workspace/Billet-b19 status --short`: empty output. |
| D3 one commit | `git log --oneline main..b19-shell-completion`: `d8992ed Add shell completion for blt` (one line). |
| D3 on top of main | `git merge-base --is-ancestor main b19-shell-completion`: exit 0. |
| D3 gates after commit | See "Checks run" (all after the commit and rebase, zsh 5.9 and fish 3.7.0 installed). |

## Checks run

All in `/config/workspace/Billet-b19`, after the commit and rebase:

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0; `11 passed`, `55 passed` (cli), two empty
  harnesses with `0 passed`; no failures, no skip messages.
- `cargo test --locked --test cli -- --nocapture zsh_completion fish_completion`:
  `2 passed`, no skip message.

The same three gates also passed before the commit.

Code fingerprint of the worktree (`blt-crew fingerprint` in
`/config/workspace/Billet-b19`):
`HEAD d8992edc7015f5196d33c34b54fe824f75b04133 diff e69de29bb2d1 untracked e69de29bb2d1`
(clean tree on the commit). The `Fingerprint:` line below is taken in the
main checkout, because `blt-crew status` compares it there (`code_state`
runs `fingerprint` in `$ROOT`); round 03 did the same.

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff 0e0424d46c11 untracked e69de29bb2d1
