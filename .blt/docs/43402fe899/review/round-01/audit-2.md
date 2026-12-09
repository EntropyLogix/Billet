# Audit: B115, round 01 (2)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `2eaa02010578a80749787e84dedfa29e2c166ace`, diff `0fc7f0ff1e41`, untracked `e69de29bb2d1`. The code worktree status did not change after the probes and mutants.

## Findings

### 2-1 (P1) A failed move leaves an open thread closed

- Where: `loop/bin/loop:9952-9967`.
- Problem: `move` puts the topic in the target and closes the source thread before it puts the new open thread in the target. If the last write fails, the thread is no longer open anywhere. The source points to a target ID that does not exist, and the two indexes are not made again.
- Reproduce: In a test project, open `general.T1` for `general.api` and add chapter `zed`. Run `navigator move general.api zed` with an `mv` shim on `PATH` that fails only when asked to replace `chapters/zed/open.md` and calls the real `mv` for all other moves. The command exits `2`. The topic is in `zed`; the source line ends with `(moved to zed.T1 DATE)`; the target `open.md` has no thread.
- Expected: If the move cannot write the target, keep the topic and its open thread in the source and leave both indexes valid.

### 2-2 (P2) Start reads open threads outside the current chapter

- Where: `loop/bin/loop:9427-9429`, called by `nav_start` at `loop/bin/loop:9977`; `tests/cli.rs:31551-31568`.
- Problem: The shared layout check reads `general/open.md` before `start` picks the current chapter. The same check also blocks an explicit `show` in another chapter. The permission test only blocks reads from `auth` while `general` is current, not the reverse.
- Reproduce: With chapter `zed` and topic `zed.api`, run `navigator use zed`. As a user without root rights, set the root `open.md` to mode `000`. `navigator` and `navigator show zed.api` both exit `2` and name the root `open.md`. Restore read access and `show` succeeds.
- Expected: With `zed` current, `start` gets the `general` count from its index without reading its threads. A `show` for `zed.api` does not read `general` threads. Test the case where `general` is not current.

### 2-3 (P2) Commands other than start read `current.md`

- Where: `loop/bin/loop:9436-9438`, reached through `nav_need_dir` at `loop/bin/loop:9479-9480`.
- Problem: The shared layout check parses `current.md`, even for an explicit topic or chapter. The contract allows only `start` to read it.
- Reproduce: Run `navigator use zed` with topic `zed.api` present. As a user without root rights, set `current.md` to mode `000`. Both `navigator show zed.api` and `navigator use general` exit `2` because `awk` cannot read `current.md`. Restore read access and `show` succeeds.
- Expected: `show zed.api` reads the named topic, and `use general` writes the new choice without reading the old one.

### 2-4 (P3) The legacy bad topic error now points to setup

- Where: `loop/bin/loop:9702-9704`.
- Problem: `topic` checks if the notes exist before it checks the name. With no chapters, this changes a B113 error.
- Reproduce: In a project with a registry but no notes directory, run `navigator topic BAD` at the base and in round `01`. Both exit `2`. The base says `"BAD" is not a topic name`; round `01` says the notes directory does not exist and gives a `Next:` line for setup.
- Expected: Keep the bad topic name error when there are no chapters. Setting up notes does not make `BAD` a valid name.

## Verified claims

- `cargo fmt --check`, `sh -n loop/bin/loop`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and `cargo test --locked --quiet` all exit `0`. The full run includes all named handoff tests: 13 unit tests and 352 CLI tests passed.
- Legacy start and bare commands: `tests/cli.rs:30822` and `31427`. The chapter start test checks the chapter list, counts, colon in `Chapter:`, `use`, and recovery when `current.md` names a missing chapter. A probe also confirmed that absent `current.md` gives `general` without creating the file, and that `general` comes before `0alpha`. No mutant for these state and text checks. A mutant that reads the other named chapter's notes fails at `tests/cli.rs:31558`, but does not check the case in 2-2.
- Chapter writes and IDs: `tests/cli.rs:31427` checks chapter creation and updates, the kept setting, and an explicit write to `billing` while `auth` is current. A mutant that sends topic creation to `general` fails when the test tries to record a decision in `auth.tokens`. `tests/cli.rs:31630` checks bare name refusals, case folding, and qualified output. A mutant that prints a bare ID on `open` fails at `tests/cli.rs:31698`. The separate read probe found 2-3.
- Move: `tests/cli.rs:31752` checks the whole topic file, both thread lists, both indexes, error cases, and the new ID in the moved thread refusal. A mutant that writes today's date in the target instead of the old open date fails at `tests/cli.rs:31869`. The test does not force a write to fail; the probe found 2-1.
- Git and foreign files: `tests/cli.rs:31917` checks chapter files, root `about.md` and `current.md`, and file refusals. A mutant that drops chapter topic files from the Git report fails at `tests/cli.rs:31935`.
- Text: `tests/cli.rs:17624`, `31152`, and `32009` check usage, the README, and the navigator role. I compared the role with the design: the only difference is the person's requested change to Start step 4. No change to `loop/SKILL.md`. No mutant for text checks.

## Not verified

- The contract says every output line names the chapter. The exact views also show raw Markdown, `- none`, and the B113 `Not committed:` format. I checked the command results and printed thread IDs against the views. The person would need to say if the rule should also change those lines.
