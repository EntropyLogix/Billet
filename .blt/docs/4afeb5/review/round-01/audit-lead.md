# Audit: B65, round 01 (lead)

## Verdict

changes needed (three P3 findings; no P1 or P2)

## Code state

`Code: matches the handoff (HEAD 94482ce... diff 3b4ce4dbf097 untracked
751b466a5cc0)` from `blt-loop audit B65` and again from `blt-loop status
B65` at the end of the audit. Read as `git diff` against `main` (94482ce)
in `/config/workspace/Billet-b65`, plus the new files
`loop/roles/invoke.md` and `loop/roles/invoke-off.md`.

## Findings

### lead-1 (P3) No test catches a failure read from the wrong round

- Where: `loop/bin/loop` `recorded_failure` (the `select(.role == $role
  and .round == $round)` filter); tests `loop_session_one_*`.
- Problem: decision 23 says the failure is the last line of
  `sessions.jsonl` with that role **and round**. A mutant that drops the
  round from the filter passes every `loop_` test. Then a failed `audit-2`
  of round 01 lets `session one ID audit --extra 2` in round 02 skip
  `audit-2.md already exists` for a report made by hand.
- Reproduce: in a copy of the worktree, change the filter to
  `select(.role == $role)` and run `cargo test --locked --test cli loop_`:
  all pass.
- Expected: a test in which `audit-2` failed in one round and `audit-2.md`
  of the next round exists without a failed session there; `session one
  ID audit --extra 2` is refused with `already exists`, and `--extra`
  without N does not take 2.

### lead-2 (P3) No test that a failed start ends the one-role run

- Where: `loop/bin/loop` `session_one`, `(session_launch) || { set_value
  "$RUN_FILE" state ended; exit 2; }`; decision 22, last sentence.
- Problem: a mutant that removes the `state ended` part passes all
  `loop_session_one*` tests. The behavior is right today (probe below),
  but nothing keeps it.
- Reproduce: mutant `(session_launch) || {...}` → `session_launch`; run
  `cargo test --locked --test cli loop_session_one`: passes.
