# Audit: B294, round 02 (lead)

Code: matches the handoff (HEAD dae83066aabd diff 3a3e9b7c912f).
## Verdict

changes needed

## Findings

### lead-1 (P2, normal use): the same agent reason returns again on every wait

Place: `src/loop/cruise.rs` `agent_wait_reasons` (about 396-440), `wait_return`, `wait_for_reason`.

The navigator note of round 02 (in `blt show B294`) asks: tell the same agent reason once for one waiting time of a role; tell it again only when the role stopped waiting and waits anew, or its agent changed. Test asked: two waits one after the other on a stuck role; the first returns with the reason, the second stays quiet.

I read `git diff HEAD -- src` in the worktree. `agent_wait_reasons` keeps no state: it scans the sessions on every call and gives the reason each time. `wait_for_reason` also sets `due` from it at round 1 and every 5th round. So a second `cruise --wait` returns at once with the same reason. The handoff says "No source change in this round" and lists no such test. The note is neither in the handoff `Contract notes` nor reported as `not done`.

Reproduce: the test at `tests/cli.rs:87921` setup, then run `navigate cruise --wait` twice. Expected: the second returns no agent reason (it stays a wake or waits). Actual by code reading: the same reason. (Not run as a probe; the code has no memory of a told reason, so reading is enough.)

Expected: the told reason is remembered per role and agent for the waiting time; it is told again only after the role stopped waiting or its agent changed; a test with two waits proves it.

### lead-2 of round 01: done

`tests/cli.rs:87995` exists. Mutant in a temp copy, dropping `limits.limit(&agent).is_none()`: the test failed (handoff claim; the line `src/loop/cruise.rs` has the condition and the test asserts a wake reason). Accepted.

## Verified claims

- Handoff claim for the new test, gates (fmt, clippy, tests): taken from the handoff run; the code fingerprint matches. Not repeated by me.
- Mutants: lead-2 has the handoff's own mutant; lead-1 has no code to mutate.
- Case groups (files, failing tool, parallel work, repository, system, restarts): not used here, because the round is a later round with one missing behavior; the earlier cases were checked in round 01.

## Not verified

- Race at once re-entry and one false return in a race (round 01 notes): unchanged.
