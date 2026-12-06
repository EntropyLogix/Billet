# Audit: B99, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B99 --extra 2` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 18008e6a22a2 untracked e69de29bb2d1)`. I read the worktree `/config/workspace/Billet-b99` as `git diff main` (14 files, no new files). I changed nothing in it; `git diff --stat` was the same at the end.

## Findings

### 2-1 (P3) A line break in the `--if-version` value adds lines to the refusal

- Where: `src/text.rs:55` (`TextKind::Version` refuses only the empty value); `src/commands.rs:2770` (the value goes into the message as given).
- Problem: the refusal must be the three lines of design state 4 ("Each refusal line says one thing"), and the last line must be `Next: blt show ID`. A value with a line break makes a refusal with other lines, and one of them can be a false `Next:` line. Other one-line options (for example a note, a label) refuse control characters and line breaks.
- Reproduce (probe, test registry in `tmp/`): `blt update B1 --title y --if-version $'abc\nNext: blt close B1'` gives exit 1 and on stderr:
  `blt: B1 is not at version abc`
  `Next: blt close B1; it changed at 2026-12-06 00:46:30 UTC. Nothing was written.`
  `Read it again, make your change on the new text, then update with the new version.`
  `Next: blt show B1`
- Expected: the refusal is always the three lines of state 4 or 4b with one `Next:` line. For example, a value with a control character or a line break is a usage error (exit 2, nothing written), like the empty value. The contract names only the empty value, so the lead decides if the contract gets this case.

### 2-2 (P3) No test for a refused `--release` update

- Where: `tests/cli.rs:21154` (`update_with_the_current_version_writes`), `tests/cli.rs:21219` (`update_with_an_old_version_is_refused`), `tests/cli.rs:21289` (`if_version_errors_come_in_the_set_order`).
- Problem: the contract says the check covers `--release` too. The tests use `--release` with a wrong V only on an open issue (the `is not closed` error comes first) and with the right V on a closed issue. No test gives a wrong V with `--release` on a closed issue. Mutant M9 (no check when `--release` is given) passed all version tests.
- Reproduce: in a copy, change `src/commands.rs` `if let Some(wanted) = opt(&p, "if_version")` to `... opt(&p, "if_version").filter(|_| opt(&p, "release").is_none())`; `cargo test --test cli -- version refusal mcp_cli_parity`: 14 passed, 0 failed. The product code is right today (probe: `blt update B2 --release 1.0 --if-version 00` on a closed issue gives the refusal, exit 1; the same with the same release after the write, a no-op, is refused too).
- Expected: a test with a closed issue, `--release` and a wrong V (a new release and the current release): refused with the exact stderr, exit 1, the tree byte for byte the same.

### 2-3 (P3) The contract puts the invalid `--number` text after the version check; the code of today checks it before the lookup

- Owner: architect (the contract point "Order of errors" and `architecture.md`, Decisions, "Order of errors").
- Where: contract, "Order of errors": "then the version check, then invalid `-p` text, invalid `--number` text and `number ... is already used`, as today". Code: `src/text.rs:45` (`TextKind::Number`, in `main` too) refuses the text when the arguments are parsed.
- Problem: the two parts of the contract point do not agree. "As today", an invalid `--number` text is a usage error before the lookup, so it comes before the version check and before an unknown ID. The developer kept the order of today and said so under "Disputed"; the test asserts it (`tests/cli.rs:21338`).
- Reproduce: `blt update B999 --number x1 --if-version 00` gives `blt: invalid issue number "x1"` and the usage lines, exit 2 (not `issue B999 not found`, not the version refusal).
- Expected: the contract and `architecture.md` say that an invalid `--number` text is a usage error before the lookup, as today; no code change. Or the lead decides another order and the code follows.

## Verified claims

Gates (commands run in the worktree):
- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: no output.
- `cargo test -q`: 13 unit tests, 231 in `tests/cli.rs`, all pass.

