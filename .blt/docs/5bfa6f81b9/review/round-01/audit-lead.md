# Audit: B293, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B293` and `blt-loop status B293`: `Code: matches the handoff (HEAD b1f64208f915c4c003c951044454fb3959af68d4 diff 25224945a9eb untracked e69de29bb2d1)`. Audited the worktree `/config/workspace/Billet-b293` as a diff against `b1f6420` (main), changes not committed.

## Findings

### lead-1 (P1) One bad registry file drops all issue IDs from the saved state

- Kind: forced failure
- Where: `src/loop/navigate/save.rs` `project_issue_ids` (`billet::store::load_all(&registry)`, `let Ok(loaded) = ... else { return Vec::new() }`) and the `data.issues.retain(...)` call in `save_state`.
- Problem: `load_all` fails when one file in `.blt/open` or `.blt/closed` is not a good issue. Then `known` is empty and `retain` removes every ID, also IDs of good issues. `blt list` in the same registry skips the bad file with a warning and lists the other issues. Contract point 3 says to keep the IDs that are issues of this project.
- Reproduce (probe, in a temporary project with issues B1, B2, transcript with `blt note B1 x && echo B2 SHA-256 P1 A12`): `echo garbage > .blt/open/zzzz.md`; `blt list` prints `blt: warning: skipping .blt/open/zzzz.md ...` and `OPEN (2)`; `blt-loop navigate save broken` (worktree build); the state has `## Issue IDs from shell commands` / `- none`. Without the bad file the same save gives `- B1, B2`.
- Expected: the saved state keeps the IDs of the issues that can be read (`- B1, B2`), as `blt list` does; one bad file does not empty the list. A test for this case.

### lead-2 (P2) With `listen start`, the start does not say that a wait already runs

- Kind: normal use
- Where: `src/loop/navigate.rs:2352` (`let listening = listen_always && channel::own_listening(...)`) and the `Listen:` lines after it; `loop/roles/navigator.md:45`.
- Problem: contract point 1: "When one already listens, say that and do not ask for a new one." Only `listen always` checks for a running wait. With `listen start` (the default), the role says to start a wait "only after the person allows it", so the navigator asks the person for a new wait while one runs, and a second one can start.
- Reproduce (probe): project with a channel, `blt-loop navigate listen start`; start `CLAUDECODE=1 blt-loop navigate inbox --wait` in the background; `blt-loop navigate channel` prints `- proj (you): listens now`; `blt-loop navigate` prints `Talk: ask` and no line about the running wait. After `listen always` the same start prints `Listen: always; a wait runs now, do not start another`.
- Expected: with `listen start` and a wait of this project running, the start says that a wait runs and that no other is needed (for example `Listen: start; a wait runs now, do not start another`); the role text says this for both settings; a test for `listen start` with a running wait.

### lead-3 (P2) README does not agree with the new save and load output

- Kind: normal use
- Where: `loop/README.md:1055-1070` (save and load paragraphs).
- Problem: Done when: "The README and the help agree with the new output." The handoff says the README does not describe this output, but it does: save "has ... issue IDs that shell commands named" (now only IDs that are issues of this project, on one line), and load prints "then `--- saved state N ---` and the saved state" (with the talk, the state is now printed without `Recent exchanges`). Times of the state are now local; the README says nothing of that.
- Reproduce: `sed -n 1049,1075p loop/README.md` in the worktree; `git diff b1f6420 -- loop/README.md` is empty.
- Expected: the README says that save keeps only issue IDs of this project, that its times are local, and that `load` with the talk leaves `Recent exchanges` out of the state.

### lead-4 (P3) New role text line is not wrapped like the rest of the file

- Kind: normal use
- Where: `loop/roles/navigator.md:45`
- Problem: the new sentence makes a line of 151 characters; the lines around it are at most 78.
- Reproduce: `sed -n 38,47p loop/roles/navigator.md | awk '{print length}'`.
- Expected: the paragraph wrapped like the other lines; prompt snapshots updated if they change.

