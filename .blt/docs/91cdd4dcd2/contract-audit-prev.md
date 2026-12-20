# Contract audit: B226

## Verdict

changes needed (P1: 0, P2: 3, P3: 3)

## Findings

### CA1 (P2) Per-issue `rounds` and `sessions` have no place in the design

- Where: contract point 8 and D7; architecture "Approach", "Steps", "Affected code".
- Problem: Today `rounds`, `sessions` and `parallel` are run-wide settings, set once in `cruise.rs` (`settings` keys `rounds`, `sessions`, read with `engine::setting_value`). Point 8 says each issue takes `rounds` and `sessions` from its own profile, and point 10 says a change keeps the round limit but changes `sessions`. The architecture says the issue state keeps only "profile name, role and names". It names no place for a per-issue round limit or session limit. It also does not say how the limit that is read at the check of "rounds" (`engine.rs`, `session.rs:335,343`) takes the issue's value. The meaning of `sessions` for an issue (a cap on the sessions of the issue, or of the run) is also not written.
- Reproduce: Start a run with profile `p1` (rounds 5). Add B2 with `--profile p2` (rounds 2). The contract does not say where the limit 2 is stored or how a restart keeps it. Then `--profile p3` for B2: "round limit does not change" cannot be checked without that place.
- Expected: The contract (or architecture) says where the per-issue limits are stored, what `sessions` limits for one issue, and that the stored round limit survives a restart and is not changed by `--profile`. Add a step for it.

### CA2 (P2) "Agent entry" in the usage-limit rule has no identity

- Where: contract point 11 ("An agent entry that hit a usage limit … is skipped also after the change"); architecture D11.
- Problem: Today the mark is `used-ROLE-ROUND-INDEX` (index in the list, `driver.rs:1836`), and the session `info` keeps `entry` as an index. D11 says marks follow "the agent", but the key is not defined: name, or (agent, model, effort), or agent kind only. Two names can have the same agent and model with different effort, and a name can be written as a full entry in another profile. The result for "a limit of the old session never marks another entry" depends on this.
- Reproduce: `agy` and `agy-low` have the same agent and model, different effort. The old dev session on `agy` hits a limit after a change to `dev=agy-low,sonnet`. Skip `agy-low` or not? The contract does not say.
- Expected: Say what identifies an entry for marks (suggest: agent, model and effort together) and that `info` keeps this identity, not the index. Put it in a test case of "Done when".

### CA3 (P2) Order of the check and the start of a role in a change is not testable as written

- Where: contract point 11, third bullet of point 12, "Done when" ("a change while the engine prepares a start").
- Problem: "Changed: … applies from the next role; running: dev (pi)" and "applies after the answer to the stop" can both be true: point 11 says a session that waits for the answer to its question goes on, so a role "runs" and the issue also "stops". The contract does not say which line wins when a stop exists and a session still runs, or when a stop waits and no session runs. Also, the "prepare a start" window has no visible line: the command must print one of the three lines, but at that moment no session exists yet.
- Reproduce: B1 has a dev session that waits for an answer (a question stop). `cruise B1 --role dev=pi`. Which line prints?
- Expected: A short rule with an order, for example: stop first, else running sessions, else plain. Say the line for the prepare window (suggest: the plain line).

### CA4 (P3) Error path for names in lists is not given

- Where: point 4.
- Problem: The example path is `supervisor.profiles.P.dev`. For a name inside a list (`dev[1]`) or in `audit.extra[0]` the path form is not written, and a test cannot check one text.
- Expected: Give the index form, as in `agent[{i}]` of `entry_one` (`config.rs`).

### CA5 (P3) `--role` and `--profile` for `cruise stop` and the usage line

- Where: points 6, 17; `cruise.rs:12` USAGE.
- Problem: `navigate cruise stop ID...` shares the parser. The contract does not say that `--role`/`--profile` with `stop` is refused, nor the new usage text.
- Expected: Say that `stop` refuses these options, and give the usage text, or say that tests check it.

### CA6 (P3) `--profile` with the default profile and `--role` in a change

- Where: point 10, point 15.
- Problem: With `--profile DEFAULT --role dev=agy`, row text is `; dev=agy` (profile is default so no `profile` part). Not stated. Also an ID that is in the run with a choice and gets `--profile DEFAULT` with no `--role` loses its choice; the line printed (point 12) is not stated for this case (no change to the running role, but a choice is removed).
- Expected: One sentence each for the row text and the line.

## Sources

- `cd /config/workspace/Billet && blt show B226`; `.blt/docs/91cdd4dcd2/architecture.md`; `questions/01-architect.md` (answers 1A, 2A, 3A match D4, D6, D2).
- `src/loop/config.rs` (`entry_one`, `supervisor`, lines 195-260, 375-420): profile names have no rule; `agents` key is rejected today as unknown (`supervisor: unknown key`).
- `src/loop/cruise.rs` (lines 12-90, 425-450, 519-640): options, run settings.
- `src/loop/engine/driver.rs` (lines 685-700, 1830-1840): usage marks by index.
- `src/loop/work.rs` (lines 217-241, 388): `work` options and text for a run that exists.
- `rg` over `src/loop` for `rounds`/`sessions` settings.

## Not verified

- The engine lock order and the "launch window" in `start_named_role`; the audit did not read the full driver.
- `receive/audit.rs` and `session one` paths.
- No test or gate was run; this is a contract audit.
