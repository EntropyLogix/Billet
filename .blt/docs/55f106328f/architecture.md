# Architecture: B298

## Goal

A project can have a second repository next to it. The person names it once,
on their own machine. Then the developer and the closer, started by
`blt-loop`, can write there, and all other roles know where to read. A cloned
repository cannot give itself this access.

## Decisions

Decided by the navigator for the person (`questions/01-architect.md`).

1. **Place.** Only the person's global loop file (the file from
   `config::loop_file_path`, for example `~/.config/blt/loop.json`). New
   top-level key `write`: an object from project root to a list of paths.

   ```json
   { "write": { "/home/adam/ZXLore": ["../z80asm", "~/src/other"] } }
   ```

   The key is the root text, as in the `navigator` entries
   (`LoopFile::navigator_entry`). A path is absolute, starts with `~/`, or is
   relative to the root. No key in the repository gives access:
   `.blt/loop.json` keeps only `supervisor` and `.blt/config.json` keeps only
   `loop.mode` and `loop.navigator`, so `write` there stays an unknown key.
   No approval list.
2. **Who gets write access.** Only `dev` and `closer`. Designer, architect,
   contract audit, auditors, lead, gate and navigator get no option for the
   extra directories. The header of every role names them, so that read roles
   know where to read. A read role that cannot read them says so in one line
   in its document; `blt-loop` does not widen its access.
3. **Refused paths.** Compare real paths (after links are resolved). Refused:
   a path that does not exist or is not a directory; `/` (on Windows a drive
   root); the home directory; each parent of the home directory; each parent
   of the project root; a directory whose name starts with `.` directly in
   the home directory, and all inside it (`~/.ssh`, `~/.config`, `~/.claude`).
4. **Git directory of a linked worktree.** When an extra directory is a
   linked worktree, its common Git directory
   (`git rev-parse --git-common-dir`, real path) must be inside one of the
   directories the role gets (root, code worktree, tmp, extra directories).
   If it is not, a warning names it and says to add it to `write`. Nothing is
   added for the person.
5. **Smallest change.** No new command to edit the setting: the person or the
   configurator edits the global file. No change for agents with no option
   other than one line.

## Approach

- **One resolver.** One function reads `write[root]` from the global loop
  file and gives either the list of real paths or the problems (refused
  entries with their reason), plus the Git directory warnings. Every user
  below calls it; no second copy of the rules.
- **Static check.** `loop_problems` checks the form only: `write` is an
  object, each value is a list of non-empty texts with no control
  characters. A bad form is a loop file problem, as other keys are today.
- **Refusal.** A refused entry (decision 3) stops every command that starts
  or prints a role for that project (role headers such as `blt-loop dev ID`,
  `session start`, `work`), with a `blt-loop:` message that names the entry
  and the reason, and `Next:` to fix `write` in the global file.
  `config --show` does not refuse: it shows the problem.
- **Agent options.** `agent_args` gets the extra directories only for `dev`
  and `closer` (the worker knows the role from `info`):
  - claude and agy: one more `--add-dir DIR` each;
  - codex: one more `--add-dir DIR` each for a new session, and the same
    paths in `sandbox_workspace_write.writable_roots` when resumed;
  - opencode, devin, pi: no option. `session start` prints one line, for
    example
    `Write dirs: opencode has no option for more directories; DIR is not given to it`.
- **Headers.** Every role header gets one line per directory after `Root:`:
  `Extra: DIR (write)` for dev and closer, `Extra: DIR (read)` for the
  others. The common role rules get one sentence for read roles (see the
  contract).
- **Show.** `config --show` prints `Write dirs: none (not set)` or
  `Write dirs: DIR, DIR (dev and closer)`, then each problem and Git warning
  on its own line. The preparation stop adds the same `Write dirs:` line and
  the Git warnings, so that the person sees the wider access before work.

## Affected code

- `src/loop/config.rs`: `loop_problems` (form of `write`), the resolver,
  `config --show`.
- `src/loop/session/worker.rs` and `src/loop/session/process.rs`
  (`agent_args`): extra directories for dev and closer.
- `src/loop/session.rs`: `session start` line for agents with no option,
  refusal.
- Role headers: `src/loop/review_role.rs`, `src/loop/contract_role.rs`,
  `src/loop/close.rs`, `src/loop/work.rs`; common rules in
  `loop/roles/common.md`.
- `src/loop/engine.rs`: preparation stop lines
  (`preparation_role_lines` or its callers).
- README (loop file keys) and help in `src/loop/help.rs`.
- Tests in `tests/cli.rs`.

## Steps

1. Form check in `loop_problems` and the resolver with refused paths and Git
   warnings; unit or CLI tests for each refused kind and for links.
2. Agent arguments for dev and closer; the line for agents with no option.
3. Role headers and the sentence for read roles; refusal of role starts.
4. `config --show` and the preparation stop.
5. README and help.

## Risks and open questions

- **Root key.** The key must match the root text that `blt-loop` uses for
  `navigator` entries; a different form (trailing `/`, link) finds nothing.
  Use the same root text as `navigator_entry`.
- **Home on Windows.** Home comes from `HOME`, else `USERPROFILE`. With no
  home, only the other rules apply.
- **Read roles.** Whether claude or agy can read outside its directories
  without an option depends on the agent; decision 2 accepts that they may
  not, and the role then says so.
- **Change during a run.** The resolver runs at each role start, so a change
  of the global file applies to the next role, not to a running one.