Contract points:
- V is FNV-1a 64, 16 lowercase hex digits, of the file bytes. Code read: `src/store.rs` `version_of` (offset `cbf29ce484222325`, prime `100000001b3`, xor then multiply). Probe: a Python FNV-1a 64 of my own gives `cbf29ce484222325`, `af63dc4c8601ec8c`, `85944171f73967e8` for `""`, `a`, `foobar` (the test vectors), and the same value as `show --json` for an issue file read from disk. `Loaded.text` is the file bytes as UTF-8, not changed (`src/store.rs` `read_issue_file`: CRLF refused, `String::from_utf8(bytes)`). Mutants M2 (FNV-1 order: multiply then xor), M3 (text `show` hashes the body), M5 (JSON hashes the body): caught.
- `Version:` line: code read (`cmd_show`, right after the issue text, before `Blocks:`, `Ready:`, the redirect line, `Documents:`). Probe with `BLT_DIR` from another directory: `Version:`, `Ready:`, `Registry: ... (from BLT_DIR)`, `Documents:`. Test `show_gives_the_version_for_every_status` checks the line after it (`Blocks:` or `Ready:`), open and closed, and JSON `"updated_at":...,"version":"V",`. No mutant (line order is text; the test reads the next line).
- Any change gives a new V; `show` twice the same: test `every_change_of_the_file_changes_the_version` (note, `-p`, claim, dep, defer, unclaim, one byte by hand). No mutant: the value is a hash of the whole file; M2, M3, M5 cover the hash.
- Write with the current V: `updated ID`, exit 0, all fields, no-op: test `update_with_the_current_version_writes`. Mutants M7 (check only with `--body`), M11 (no check with `-p`), M12 (no check with `--title`), M6 (no check with `--number`): caught. M9 (no check with `--release`): not caught (2-2).
- Refusal text, exit 1, tree byte for byte the same, handle for a number and a key, value as given: test `update_with_an_old_version_is_refused` (`assert_eq!` on all stderr, `tree_bytes`). Mutant M1 (no check): caught. Mutant M4 (never a time): caught.
- `updated_at: null` form: test `refusal_without_a_time_of_change`. Probe: `updated_at: "2026-12-06"` (a date, not a time) gives the 4b form. `updated_at: "garbage"` makes the file unusable before the check (`issue B1 not found`, the behavior of today).
- Without `--if-version` no check: test `update_without_if_version_has_no_check`; code read (the check is inside `if let Some(wanted)`).
- Order of errors: test `if_version_errors_come_in_the_set_order`. Mutants M8 (version check before the `--release` check) and M10 (`-p` text checked before the version): caught. The `--number` text order: see 2-3. Probe: `--if-version` with no value gives the parser error `missing value for --if-version`, exit 2.
- Under the write lock, on the text of the same `load`: code read (`cmd_update`: `registry(cwd)` = `store::lock`, then `load`, then `version_of(&l.text)`, then `write_issue(&l, ...)`). Probe: 20 rounds of 4 parallel `update --body ... --if-version V` with the same V: exactly 1 success in each round (20 of 80).
- MCP: `tools/list` gives `"if_version": {"type": "string"}` for `update` (probe). Tests `mcp_update_checks_the_version` (error text without `blt: `, nothing written; right V writes) and the parity case pass. Completion: `blt __complete 2 update B1 --if` gives `--if-version` (probe).
- Help: `blt help update` output is the design text, word for word (probe). README line ends with `[--if-version V]`; README and SPEC rule text read in the diff (SPEC: `show` point, `update` point, "Read JSON" `version`, Agent Instructions Line).
- Workflow line (`src/instructions.rs`) is the design text word for word (diff read); test `start_covers_workflow_rules_in_order` quotes it.
- Roles: designer, architect, dev, lead say `{{BLT}} update {{ID}} --body - --if-version V` and the role sentence once (diff read; test `help_and_texts_name_if_version`). `loop/README.md` line changed. `loop/bin/loop` `Write:` line has ` --if-version V)` (diff; test in `loop_linked_worktree`). `grep -rn "body -" src loop README.md SPEC.md AGENTS.md`: the only other hits are about stdin (`SPEC.md:282`, `README.md:395`). The lists of allowed commands (`designer.md:40`, `architect.md:37`) say only `{{BLT}} update` (description); no change needed.
- Disputed test changes: the example limit 1..=3 (the design has three examples) and the role word limits 400 and 310 (the role sentence of the contract adds about 50 words) follow from the contract text. I agree with them.
- Basic English: I read the new texts (refusal, help line, workflow line, role sentence, README and SPEC lines). Short sentences, one word for one thing ("version"); I found no problem.

## Not verified

- The lock with a hand edit or a Git merge at the same time as an update: an editor does not take the registry lock. The check would see the edit only if it is on disk before the `load`. A race test with a writer outside `blt` would confirm it; the contract asks only for the lock that `blt` writers take.
- MCP clients other than the test harness and my `tools/list` probe.
