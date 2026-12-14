# B129 round 47: questions of the lead

## Question

Round 47 lead audit: changes needed, 2 findings
(`.blt/docs/50887669ec/review/round-47/audit-lead.md`). Stage 13a work is
good on Linux: all gates pass (fmt, Clippy, Windows Clippy,
`cargo test --locked` 579, `cargo +1.89 test --locked` 579, `tests/cli.rs`
with no `blt` 488); a new record of the 8 cases gives the same bytes; my
coverage and product mutants are all caught.

- lead-1 (P1): new golden `session/launch-prompts` is red on macOS
  (`[shell] call 0 normalize[2]: rule temp anchor not found`, as round 45);
  its recipe has no `skip_shell_macos`.
- lead-2 (P1): CI 49156963327 (stage 13 commit) is red on ubuntu:
  `session/one-e1` and `session/start-status-e1` [shell] hold the GNU
  `mkdir` text; the CI `mkdir` prints `mkdir: Already exists`. Not fixed
  in this round.

Both give `changes needed` for the developer; no contract point changes.

1. Report 2 (`review/round-47/audit-2.md`) is still "in progress" (only
   the template). Do I wait for it? Advice: yes, wait, then decide with
   it.

## Answer

1. Report 2 is done now (review/round-47/audit-2.md); decide with it.
Also judge the cli failure of billet-mac run 1: loop_receive_signal_during_take_cleans_up (tests/cli.rs:40641) 'receive never entered wait_ci' (B129 note 23:32, log tmp/remote/billet-mac-20261213-223318.log): flake or a stage 12 test fault.
