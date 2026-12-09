# Audit: B115, round 03 (2)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 2eaa02010578a80749787e84dedfa29e2c166ace diff ce5595b72f30 untracked e69de29bb2d1`. The diff against `main` changes four files. Worktree status stayed the same after the probes.

## Findings

### 2-1 (P1) A read error can leave a chapter unusable

- Where: `loop/bin/loop:9752-9762`, `:9371-9375`, `:9800-9801`; `loop/README.md:628-630`.
- Problem: `topic` writes a new file and prints success before the second index read. If that read fails, the new topic stays but is not in the old index. Start and `show` then refuse even after reads work again. `decide` also keeps its new decision if the last index read fails.
- Reproduce: Make notes with `general.api` and a second chapter. Run `navigator topic general.new` with an `awk` shim that exits 2 only for `*/.navigator/topics/new.md`. It exits 2 but prints `Topic general.new added`; `topics/new.md` exists and `index.md` is byte-equal. Run start or `navigator show general.api` without the shim: both exit 2 and say the new file was not made by blt-loop. In fresh notes, make `grep -c` on root `open.md` fail only after `topics/api.md` contains the text passed to `decide`. `decide` exits 2 and keeps both the old index and the new decision.
- Expected: On a read error, refuse without a success line. Keep the old index and do not leave behind the new topic or decision. Start and `show` must work again after the read error is gone.

### 2-2 (P1) A read error in `move` can give two threads the same ID

- Where: `loop/bin/loop:9955-9956`, `:9977-9981`, `:9897-9903`.
- Problem: `move` uses only the exit status of `tail` when `sed` reads the target `open.md`. If `sed` fails and gives no numbers, `move` starts at `T1` even when the target has a `T1`.
- Reproduce: Open one thread in `general.api` and one in `zed.db`. Run `navigator move general.api zed` with a `sed` shim that exits 2 only for `*/.navigator/chapters/zed/open.md`. The command exits 0, says `Moved thread general.T1 to zed.T1`, and leaves both target rows with `T1`. Run `navigator done zed.t1` without the shim: it marks both rows done.
- Expected: If `move` cannot read the numbers, refuse and leave both chapters unchanged. If it can read them, give the moved thread the next free ID, `zed.T2`.

### 2-3 (P2) The tests miss a read error in one topic count

- Where: `tests/cli.rs:32219-32245`; `loop/bin/loop:9610-9624`.
- Problem: The `grep -c` shim in the test fails both the per-topic count and the chapter total. The total check hides the loss of the per-topic check.
- Reproduce: In a copy, bypass only the first `grep -c` status check in `nav_index_make`. `loop_navigator_index_refuses_when_a_file_cannot_be_read` still passes. In notes with an open `general.api` thread, run `navigator topic general.api` with a `grep` shim that exits 2 only for `grep -c` with the pattern ending in ` api: `. The original exits 2 and keeps the index. The mutant exits 0 and writes `- api: decisions 0, open threads ` with no count.
- Expected: A test fails if a per-topic read error is ignored even when the chapter total can be read. Check exit 2 and the old index bytes.

## Verified claims

- D1: `loop_navigator_move_refuses_when_an_index_cannot_be_made` checks read errors before and after the move, unchanged files, no extra files, and working start and `show` (`tests/cli.rs:32075-32108`). It caught mutants that skip the target precheck, skip undo on a target rebuild error, or count a failed topic read as zero. `loop_navigator_move_keeps_the_notes_when_a_write_fails` passes for all five write failures.
- D2: `loop_navigator_move_keeps_the_backups_when_the_undo_fails` checks the refusal, the backup name and old bytes, and the return of the source topic (`tests/cli.rs:32140-32171`). It caught a mutant that let cleanup remove the target `open.md` backup.
- D3 and usage: `loop_navigator_role_text_and_docs` checks the new README prefix rule (`tests/cli.rs:32504-32516`). The role matches the design text after the change to Start step 4. `loop_shows_people_only_the_usage_forms` and `loop_navigator_has_no_notes_language_setting` check `usage()` and `NAV_USAGE`. `git diff` shows no change to `loop/SKILL.md`. No mutants for text.
- Index rebuilds: `loop_navigator_index_refuses_when_a_file_cannot_be_read` checks mode `000` and errors in `awk` and `grep` for all five commands, with the old index and notes unchanged (`tests/cli.rs:32192-32255`). It caught mutants that count a failed topic read as zero, skip both `open.md` read checks, or skip the precheck in `decide`. Skipping only the per-topic check survived (2-3). The probes in 2-1 check the second read that the handoff did not test.
- Chapter scope and old notes: A probe logged reads by `awk`, `cat`, `grep` and `sed`. Start printed bare `T1` with no chapters and bare `done t1` worked. With chapters, start used the kept chapter and showed `general`, `aaa`, `zed` with their counts. It did not read other chapters' topics or `open.md`. The five named commands read only their chapter and did not change `current.md` or other chapters. The five bare forms refused with `Next:` and changed nothing. The start test also caught a mutant that always picked `general`.
- Move and Git: `loop_navigator_move_transfers_topic_and_open_threads` checks file bytes, thread dates, done threads, new IDs, both indexes and the old ID redirect (`tests/cli.rs:31855-31937`). It caught a mutant with wrong new numbers. `loop_navigator_chapters_git_and_foreign_files` checks the `Not committed:` paths and foreign files (`tests/cli.rs:32364-32452`). No mutant for Git output text. The probe in 2-2 checks a read error before ID assignment.
- Gates: `sh -n loop/bin/loop`, `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked --lib --test cli`, `cargo +1.89 test --quiet --locked` and `git diff --check` passed. Both test runs passed 13 library and 358 CLI tests.

## Not verified

The late read probes used shims, not a disk fault. They checked what the command does when the read tool gives exit 2.
