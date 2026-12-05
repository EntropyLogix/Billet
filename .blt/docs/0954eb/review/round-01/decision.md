# Decision: B94, round 01

## Verdict

changes needed

## Changes

### C1 (P1) LF line ends for `loop/` in the Windows archive (lead-1)

- Change: the `.zip` gets `loop/` with LF line ends also when the runner's Git has `core.autocrlf=true`, and the release job stops when a file under the staged `dist/$name/loop` has a CR.
- Where: `.github/workflows/release.yml` (Windows job), or the repository's Git attributes for `loop/`.
- Done when: a clone made with `git -c core.autocrlf=true clone` has `loop/install.sh` and `loop/bin/loop` with LF (`git ls-files --eol loop` shows `w/lf`), or the Windows package step does not copy from a CRLF working tree; the workflow has a check that fails on a CR under the staged `loop/`; the handoff names the command and result.

### C2 (P2) The test proves that the skill run has `DIR` first on `PATH` (2-1)

- Change: the default-run test fails on any machine when `install.sh` runs `loop/install.sh` without `DIR` first on `PATH`.
- Where: `tests/cli.rs`, `release_scripts_trust_only_published_checksums`.
- Done when: mutant M6 (remove `PATH="$dir:$PATH" ` from `install.sh:136`) makes the test fail with the host `PATH` of this machine, which has other `blt` binaries.

### C3 (P2) Checksum failures with an archive that has `loop/` (2-2)

- Change: the three checksum failure runs use an archive that has `loop/`, and still check exit 1, the message, no `DIR` and no `HOME`.
- Where: `tests/cli.rs:19279-19332`.
- Done when: reading the test shows the archive of the failure loop has `loop/`.

### C4 (P3) Tests for the replaced copy and the `Next:` line without `--dir` (2-3)

- Change: a test runs `install.sh` twice with the same `HOME` and checks that a file put in the old `~/.local/share/blt/loop/` is gone and no `.loop.*` is left; a failed skill install without `--dir` checks that the last line is `Next: ~/.local/share/blt/loop/install.sh`.
- Where: `tests/cli.rs`.
- Done when: mutant M8 (`install.sh:134` replaced with `:`) and mutant M9 (`if [ "$dir_given" = yes ]` replaced with `if true`) each make the test fail.

## Rejected points

| Point | Reason |
| --- | --- |
| — | No finding rejected. |

## Decided by the person

No contract point changed. C1 is within points 1 and 4 (a copy of `loop/` whose `Next:` line runs); a Git attributes file or a workflow step for it is not excluded by point 7. No question to the person was needed.

## Sources

- Reports used: `audit-2.md` (finished), `audit-lead.md`. No report was in progress.
- `handoff.md`, round 01.
