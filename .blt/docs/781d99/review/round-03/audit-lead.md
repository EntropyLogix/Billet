# Audit: B32, round 03 (lead)

## Verdict

changes needed: lead-1 (P2), which the person decided to fix in B32 (they added the exception to contract item 2). All D1-D4 items of round 02 are done as the decision asked, and all four gates pass. lead-2 (P3) records a mistake of this audit.

## Code state

`Code:` line from crew: matches the handoff (HEAD `65e5ef0`, diff `2a40f5732b2d`, untracked `e69de29bb2d1`). `blt-crew status B32` after my mutant runs still says "matches the handoff". During the audit `.blt/open/1154ad.md` (another issue, not B32) changed in the shared tree at 16:33:30 CET; I did not change it, and it is not part of B32. I audited the working tree on `main`.

## Findings

### lead-1 (P2) The repair hint names the wrong place; following it does not fix the error

- Where: `src/store.rs:327` (`Linked::Unlisted` in `unusable_worktree`); test `linked_worktree_refusals_do_not_use_branch_registry` (`tests/cli.rs:545`).
- Problem: round 02 D1 asked for "run `git worktree repair` in the main checkout", taken from the pre-B32 text ("run ... there"). The round 02 lead did not check this with Git (it was under "Not verified"). Probes now show that `git worktree repair` without a path, run in the main checkout, does not fix this case; run in the linked worktree (where the agent gets the error), it does. So the hint that D1 put back, and that the test now protects, sends the agent to a place where the command does nothing. The pre-B32 text had the same wrong meaning, so a fix changes the meaning of the text; contract item 2 says the meaning stays. This is why it goes to the person.
- Reproduce (probes in `tmp/`, deleted after; `target/debug/blt` from this tree):
  1. Moved worktree: `git init main`, commit, `blt init --no-hooks`, commit, `git worktree add ../wt`, `mv wt wt-moved`. In `wt-moved`, `blt ready` prints "main checkout … does not list linked worktree …/wt-moved; run `git worktree repair` in the main checkout; …".
     - Case A: in `main`, `git worktree repair` exit 0, prints nothing; `blt ready` in `wt-moved` prints the same error; `git worktree list` still shows `…/wt … prunable`.
     - Case C: in `wt-moved`, `git worktree repair` prints "repair: gitdir incorrect: …/main/.git/worktrees/wt/gitdir"; then `blt ready` exit 0; `git worktree list` shows `…/wt-moved`.
     - Case D: in `main`, `git worktree repair ../wt-moved` also fixes it.
  2. Wrong `gitdir` file: `echo /nonexistent/.git > main/.git/worktrees/wt3/gitdir`. `blt ready` in `wt3` gives the same `Unlisted` error; `git -C ../main worktree repair` does not fix it; `git worktree repair` in `wt3` does (`blt ready` exit 0).
  3. Removed admin directory (`rm -rf main/.git/worktrees/wt2`) is not this case: blt reports "Git cannot resolve …" (`Linked::GitFailure`), and `git worktree repair` exits 128 everywhere.
- Expected: for the person. My recommendation: fix it in B32, because B32 already rewrites this text and its test. The hint says, in Basic English, to run `git worktree repair` in this linked worktree (the place of the error); the test checks that part of the text, and a test runs the hint (move a linked worktree, run `git worktree repair` there, then `blt ready` exits 0). The other choice is to keep the text as it is now and record the wrong hint as a new issue.

### lead-2 (P3) This audit ran its first mutant set in the shared tree

