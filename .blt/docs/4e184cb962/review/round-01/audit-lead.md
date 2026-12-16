# Audit: B158, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff 866102fe6762 untracked d4539c0cbcd9`.
The diff is against that commit, including new `src/loop/accept.rs`. No
extra auditor report was present. No numbered `Contract notes:` apply.

## Findings

### lead-1 (P1) Close refuses the accepted branch after fast-forward

- Kind: normal use
- Where: `src/loop/close/proof.rs:217-286`, `src/loop/close.rs:630-638`.
- Problem: After a fast-forward, `merge-base` of the handoff HEAD and main is the handoff HEAD. The count is zero, so `check_code` tries only the last two parents. The accepted change can span more commits. The issue stays in review even when the full change is on main.
- Reproduce: On a linked worktree after acceptance, make two code commits, leave a new file, and run `accept --no-audit`. Run `close`, commit that file, run `close --rebase`, and fast-forward main. `close --finish --summary finish` exits 2: `the commits of b1 are not the accepted change of round 02.` The saved `Change base` is three parents back and the tree matches. A branch with 205 extra commits also failed.
- Expected: `close --finish` finds the full accepted change, closes the issue and leaves the accepted commits on main.

### lead-2 (P1) A failed or stopped write leaves partial acceptance

- Kind: forced failure
- Where: `src/loop/accept.rs:526-542`, `src/loop/accept.rs:574-596`, `src/store.rs:717-722`.
- Problem: `atomic_write` can return an error after rename. The file may already exist when `accept` stops or rolls back, and the issue and the documents can disagree. A stopped process can also leave a round that a retry cannot use.
- Reproduce: With `LD_PRELOAD`, make `fsync` fail for the round or `open` directory after rename. In case 1, exit 2 leaves an accepted `decision.md` but no note. In case 2, failure on the round leaves `handoff.md` with no new history; failure on `open` leaves new history and no round files. In case 2, stop on the issue rename, kill the stopped process and retry: the round files are present but the issue is still on round 01, and each retry exits 2.
- Expected: After recovery, the old state is intact or the full new acceptance is present, including the note. A retry needs no manual cleanup and makes no extra round.

### lead-3 (P1) Accept saves a fingerprint after Git errors

- Kind: forced failure
- Where: `src/loop/fingerprint.rs:35-48`, `src/loop/accept.rs:311-319`, `src/loop/accept.rs:537-548`.
- Problem: A failed `git diff` can look like an empty diff. The second check repeats the same failed command and accepts the false fingerprint.
- Reproduce: Save an accepted tree, edit a tracked file and set `PATH` to a Git wrapper that exits 42 only for `diff --binary`. `accept --no-audit` exits 0, despite two Git errors, and writes the empty diff hash. With real Git, `close` then exits 2 because the code does not match the new handoff.
- Expected: Exit 2 with `Next:` and no writes when any Git step needed for acceptance fails. The public `fingerprint` command keeps its promised stdout and exit code.

### lead-4 (P1) Accept can take conflict markers from a cherry-pick

- Kind: normal use
- Where: `src/loop/accept.rs:288-309`, `src/loop/close/git.rs:193-223`.
- Problem: The checks only use operation markers. A conflicting single `git cherry-pick --no-commit` can leave no `CHERRY_PICK_HEAD` or sequencer. The index is unresolved, but `accept` can stage conflict markers in a temporary index and accept them.
- Reproduce: Create a conflicting commit on another branch. In the accepted worktree, run `git cherry-pick -n topic`. Git exits with a conflict and `git status --porcelain=v2` shows `u UU`. `accept --no-audit` writes an accepted round and exits 0.
- Expected: Exit 2 with `Next:` and no file change until the conflict is resolved or the operation is stopped.

### lead-5 (P1) The handoff can hide a changed submodule

- Kind: normal use
- Where: `src/loop/accept.rs:135-171`, `src/loop/accept.rs:340-364`, `src/loop/close/git.rs:230-249`.
- Problem: The fingerprint counts a dirty checked-out submodule. The tree has only the commit ID of the submodule, so the tree list drops that change and the lead is told to audit nothing.
- Reproduce: Save a `Change tree` with `close`. Edit a file inside an initialized submodule without a commit. `git diff --binary HEAD -- sub` shows `-dirty` and the fingerprint changes. `accept --no-audit` exits 0 and writes `None.` under `## Changes`. Committing and staging a new submodule commit instead gives `M sub`.
- Expected: Name the changed submodule if it is counted, or refuse with `Next:` if the dirty state cannot be handed over. Do not claim that the change list is empty.

### lead-6 (P2) An empty file counts as a handoff

- Kind: normal use
- Where: `src/loop/accept.rs:203-221`, `src/loop/accept.rs:477-495`.
- Problem: The no-decision path does not check that the file records the code. It can write an accepted decision when `close` cannot find the worktree or branch.
- Reproduce: In round 01 with no decision, empty `handoff.md`. `accept --no-audit` exits 0 and writes the note and the decision. `close` exits 2: the handoff has no `Worktree:` and `Branch:` lines.
- Expected: An empty handoff does not meet the handoff requirement. Exit 2 with `Next:` and no change.

