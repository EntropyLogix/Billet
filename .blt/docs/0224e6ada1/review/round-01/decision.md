# Decision: B122, round 01

## Verdict

accepted

## Changes

No code or test changes are needed. All 17 report tests passed with GNU
Awk 5.2.1. The Linux gates and the Rust 1.89 suite passed. GitHub CI
still needs to run on the fixed code to check the platform requirement.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-1`: Run both report tests on Windows | The lack of Windows coverage is real, but the person changed the contract. The two tests stay Unix-only. No code change is needed for this point. |
| Fix the macOS `receive` test in this issue | The failure in CI run `47830924972` is separate. B128 tracks it. |

## Decided by the person

The person approved replacing the first point under `Done when` with:

> Both report tests pass on `ubuntu-latest` and `macos-latest`. The Windows test suite passes on `windows-latest`; the two Unix-only report tests do not run there.

The contract was updated. No other point changed. This approval did not
include a commit or push.

## Sources

`blt show B122`, `blt show B128`, CI run `47830924972`, and round 01
`handoff.md` and `audit-lead.md`. No other auditor reports.
