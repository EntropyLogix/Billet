# Decision: B111, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep commands running without HOME

- Change: Accept `lead-1`. If `HOME` is not set or is empty, use an absolute source path in the warning. Do not stop or change the command result when the warning runs.
- Where: `loop/bin/loop` and `tests/cli.rs`.
- Done when: An installed `blt-loop` on `PATH` with no `HOME`, an existing source, and a newer `blt` prints one warning on stderr. `flow` has the same stdout and exit `0` as without the warning. Add a test.

### D2 (P2) Give a command that can run the source installer

- Change: Accept `lead-2`. Use `sh` to run a source installer that is a file but has no execute bit. Keep the path quoted for the shell. Keep the README link when the source is gone.
- Where: `loop/bin/loop` and `tests/cli.rs`.
- Done when: Install a skill from a mode `0644` source with `sh`. With a newer `blt`, the printed command runs that installer, also if its path has spaces or an apostrophe. Add a test.

### D3 (P2) Explain the first reinstall

- Change: Accept `lead-3` under the new contract. Say in the README that an old installed copy cannot warn and needs one reinstall. Tell the person in the 1.4.5 release notes to install the skill again once after this update.
- Where: `README.md` under `blt-loop`; `packaging/notes/v1.4.5.md`.
- Done when: Both texts give the one-time step, and the test still shows `unknown` for a new launcher with no `VERSION`.

## Rejected points

| Point | Reason |
| --- | --- |
| Make a copy installed before B111 warn without a reinstall | `lead-3`: the old launcher has no check. The person chose the one-time reinstall and the two notices instead. |

## Decided by the person

- The person approved the new `VERSION`-missing point and asked for the same limit in the 1.4.5 release notes. This is the only contract point changed:

  When the new `blt-loop` runs without a `VERSION` file in the installed skill, it gives the same warning, with `X` as `unknown`. A copy installed before this change cannot warn. The person must install the skill again once. State this limit in the README. In the release notes for 1.4.5, tell the person to install the skill again once after this update.

## Sources

- `blt show B111`, `handoff.md`, and `audit-lead.md` in round 01. No other auditor reports.
