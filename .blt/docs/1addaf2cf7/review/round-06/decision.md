# Decision: B116, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Keep ignored files on the first rebase

- Change: The first `--rebase` must not replace or remove an ignored
  local file. If trying it would put a file at risk, refuse before
  changing it and name the path. Save no approval or report. Keep
  the first conflict stop and key when it is safe to try.
- Where: `loop/bin/loop:2280-2307,2324-2342`; closer conflict
  tests in `tests/cli.rs`.
- Done when: A test writes an ignored local `personal.cache` before
  `--rebase`, with the path tracked by main and `code.txt` set to
  conflict. The command refuses before changing the local bytes,
  HEAD reflog, tip, index or tracked files. It saves no approval or
  report. The existing no-yes and retry tests still pass.

### D2 (P2) Allow a safe retry with an unrelated deletion

- Change: Do not block a matching retry solely because there is a
  deletion elsewhere and an add next to an ignored file. Keep the
  refusal for paths at risk, including a real directory move that
  can affect the ignored path.
- Where: `loop/bin/loop:2226-2235`; closer conflict tests in
  `tests/cli.rs`.
- Done when: A test deletes root `gone.txt` on main, adds an
  unrelated `keep/new.txt`, and gets a key for the `code.txt`
  conflict. Add ignored `keep/personal.cache` in the issue worktree.
  The matching retry saves the approval and keeps the file bytes.
  The test for a real overlap still refuses without changes. The
  README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No change to the contract or scope was asked for or made. D1 keeps
the stop before yes safe. D2 keeps round 05 D1's safe retry path.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`; `lead-2` accepted
  as `D2`. No other auditor reports in this round.
- B116 contract, `handoff.md` and `round-05/decision.md`.