- Expected: a test where the start fails after the run is made (for
  example `questions` in the issue's documents is a file), with exit 2,
  run `state=ended`, and a next `session one` that starts.

### lead-3 (P3) Text for agents is not as short and clear as AGENTS.md asks

AGENTS.md: text that agents read is in Basic English, with as few tokens as
possible, clear, one meaning. Read in the new and changed files:

- `loop/roles/invoke-off.md:10-11` "To let an agent start a role when they
  ask in words, the person sets ..." — "they" comes before "the person";
  the reader must guess who "they" is. Expected: the person is named
  first; one meaning.
- `loop/roles/invoke.md:4-6` "The `Invoke:` line above says where it runs
  when the words do not" — the end of the sentence is missing ("do not
  say where"). Expected: a full sentence.
- `loop/roles/invoke.md:32-33` "It blocks for up to about 9 minutes. For
  `running`, run it again." — "blocks" is not Basic English, and "For
  `running`" is a part of a sentence. Expected: plain words ("waits"), and
  a full condition ("If it prints `running`, ...").
- `loop/roles/config.md:70-72` step 4 "Profile: ask its name, ..." still
  tells the configurator to make a profile every time, though
  `"supervisor"` is now optional (a file with only `"invoke"` is valid).
  Expected: the step says a profile is made only when the person wants
  one.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b65`:
`cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets
-- -D warnings` exit 0; `cargo test --locked` exit 0 (lib 11, cli 184).

Tests read (diff of `tests/cli.rs`); every Done-when point has an
assertion:

- `invoke` lines for no file, no key, `off`, `here`, `session`, problems
  (exact text with `Next:`), `here` with `codex` not on PATH, `invoke x`
  exit 2: `loop_invoke_prints_the_value_and_its_rules`.
- `config` `Loop file:` lines (only `"invoke"`, `{}`, both keys, old test
  changed to `invoke: off (not set)`), unknown value from `config` and
  `work`, `work` with only `"invoke"` as without the file, `--profile`
  refusal, own-agent refusal naming the file:
  `loop_file_with_invoke_and_without_supervisor`.
- `session one`: the `off` refusals (no file, no key, `"off"`), start with
  `sonnet`/`medium` of the default profile, run file `kind=one`, `limit=1`,
  `base=0`, question and answer, run `running` with a pending question and
  `ended` after, 2 agent calls only, second `01-dev` after the end,
  `02-dev.md` question file, failed `audit-2` restarted with `--extra` and
  `--extra 2` and the report kept, `already exists` after a success,
  `--extra` → 3 refused, `--extra 5` refused, snapshots unchanged after
  refusals, `--extra` on a claimed issue refused with the `session start`
  text, refusals of `session one`, `work`, `session start` during the run
  with `Next:`, `session stop` lines of both kinds, `work` not refused
  after: `loop_session_one_runs_one_role`.
- File problems, agent problems, own agent without `"supervisor"` (`Next:
  install what is missing, then ask for the role again`), `session x`
  refusal: `loop_session_one_checks_the_loop_file_and_the_agents`.
- Usage heading, internal form list, guards, nested optional spellings:
  `loop_shows_people_only_the_usage_forms`. Only the two tests the contract
  names changed among existing tests (hunks at the old lines 12307 and
  13368).

Mutants (copy of the worktree in a temporary directory, test binary
rebuilt there; a first series ran against the worktree's script by
mistake and was repeated after a sanity mutant `exit 7` was caught):

| Point | Mutant | Result |
| --- | --- | --- |
| Decision 22: checks before the run | `new_run one 1` before the running-run check | caught |
| Decision 23: failure read | `recorded_failure` always false | caught |
| Decision 23: exit `0` is no failure | `0` dropped from the case | caught |
| Decision 23: last line | `head -n 1` for `tail -n 1` | caught |
| Decision 23: round | round dropped from the filter | **survived** (lead-1) |
| Run ends after wait | `session_report` end line removed | caught |
| Pending question keeps the run | end set before the question check | caught |
| `work` refusal during one-role run | removed | caught |
| `need_run` refusal of `kind=one` | removed | caught |
| Decision 12: question numbers | `question_file_taken` always false | caught |
| `--extra` without N after failure | failure ignored in `free_auditor` | caught |
| Gate `here` | only `session` passes | caught |
| Decision 22: failed start ends run | `state ended` removed | **survived** (lead-2) |
| Unknown `invoke` value | check removed from `LOOP_FILTER` | caught |
| Rule file by value | `here` treated as off | caught |
| `--extra N` on issue not in review | refusal skipped when N given | caught (by `session start` tests; shared `role_checks`) |
| `session stop` line of `kind=one` | old line | caught |
| Own-agent refusal names the file | old text | caught |
| Default profile in `session one` | other profile | caught |

Probes (temporary directory):

- `invoke` with `{"invoke": null}`, `{"invoke": "here", "supervisor": 3}`,
  `[1]`, text that is not JSON: `Invoke: off (the loop file FILE is not
  valid:)`, the problem, `Next: the person runs blt-loop config`, rules of
  `off`, exit 0. `{"invoke":"session"}`: `Invoke: session (loop file
  FILE)` and `# Invoke: here or session`.
- `invoke` with no `jq` on PATH: `blt-loop: jq is required but not
  installed`, exit 2 (handoff said not tested; confirmed).
- `blt-loop session`: `blt-loop: usage: blt-loop session
  start|one|wait|answer|stop|probe ...`, exit 2 (handoff said not tested;
  confirmed).
- `blt-loop flow` has the new line on roles from words.
- Failed start (a file at `questions`): exit 2, run `state=ended`, next
  `session one ID designer` starts (behavior of lead-2 is right today).

Text read: `SKILL.md` (sentence of decision 15, no "Never start a role (",
exceptions, description), `roles/invoke-off.md`, `roles/invoke.md` (every
rule of the contract is there), `roles/supervised.md` first line,
`roles/config.md`, `loop/README.md` (line in `## The loop`, loop file part,
internal forms, "Role sessions", section "Roles from words" with an example
per value, Install paragraph, Layout), `README.md` link.

Handoff "Disputed":
- `{{LOOP}} work ID` in `roles/invoke.md`: the rendered output of
  `blt-loop invoke` has the exact sentence (test asserts it on the output).
  Accepted.
- `dev` preparation before the `audit-N.md` template in `session start`:
  the two never happen in one call (`key` is `dev` or `audit-N`). Accepted.

## Not verified

- Whether an agent reads a request in words as the person meant it: needs
  a real agent session with each value.
- Windows path of the loop file in the `Invoke:` line: needs Windows.
