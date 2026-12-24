# Audit: B296, round 02 (gate)

## Verdict

changes needed

No decision file is written: `gate-2` needs a person or architect choice about the exact form of `Loaded before` in a `--full` load.

## Code state

The header `Code:` line matches the handoff (`HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff eecb3b1d4280 untracked afe33a57f800`). `git status --short` in `/config/workspace/Billet-b296` shows the twelve modified files and three new paths. No audited file changed during this audit. Probes and the mutant copy ran in `/config/workspace/Billet/tmp/` and were removed at the end.

## Findings

### gate-1 (P1) `--write` deletes an existing compact file when it cannot read it before a rollback

- Kind: forced failure
- Where: `src/loop/navigate/compact.rs:1322` (`let old = fs::read(&file_path).ok();`), `src/loop/navigate/compact.rs:1333-1357` (rollback after `remove_file` fails).
- Problem: The code takes a read error on the old compact file as "no old compact file". When the old compact file exists but cannot be read, and then the draft cannot be removed, the rollback removes the newly written compact file and so deletes the old one too. stderr says `The compact file is as before: PATH`, but the file is gone. This breaks D2 of the round-01 decision (keep the old compact file unchanged, or no compact file only when none existed) and loses data.
- Reproduce: In a scratch project, make and write a good compact file for 2026-12-15, write a draft again with `navigate compact 2026-12-15`, then `chmod 000` the compact file and `chmod 500` the `compact/` state directory. Run `blt-loop navigate compact 2026-12-15 --write`. It exits 2 with `cannot remove the draft ...`, `The compact file is as before: ...`, and `Next: ... --write again`. The draft stays. The old compact file does not exist after the run; its sha256 before the run was `5bd5e69adc603f4ca566fdf18d768f70da4535b7a096f4344fd50aab75ca41a7`. Probe output: `after: compact file MISSING`.
- Expected: On a failed draft removal, the old compact file stays with its old bytes (or there is no compact file only when none existed before this write), also when the old file cannot be read. The command must not say `The compact file is as before` when the file is gone. The draft stays.

### gate-2 (P2) `Loaded before` loses the compact form (and its size) for a day kept compact

- Kind: normal use
- Where: `src/loop/navigate/load.rs:180-197` (`day_list`), `src/loop/navigate/load.rs:355-369` (`before`), `tests/cli.rs:89344-89356` (new test asserts the `--full` output).
- Problem: Exact form [13] says a day read or loaded through its compact file is `YYYY-MM-DD (N KB, compact)`, and architecture decision 13 says `Loaded before` uses the form kept in the loaded-days file with the size of that form now. `day_list` decides the compact form from whether compact text is available in this load, not from the kept form. Two cases on the same path:
  - Case A (`--full`): a day kept as `day 2026-12-15 compact` and not loaded now prints `2026-12-15 (compact)` with no size. In the new test, after a compact load, `load --full --day 2026-12-14` prints `Loaded before: 2026-12-15 (compact)`. Exact form [13] expects `2026-12-15 (N KB, compact)`, but round-01 decision D1 says `--full` reads no compact file. The two rules conflict for this one case, so a person or the architect must choose the form.
  - Case B (no `--full`): the same kept compact day, when its compact file can no longer be read or parsed, prints `2026-12-15 (3 KB)` with no compact part. Probe: load 2026-12-15 compact in session `sc`, make `talks/2026-12-15.compact.md` contain `nonsense`, then `load --day 2026-12-14` as `sc` prints `Compact file of 2026-12-15 not used: ... no title line` and `Loaded before: 2026-12-15 (3 KB)`. It should keep the compact form, for example `2026-12-15 (3 KB, compact)` with the size this load reads for that day. The code has the same result when the compact file parses but gives no compact text (all sections fall back).
