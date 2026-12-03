# Design: B76

## Goal

The person sees, in one command and without an agent, which agent, model
and effort `work` gives each role, and what is wrong with the loop file.
The output is for people to read; its format is not a stable interface for
scripts.

## Decisions

The person took every recommendation (`questions/01-designer.md`).

- D1. Role rows use the form that `work` prints now (`print_roles` in
  `loop/bin/loop`): `  %-10s AGENT, MODEL, EFFORT`; an empty model or
  effort shows `default model` / `default effort`. Role names as in
  `work`: `designer`, `architect`, `dev`, `lead`, `audit-2`, `audit-3`...,
  `closer`, in this order.
- D2. Profiles in the order of the file.
- D3. `Invoke:` shows what `invoke` uses: `off (not set)` when the key is
  missing, and `off (the loop file is not valid)` when the file has
  problems.
- D4. No loop file, or a valid file without `"supervisor"`: no role rows;
  one line `Profile: none: work runs every role in the agent of its own
  session, with that agent's default model and effort`. The output is the
  same in a plain shell and in an agent.
- D5. A file with problems: no role rows; the line `Profile: none: work
  refuses the file until its problems are corrected`.
- D6. `Problems:` lists the problems of the loop file, as `work` names
  them. When the file has no such problems, it also lists the agent
  problems that `work` checks (agent not on PATH, no blt-loop skill), for
  every agent that a profile names. Problems of the loop section of
  `.blt/config.json` stay under `Loop mode:`, as now.
- D7. stdout, exit 0 in every state, also with problems.

## Views and states

Loading state: none; the command reads two local files.

### `blt-loop config --show`, two profiles, default `claude` (success)

```
Loop mode: checkout (.blt/config.json)
Loop file: /home/u/.config/blt/loop.json
Invoke: off (not set)
Profile claude (default)
  designer   claude, claude-opus-5-5, high
  architect  claude, claude-opus-5-5, high
  dev        claude, claude-sonnet-5-5, high
  lead       claude, claude-opus-5-5, high
  audit-2    claude, claude-opus-5-5, high
  closer     claude, claude-haiku-5-5, medium
Profile mixed
  designer   claude, claude-opus-5-5, high
  architect  codex, gpt-5, high
  dev        agy, gemini-3-pro, default effort
  lead       codex, gpt-5, high
  closer     claude, claude-haiku-5-5, medium
Problems: none
```

One profile: the same, with one `Profile NAME (default)` block.

### No loop file (empty)

```
Loop mode: not set in .blt/config.json, so blt-loop works as in checkout; blt-loop config sets it
Loop file: /home/u/.config/blt/loop.json (does not exist)
Invoke: off (not set)
Profile: none: work runs every role in the agent of its own session, with that agent's default model and effort
Problems: none
```

### Valid file without `"supervisor"`

As "No loop file", but the `Loop file:` line has no `(does not exist)`,
and `Invoke:` shows the value of the file when it is set.

### File with a problem (error)

```
Loop mode: checkout (.blt/config.json)
Loop file: /home/u/.config/blt/loop.json
Invoke: off (the loop file is not valid)
Profile: none: work refuses the file until its problems are corrected
Problems:
  - supervisor.profiles.claude: no "closer" key
```

### Valid file, agent problem

```
...
Profile mixed
  ...
Problems:
  - agent codex is not on PATH
```

### Loop section of `.blt/config.json` not valid

`Loop mode:` keeps today's form:

```
Loop mode: the loop section of .blt/config.json is not valid:
  - ...
```

### Header of `blt-loop config`

The `Loop file: ...` line of today becomes the same block as
`config --show`, from `Loop file:` to `Problems:`. The other lines stay.

```
Role:  configurator
Root:  /work/Billet (paths below are relative to it)
Loop mode: checkout (.blt/config.json)
Loop file: /home/u/.config/blt/loop.json
Invoke: off (not set)
Profile claude (default)
  designer   claude, claude-opus-5-5, high
  ...
Problems: none
Read:  .blt/config.json
       /home/u/.config/blt/loop.json
Write: ...
```

## Texts

- `Loop file: PATH` / `Loop file: PATH (does not exist)`
- `Invoke: VALUE` / `Invoke: off (not set)` /
  `Invoke: off (the loop file is not valid)`
- `Profile NAME (default)` / `Profile NAME`
- `Profile: none: work runs every role in the agent of its own session, with that agent's default model and effort`
- `Profile: none: work refuses the file until its problems are corrected`
- `Problems: none` / `Problems:` then one `  - TEXT` line for each problem,
  with the problem texts `work` uses now.
- Usage in `loop/bin/loop`:

  ```
    blt-loop config [--show]        configurator: the project's worktrees and
                                    the agent and model of each role;
                                    with --show, only print the settings
  ```

- Syntax in `loop/SKILL.md` (`description` and `argument-hint`):
  `config [--show]`.

## Interactions

- `blt-loop config --show`: prints, exits 0. Starts no role, claims
  nothing, writes no file.
- `blt-loop config`: as now, with the new header.
- Other arguments (`config X`, `config --show X`): refusal
  `usage: blt-loop config [--show]`, exit 2.

## Accessibility

Plain text, no colour, no box drawing. One fact on each line, with its
label first, so screen readers and `grep` work. Role names padded to one
column, as in `work`.

## Open questions

None.
