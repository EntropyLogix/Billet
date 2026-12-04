# Decision: B77, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Test the wait for the rerun to start (lead-1)

- Change: add a test (or change a test) so that a script without the wait after `gh run rerun` fails it. For example: after `gh run rerun`, the fake `gh` gives the status `completed` and the old failed outcome for the next few `gh run view`/`gh run watch` calls; the script must wait and then go on with no extra rerun.
- Where: `tests/cli.rs` (fake `gh` `RELEASE_GH` and the release script tests); product code `packaging/release.sh:68-73` stays as it is unless the test shows a fault.
- Done when: the new test passes; with lines 68-73 of `packaging/release.sh` deleted (in a copy), the test fails. The handoff names the test and the mutant result.

### D2 (P3) README: how to finish after a manual rerun of the tag run (lead-2)

- Change: in `README.md`, Releases, after "If the run of the tag failed with no runner, do not delete the tag: run `gh run rerun ID --failed` and wait for the run.", say that when the rerun passes, the person runs `gh release view v1.3.0` and `blt-loop archive ID...` for the issues of the release, and does not run the script again.
- Where: `README.md`, Releases (worktree `README.md:529-530`).
- Done when: README has this text; the handoff quotes it.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

- lead-1: fix in rework (D1).
- lead-2: fix in rework (D2).
- No contract point is changed.

## Sources

- `.blt/docs/82baa6/review/round-01/audit-lead.md` (the only report of this round).
- `.blt/docs/82baa6/review/round-01/handoff.md`.