- Reproduce: Case A: with a good compact file for 2026-12-15, run `load --day 2026-12-15` as session `sb` (prints `Loaded now: 2026-12-15 (1 KB, compact)`), add talk on 2026-12-14, then run `load --full --day 2026-12-14` as `sb`; output has `Loaded before: 2026-12-15 (compact)`. Case B: run the probe above for session `sc`.
- Expected: `Loaded before` keeps the compact form of a day kept compact. Case B prints `2026-12-15 (N KB, compact)` with the size a load reads now. For Case A the person or architect decides between reading the compact file for its size (`2026-12-15 (N KB, compact)`) or changing exact form [13] to allow `2026-12-15 (compact)` for a `--full` load; the code, test and README then match that choice. No decision file is written for this finding.

### gate-3 (P3) An unreadable stored draft is treated as no draft

- Kind: forced failure
- Where: `src/loop/navigate/compact.rs:1299` (`let Ok(input) = fs::read(&draft_path) else`), `src/loop/navigate/compact.rs:1420-1422` (`fs::read(&draft_path).ok().map(...)`), `src/loop/navigate/compact.rs:1447` (`Draft: ...`).
- Problem: A stored draft that exists but cannot be read is treated as absent. `--write` exits 2 with `no draft of a compact for DAY` and tells the navigator to give the draft with `--draft`; it does not name the draft path or the read error. `navigate compact DAY` prints `Draft: none` and no table, while the draft file is there, and it does not make a new draft from the compact file because the draft path exists. The draft and compact file stay unchanged.
- Reproduce: With a valid draft in `<state>/compact/2026-12-15.md`, run `chmod 000` on it. `navigate compact 2026-12-15 --write` exits 2 with stderr `blt-loop: no draft of a compact for 2026-12-15` and the `Next: run ... --draft` line. `navigate compact 2026-12-15` exits 0 with header `Draft: none`, no `--- table ---`, and the role text. Probe confirmed both outputs.
- Expected: The command names the draft path and the read error (a refusal that says the draft cannot be read, not that there is no draft). The show output names the existing draft, or the refusal stops before the role text; it does not say `Draft: none` while the file exists.

## Verified claims

