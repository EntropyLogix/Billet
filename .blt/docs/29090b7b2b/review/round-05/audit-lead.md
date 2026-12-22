# Audit: B251, round 05 (lead)

## Verdict

accepted with notes

## Code state

The worktree matches the handoff: `HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff cc20296acadc untracked e69de29bb2d1` (`Code:` line of `blt-loop audit B251`, and `blt-loop fingerprint` in the worktree gave the same). The diff from the base (`git merge-base HEAD main` = HEAD, all changes not committed) has 11 changed files and no new files. The issue has no `Contract notes:` IDs; the handoff says `None`.

## Findings

### lead-1 (P3) In a `work` run, the refusal at a round limit stop does not name the way to accept

- Kind: normal use
- Where: `src/loop/accept.rs:886-892` (refusal and its `answer_next()` line), `src/loop/engine/driver.rs:1287-1300` (round limit stop with only `one-more-round` and `stop`), `loop/README.md:65-67`
- Problem: In `work`, `changes needed` is not a stop: the engine runs `blt rework`, and at the round limit it stops with `round limit`. Accept there exits 2 with `B1 is in an active run with no open changes needed stop.` and `Next: blt-loop session wait B1`. `session wait` and `status` show the same round limit stop, which offers only `one-more-round` and `stop`. Nothing says that `answer B1 stop`, then accept, takes the round. That way works (probe), so no data is at risk and the refusal is what round-04 D1 asked for ("until the next round is submitted or the run ends"). `loop/README.md` and `loop/SKILL.md` do not say that accept in an active run needs an open `changes needed` stop.
- Reproduce: scratch copy, probe test with `cruise_setup`/`cruise_prepare`: `blt-loop work B1 --rounds 1` with `CRUISE_VERDICT_R01=changes needed`; `session wait` shows `Stop: B1 round 01: round limit` with `one-more-round` and `stop`; run file `kind=work`, `state=running`, `engine=1`; status `claimed`. `blt-loop accept B1 --reason "probe accept"` exits 2 with the message above. `answer B1 stop` gives `Run ended: 1 issue: 0 closed, 1 stopped`; accept then exits 0 with `accepted round 01 with changes not done: probe accept 2`, status `review`, note by `person`.
- Expected: When accept refuses in an active run at a stop that is not a `changes needed` stop, its `Next:` line (or the stop) names the way that works, for example answer `stop`, then `blt-loop accept ID --reason TEXT`. The loop README says the rule in one sentence.

### lead-2 (P3) A changed README line is not wrapped

- Kind: normal use
- Where: `loop/README.md:929`
- Problem: The changed line has 103 characters; the lines around it are wrapped at 80 or less.
- Reproduce: `awk 'FNR==929{print length}' loop/README.md` in the worktree gives `103`.
- Expected: The paragraph is wrapped as the rest of the file.

## Verified claims

- Round-04 D1, `work` case: `tests/cli.rs:61486` passes; it checks exit 2 with the full stderr for the person and `--by navigator`, unchanged decision, issue `status`/`notes`/`history`/`claim_id`, `run` and `engine` bytes, no transaction file, no `stop` or `answer`, then round 02 is submitted, accepted and closed and round 01 keeps `changes needed`. Mutant M15 (`in_active_run` returns false for `work`) fails it at `:61531`.
- Round-04 D1, restarted cruise: `tests/cli.rs:61593` passes; it checks a new `run-id`, the same refusal and no writes, then the restarted cruise closes round 02. Mutant M2 (no `open_changes_needed_stop` check) fails it at `:61672`.
- The rest of the D1 case group: checked by reading. In the window after the lead's `blt rework` and before the stop is written, there is no open stop, so accept refuses. Stops of a cruise are moved aside by a new run (`src/loop/session.rs:796-816`), so a restarted cruise has no old stop. A round limit stop in the same cruise comes after a taken rework and is refused by the token; in a restarted cruise the round count starts again (`base`), so no round limit stop is reached before dev starts.
- Mutants with no failure, all equivalent: M1 (no `run_kind() != "cruise"` part): a `work` run never writes a `changes needed` stop and moves old stops aside at start, so `open_changes_needed_stop` is already false. M3 (open stop of any round) and M4 (open stop of any kind and role, same round): no reachable stop has the current round, no role and no token while status is `claimed` after `changes needed` (see the line above).
- Contract, stop offers accept: `tests/cli.rs:14479` passes. Mutant M9 (no accept on stops read back) fails `:61063` at `:61112`. Removing accept from `answer_stop` alone is equivalent (round 04).
- Contract, reason and changes not done in the decision: M5 (no reason) and M6 (no list) fail `:58832` at `:58888` and `:58892`. M16 (navigator named as person) fails `:14479` at `:14522`.
- Contract, dev claim ends and the closer goes on: M7 (status stays `claimed`) fails `:58832` at `:8803`. M10 (stale stop never seen as stale) fails `:14479` at `:14533` and `:14548` at `:14583`.
- Contract, refusal for an issue with no review round: M8 (any `claimed` issue passes) fails `:58832` at `:58852` and `:61395` at `:61427`. M13 (no reopen check) fails `:61395` at `:61427`.
- Earlier rounds: M11 (no queued-answer check) fails `:60837` at `:60893`; M12 (no taken-rework token check) fails `:61170` at `:61227`.
- Handoff pre-fix failures: not replayed; M2 and M15 make the same faults and the new tests catch them.
- Gates in the worktree: `cargo fmt --all -- --check` passed; `cargo clippy --locked --quiet --all-targets -- -D warnings` passed; `cargo test --locked --quiet` exit 0: 14, 80, 908 (1 ignored), 23 passed, 0 failed.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. After a `work` run ended with `stop`, with the round-01 decision missing, empty, with no `## Verdict`, or mode 000, accept exits 2 with `B1 is claimed: there is no review round to accept.` and status stays `claimed`. A decision written by hand with only `## Verdict` / `changes needed` is accepted: verdict `accepted`, `## Decided by the person` with the reason and `Changes not done: None.`
- Failure in the middle (all or nothing): not changed in round 05 (no change in `src/store/review_write.rs` or the save path since round 04); the fault tests `tests/cli.rs:60551,60602,60657,60714,60771` pass in the full suite.
- Parallel work: checked by probes and tests: `work` run (`:61486`, lead-1 probe), restarted cruise (`:61593`), same cruise (`:61170`). Other issues changing main: checked by a probe. `main` has 10 new commits; in a shared clone, the branch change on the base merged with `origin/main` has one conflict in `src/loop/engine/driver.rs:664` (`process_answer`): this branch adds the obsolete-answer and rework-token blocks, `main` adds a block for the answer `again` at a `failed` stop. The blocks are independent; the closer keeps both when it runs `git rebase main`.
- Repository (submodules, nested checkouts, renames, long histories): round 05 changes no Git code; tests `:59990,59540` pass in the full suite. Long histories: reopen uses the last `reopened:` line (`:61395`).
- System (another OS, another Git version, long paths, case-folding file systems): not used here, because round 05 changes no path or Git code; Linux only.
- Run started again or stopped in the middle: checked by tests and probe: restarted cruise (`:61593`), `navigate cruise stop` without a new start (`:61280`), `work` run stopped with `answer stop` then accept (lead-1 probe).

## Not verified

- A person's own `kind=one` dev session (started by hand) that runs while the same person runs accept: accept does not check it, as for any dev session outside the engine. A probe with `session start` and a paused dev would confirm what the running dev then does. This is outside the round-04 D1 case group (no engine run).