### lead-7 (P2) Accept does not stop for an audit started by hand

- Kind: normal use
- Where: `src/loop/accept.rs:40-47`, `src/loop/accept.rs:471-476`.
- Problem: Only managed session directories count. An audit started by hand can be in progress while `accept` opens another round for the same issue.
- Reproduce: Leave a decision of `accepted`, edit the code and run `audit ID --extra` by hand. `status` shows `report 2: in progress [by hand]`. While that audit is in progress, `accept --no-audit` exits 0 and writes round 02.
- Expected: Refuse with `Next:` and no file change while that audit runs, as for a managed audit.

### lead-8 (P2) Next points to a command that refuses accepted with notes

- Kind: normal use
- Where: `src/loop/accept.rs:241-242`, `src/loop/accept.rs:320-329`, `src/loop/close.rs:356-382`, `src/loop/status.rs:958-964`.
- Problem: A accepts `accepted with notes` as input and says to print `close` if the fingerprint did not change. A also says `close` has no other change. In that state, `close` refuses and `status` points to `audit`.
- Reproduce: Set the verdict to `accepted with notes` and leave the fingerprint unchanged. `accept` exits 2 with `Next: blt-loop close B1`. That command exits 2 because the decision is not `accepted`.
- Expected: A reachable next step, with the same answer in `accept` and `status`. See the choice in `decision.md`; no contract change is assumed.

### lead-9 (P3) Two untracked paths have the same warning text

- Kind: rare system
- Where: `src/loop/fingerprint.rs:51-60`.
- Problem: Lossy UTF-8 conversion can give two different paths the same name in warnings.
- Reproduce: On Unix, create paths `bad-` followed by byte `ff` and `bad-` followed by byte `fe`. `fingerprint` emits two warnings with the same replacement character. A name with a line break is escaped and stays on one line.
- Expected: One warning that names each path without loss. Keep stdout, exit code and the line limit.

## Verified claims

- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and `git diff --check`: pass. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: each 579 passed, 1 ignored.
- `tests/cli.rs:41065-41288` checks exit 2, exact `Next:` output and no file or Git change for the listed refusal fixtures. Real Git probes confirmed merge, rebase and plain cherry-pick refusals. See `lead-4`, `lead-6` and `lead-7` for missed paths.
- `tests/cli.rs:41292-41417` checks the exact decision, note, review status, `status`, `report`, case 1 close, both accepted input verdicts in case 2, the unknown-tree fallback and the lead prompt. An extra probe checked that `report` lists a new round when it has only an old session row.
- `tests/cli.rs:41528-41668` checks both close paths after the partial commit with a symlink, the `A`, `M`, `D` list, old documents, an ignored staged file and preservation of the index. A main checkout probe also reached `closed` after case 2. See `lead-1` and `lead-5` for other paths.
- `tests/cli.rs:41758-41842` checks clean and ignored paths, the untracked file and symlink, ten warnings and the count after them. It checks old stdout and success. The prompt and usage snapshots cover both close refusal lines and the changed role text. `loop/README.md`, `loop/SKILL.md` and the `flow` snapshot name the command. No other role is told to run it.
- Files: checked by a probe for unreadable and empty files and a decision written by hand. Missing files are checked by the refusal tests.
- Tool failure: checked by a probe. A failed rename rolls back; errors after rename and a failed Git diff do not, as noted in `lead-2` and `lead-3`.
- Parallel work: checked by a probe for two accepts on the same issue, two issues in linked worktrees with one registry, and another issue moving main while the worktree is open. The registry kept both separate issues, and only one accept of the same code took effect.
- Repository: checked by a probe for a submodule, a nested checkout, a rename (`D` and `A`) and long history. The nested checkout and rename are listed; see `lead-1` and `lead-5`.
- System: checked by a probe on Linux with Git 2.43.0, long paths, spaces, two paths that differ by case, SHA-1 and SHA-256, and a named registry outside the Git checkout. Other systems are listed under Not verified.
- Restart and stop: checked by a probe. A repeat without code change does not write; a repeat after a change makes the next round. A stop between the document writes and the issue rename blocks a retry (`lead-2`).
- All 26 mutants were caught in a temporary source copy. M1-M9 (reason, status, running audit, handoff, verdict, missing decision, worktree, equal fingerprint, Git operation) failed `loop_accept_refusals_leave_files_unchanged`.
- M10-M18 (decision, notes, unknown tree, path list, case 2 decision, next-round history, report, close proof) were caught by the case 1, case 2 and close tests named above. Both partial commit tests caught the changed note in M15.
- M19-M22 and M26 (warning limit, missing warning, stdout, exit code, ignored paths) failed `loop_fingerprint_warns_about_untracked_code`. M23-M25 (review status, decision without the flag, recorded branch) failed the accept tests. Text, documents and configuration do not need mutants. Probe-only findings add no separate mutant.

## Not verified

- Another OS, another Git version and a file system that ignores case were
  not available. The same probes on those systems would check those cases.