### Gates and code state

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0.
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test -q`: exit 0 (lib 14 passed, `blt-loop` bin 191 passed, CLI 1080 passed and 1 ignored, `loop_prompts` 23 passed).
- Read the full diff against `HEAD` in `src/loop/navigate/load.rs`, `src/loop/navigate/talk.rs`, `src/loop/navigate/compact.rs`, `src/loop/navigate.rs`, `src/loop/help.rs`, `src/loop/text.rs`, `loop/README.md`, `loop/roles/navigator.md`, `loop/roles/compact.md`, the new tests in `tests/cli.rs:88873-89588`, the compact unit tests, and `tests/snapshots/loop/navigate/compact/expected.json`. No code comments were added.

### Round-01 decision items (later round)

- D1 (`load --full` reads no compact file): read `parse_load` (`load.rs:19-35`), `read_talk` (`load.rs:247-272`) and `load` (`load.rs:298-305`). `load` passes `!full`, so `--full` calls no `compact_day` and adds no compact warning. `--list` and `--full --list` are refused by `parse_load`. Ran `loop_navigator_load_full_reads_no_compact_file` (passed): it checks a broken compact file (`Choice: big`), `--full` alone and before or after `--all`, `--today`, `--days 2`, `--day 2026-12-15`, no `Compact file of` line, full day text and no `Short form`. Mutant in the copy: pass `true` to `read_talk` in `load`; the new test failed (`loop_navigator_load_full_reads_no_compact_file`), then the copy was restored. The existing round-01 `--full` and `--list` asserts pass. Gap: `Loaded before` in gate-2.
- D2 (`--write` keeps state when draft removal fails): read `Action::Write` (`compact.rs:1298-1368`). It reads the old compact bytes before the write, writes the new compact file, then on `remove_file` failure puts the old bytes back or removes the new file, prints no table or `Compact file:` path, and keeps the draft. Ran `loop_navigator_compact_write_keeps_the_old_state_when_the_draft_stays` (passed): old none and old present with a read-only `compact/` directory, exit 2, exact stderr, draft kept and bytes restored with mode 0600; with the directory writable, the write succeeds and removes the draft. Mutant in the copy: replace the rollback with `Ok(())`; the new test failed (new compact file stayed), then the copy was restored. Gap: unreadable old compact in gate-1.
- D3 (`--list` keeps both sizes when all compact sections fall back): read `compact_day` (`compact.rs:1106-1186`), `Day::text`/`uses_compact` and `list` (`load.rs:130-145`, `435-462`). `CompactDay.file` is true when `read_compact` parsed the file, also when `used.is_empty()`; `list` prints `N KB, compact M KB` when `compact_file`, and `M` is the size of `day.text(true)`. Ran `loop_navigator_load_list_keeps_both_sizes_when_all_sections_fall_back` (passed): changed quote warning, `2026-12-15 3 KB, compact 3 KB`, total 3 KB, normal load with warning, then ` loaded`. Mutant in the copy: return `file: false` when `used.is_empty()`; the new test failed with `2026-12-15 3 KB` and no compact size, then the copy was restored.
- D4 (propose sections for parts in no section): read `loop/roles/compact.md`; it has `Parts in no section stay whole. Propose sections for them: new talk, gaps and the parts of a `Left out:` section.` and the `Left out:` line rule. Read the assertions at `tests/cli.rs:89565-89566`; ran the role test (passed). In the copy, removing the `Propose sections...` sentence made `loop_navigator_compact_role_texts_name_the_rules` fail, then the file was restored.

### Role text review and documents

- Read `loop/roles/compact.md` against `.blt/docs/4fa74a6e23/role-text-review.md` and the navigator's changes: L12-14 view/From/To rule, L16-18 `Left out:` line, part 2 `## Talk` plain-words and think-aloud rules with no feeling words ("warmly", "lightly", "shared the day" are absent), L22-24 range/both-in/stay-whole rule, L33-36 `other project work: short`, L37-38 key words in `"..."`, L55 `Text:` rule, L57-60 quote pieces, L69/L71-75/L76-78/L83 talk steps, and part 3 sentences removed. `wc -l -w -c loop/roles/compact.md` gives `86 703 3778`, equal to the handoff and shorter than round 01 (`86 715 3782`).
- Ran `cargo test -q --test loop_prompts` (23 passed), which checks the updated `tests/snapshots/loop/navigate/compact/{expected,recipe}.json` and the role text output. Read `loop/roles/navigator.md` (`navigate compact`, draft notice, `load --full`), `loop/README.md`, `src/loop/help.rs`, `src/loop/text.rs` usage forms and the role text test; they agree.

### Mutants

Only new or changed tests of round 02 were used, in a copy in `/config/workspace/Billet/tmp/b296-r2-mut` (removed after). All three failed their test:

- D1/no compact read in `--full`: `read_talk(..., true)` in `load` failed `loop_navigator_load_full_reads_no_compact_file`.
- D2/rollback keeps old compact files: `put_back = Ok(())` failed `loop_navigator_compact_write_keeps_the_old_state_when_the_draft_stays`.
- D3/`--list` both sizes on full fallback: `file: false` on `used.is_empty()` failed `loop_navigator_load_list_keeps_both_sizes_when_all_sections_fall_back`.

Points without mutants: D4 and the role-text review changes are text; the snapshot and document edits are text or configuration. The role-text assertion was checked by changing the sentence in the copy (failed the role test, then restored).

## Not verified

- Native Windows and macOS runtime runs: only Linux tests ran here; the Windows cross-target clippy passed. The round-01 CRLF draft doubt remains (no CRLF probe this round).
- Rollback when restoring a readable old compact file itself fails (for example, the `talks/` directory becomes read-only between the write and the rollback): read at `compact.rs:1334-1351`; it prints `cannot put back the compact file`, but no probe or test ran this double failure.
- Two `navigate compact` commands for the same day at the same time: no lock exists on the draft, view, index or compact file; not probed.
- Case B of gate-2 with a compact file that parses but all sections fall back was read in the code (`compact` text is `None`, so `uses_compact` is false), not probed with a separate CLI run; the unparseable compact case was probed.