- Where: my first mutant command in this round.
- Problem: the copy step failed (`rsync` is not installed), and the command did not stop, so the ten mutants MD1 … MB were applied one at a time to `src/store.rs`, `src/commands.rs` and `src/instructions.rs` in the shared tree, each for one `cargo test` run (about 16:33:20-16:34:05 CET), and restored from a byte copy after each run. No `.bak` file is left (`find src -name '*.bak'` empty), and crew still says "matches the handoff". No other B32 auditor had started (`blt-crew status B32` lists only the lead). A session that worked in the same tree in that minute (B34 works on `main` here too) could have seen a mutated file. I ran the whole set again in a correct copy; the results below are from that copy.
- Reproduce: not needed; recorded so a person knows that test results from other sessions in that minute can be wrong.
- Expected: nothing for the developer.

## Verified claims

- Gates, run by me in the shared tree before any mutant: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --lib --test cli` lib 11 passed, cli 74 passed, exit 0; `cargo +1.89 test --locked` lib 11, cli 74, other targets 0, exit 0.
- Mutants ran in a copy at `tmp/b32mut` (files from `git ls-files --cached --others --exclude-standard`, `tmp/` left out), with its own target directory, one at a time, file restored after each; the copy and its target directory are deleted. Command: `cargo test --locked --lib --test cli`.
- D1 (round 02): `src/store.rs:327` reads "run `git worktree repair` in the main checkout;" (read). `tests/cli.rs:545-548` asserts it (read). MD1 (drop "in the main checkout") and MD1b ("in the linked worktree") killed by `linked_worktree_refusals_do_not_use_branch_registry`. The text is as D1 asked; that the place is wrong is lead-1.
- D2.1: `src/store.rs:773` "cannot recover pending .blt/.move: {e}; recovery needs a writable registry; inspect it with `blt check`" (read). MD2a (drop "recovery needs a writable registry; ") survives, as the person decided in round 02 (no new tests).
- D2.2: `src/store.rs:783` "… inspect it with `blt check`, then run a write command where .blt is writable" (read). MD2b ("then write") survives, same reason.
- D2.3: `src/commands.rs:1075` "start work on an open issue" (read); the general help layout is checked by `every_command_contract` (passes). MD3 survives, same reason.
- D2.4: `src/commands.rs:1315-1316` "assignee: your role or session name" and "author: your role or session name" (read). MD4a, MD4b survive, same reason.
- D2.5: `src/instructions.rs:26` "Each tool does the same as the `blt` command with its name." (read). MD5 (back to "Each tool has the same name as its command.") killed by `mcp_initialize_protocol`.
- D3.1: `tests/cli.rs:6727-6746` compares the whole `blt help list` page (read). MS killed by `every_command_contract`.
- D3.2: `tests/cli.rs:2627-2629` has the whole "- If you stop" bullet in the `assert_eq!` list (read). MB killed by `start_covers_workflow_rules_in_order`.
- D4: the handoff is in English, lists the four gates with results and the mutants for D1 and D3; crew says the fingerprint matches.
- Contract items still protected (copy, same command): MW (`add` always open) killed by `lifecycle_transition_matrix` and six other tests; MI (`--approved` help "create the issue as proposed") and MZ (`add` details "is approved") killed by `every_command_contract`; MX (MCP `add` "is approved") killed by `mcp_tools_list_dispatcher_consistency`; MWF (workflow block "is approved") killed by `start_covers_workflow_rules_in_order`; MY (README rule "is approved") killed by `start_covers_workflow_rules_in_order` and `init_keeps_antigravity_on_agents_without_a_hook`; MLINE (AGENTS.md line without "before you begin") killed by `agent_instruction_line_states_preserve_outside_bytes`, `init_installs_agent_integrations_idempotently`, `init_keeps_antigravity_on_agents_without_a_hook`.
- Round 01 decision items were all checked as done in round 02; the round 03 diff touches only the texts above, and the mutants for contract items 3 and 6 above are still killed.

## Not verified

- Whether the developer touched B34's files (`.blt/open/6433a1.md`, `.blt/docs/6433a1/`): they are changed in the same tree by the B34 work, and the tree does not show who changed them.
- The error paths of D2.1 and D2.2 were not run (they need a pending `.blt/.move` and a read-only registry); the texts were read in the code only.