## Verified claims

Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -q -- -D warnings` exit 0; `cargo test -q` exit 0 (cli 1052 passed 1 ignored, unit 159, loop_prompts 23, other 14).

Contract points:

- 1 (wait runs, `listen always`): `loop_navigator_start_shows_talk_and_a_running_wait` asserts `Listen: always; a wait runs now, do not start another\n` and no `start now in the background`. Probe: a wait of another project does not count (start of `proj` while `other` waits: `start now in the background`); after `kill -9` of the wait, the start says `start now in the background` again. `listen start` case: lead-2.
- 2 (`Talk:`): same test asserts `Talk: ask\n`, then `Talk: free\n` after `talk free`. Probe: `Talk: ask` printed with `listen start` too.
- 3 (issue IDs): the three `save_and_load_*` tests assert `- B1, B2\n` / `- B2\n` and no `SHA-256`, `P1`, `A12`. Probes: prefix `EF` gives `- EF1, EF2` (`B1` dropped); closed issue B2 kept; save from a linked worktree, with B3 added on main after the worktree was made, keeps `B3, B1`. Bad registry file: lead-1.
- 4 (local time): `loop_navigator_save_uses_local_time_and_load_with_talk_drops_exchanges` asserts `- Date: 2026-12-21 01:30` and `### Person (2026-12-16 15:30)` with `TZ=XXX-5:30`. Probe with `TZ=Europe/Warsaw`: `Date: 2026-12-24 04:45` at 04:45 CET; `load --list` shows both the old UTC date and the new local date.
- 5 (exchanges): same test, `load` keeps and `load --talk` drops `## Recent exchanges`; `loop_navigator_talk_options_and_setting` checks exact `--talk` output. `Recent exchanges` is the last section of `render`, so the cut drops nothing after it (read `render`).
- 6 (sentence): `loop/roles/navigator.md` Notes has the exact sentence; `loop_navigator_role_text_and_docs` asserts it. The old check `!contains("language")` is now `!contains("language setting")`; needed, as the sentence has the word `language`.
- A state saved by 1.5.7 still loads: checked by a probe. Saved a state with the installed `blt-loop 1.5.7` (UTC date `2026-12-24 03:45:10 UTC`, five IDs one on each line, exchanges); the worktree build `navigate load` exit 0 prints it as saved; `navigate load --talk` exit 0 prints it without `Recent exchanges`. The handoff's evidence for this point uses only states saved by the new code; no test loads a 1.5.7 state, but the contract asks for no test of it.
- README and help: lead-3. Help (`src/loop/text.rs`) lists only usage; no change needed.
- Basic English: new texts are short and clear; line wrap: lead-4.

Case groups:

- files: missing, unreadable, not made by the tool, empty: checked by a probe for a bad file in the registry (lead-1). A missing registry gives no issues, so `- none` is right (read `project_issue_ids`). A saved state not made by the tool: the 1.5.7 state loads.
- a tool or command failing in the middle of a change: not used here, because the change writes no new files; save still writes the state as before (code not changed).
- parallel work: checked by a probe (wait of another project not counted; issue added on main after the worktree was made is found).
- the repository: checked by a probe for a linked worktree; submodules, renames and long histories not used here, because the change reads no git history.
- the system: not used here for other OS, because I have only Linux; `local` for Windows was not changed (only made `pub(super)`). Time zones checked by a probe (`TZ=Europe/Warsaw`) and by the test (`XXX-5:30`). Long paths and letter case: not used here, because the change adds no path handling.
- a run started again or stopped in the middle: checked by a probe (wait killed with `kill -9` is not counted as running).

Mutants (in a copy of the worktree in a temporary directory, only the tests for the point):

| Mutant | Tests | Result |
| --- | --- | --- |
| M1 `own_listening` returns `false` | `start_shows_talk_and_a_running_wait` | caught |
| M2 `Talk:` fixed to `ask` | same | caught |
| M3 `data.issues.retain(...)` removed | three `save_and_load_*` | caught (3 failed) |
| M4 `Date:` back to `now_stamp()` (UTC) | `save_uses_local_time_...` | caught |
| M5 exchange times in UTC | same | caught |
| M6 exchanges cut also without the talk | same, `talk_options_and_setting` | caught (2 failed) |
| M7 exchanges never cut | same two | caught (2 failed) |
| M8 IDs one on each line | three `save_and_load_*` | caught (claude test) |

Point 6, README, Basic English: text points, no mutant.

## Not verified

- Local time on Windows and macOS: needs a run there of `loop_navigator_save_uses_local_time_and_load_with_talk_drops_exchanges` (it is `#[cfg(unix)]`, so Windows has no test of it).
- `navigate cruise --wait` as the running wait: `cruise.rs` takes the same listen lock (`begin_listen`, read), so the start should say `a wait runs now`; a probe with a running cruise would confirm it.
