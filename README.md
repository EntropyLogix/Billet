# Billet

Billet (command `blt`) is a file-based issue tracker and project memory for
people and coding agents. Issues are plain Markdown files with YAML frontmatter
under `.blt/`; there is no database, service, or mandatory Git integration.
Each checkout sees its own files. People can read the records without the CLI;
`blt` adds a shared workflow for dependencies, claims, and review.

A typical flow is:

```sh
id=$(blt add "Fix flaky test" --body "details here")
blt claim "$id" --by agent-1
blt review "$id" --summary "approach: quarantine the test"
blt close "$id" --reason "verified fixed" --summary "quarantined"
```

Billet keeps issues and project memory in your repository, so the workflow stays
with the code instead of requiring a hosted tracker.

See [the v1 specification](SPEC.md) for the workflow and file format. Billet
lives at [EntropyLogix/Billet](https://github.com/EntropyLogix/Billet).

## Install

Billet runs natively on macOS, Linux, and Windows.

Billet is `blt` and [blt-loop](#blt-loop), its review loop for coding agents.

With the shell installer, on macOS or Linux (also WSL): it installs `blt` and
blt-loop. blt-loop needs `git`. The receive command also needs
`gh`, logged in. Add `--no-loop` after `sh -s --` to install only `blt`.
Add `--alias NAME` after `sh -s --` to install the skill also under a short
alias, for example `bl`.

```sh
curl -fsSL https://raw.githubusercontent.com/EntropyLogix/Billet/main/install.sh | sh
```

With Homebrew, on macOS or Linux: it installs `blt` and puts the blt-loop files
in place. Then run the `Next:` command that `brew` prints (run it again after
`brew upgrade blt`):

```sh
brew install entropylogix/tap/blt
sh "$(brew --prefix)/share/blt/loop/install.sh"
```

Add `--alias NAME` to `loop/install.sh` to install a short alias skill.

With PowerShell, on Windows: it installs `blt.exe`, `blt-loop.exe`, and the
blt-loop skill for all agents. Windows needs no Git Bash. By default they go in
`%LOCALAPPDATA%\Programs\blt`. Add `-NoLoop` to skip blt-loop, or `-Alias NAME`
to install a short alias skill.

```powershell
irm https://raw.githubusercontent.com/EntropyLogix/Billet/main/install.ps1 | iex
```

With Cargo, on any platform: it installs `blt` and `blt-loop`. To install the
[agent skill](#blt-loop), run `loop/install.sh`.

```sh
cargo install --locked blt
```

To build from source, see [Installation details](#installation-details); to
set up tab completion, see [Shell completion](#shell-completion).

## Quick start

From a project directory, initialize Billet, then take one issue through the
normal lifecycle:

```sh
cd myproject
blt init
blt start
id=$(blt add "Fix flaky test" -p 1 --body "details here")
blt ready
blt show "$id"
blt claim "$id" --by agent-1
blt review "$id" --summary "approach: quarantine the test"
blt close "$id" --reason "verified fixed" --summary "quarantined"
```

## Everyday workflow

An issue moves through five statuses:

| Status | Meaning | Next step |
| --- | --- | --- |
| `proposed` | an idea that is not clear yet; not work | `approve` → `open`; `close` rejects it |
| `open` | work that a person wants; it can be implemented | `claim` → `claimed`; `revise` → `proposed` |
| `claimed` | one agent or person is working on it | `review` → `review`; `unclaim` → `open` |
| `review` | the work is handed over for review | `rework` → `claimed` (same assignee); `close` → `closed` |
| `closed` | done or rejected; the file moves to `.blt/closed/` | `reopen` → `open` |

A person may close an issue from any active status, with or without a review.
`blt add` creates an `open` issue. `blt add --proposed` creates a proposal,
for an idea that is not clear yet. An agent adds work that it found itself
with `--proposed`, and leaves a `blt note` on the issue where it found the
work. `blt revise` returns an `open` issue to `proposed` when its idea is not
clear yet. Approving, revising, returning for rework, and closing issues are
human decisions unless a person explicitly instructs an agent for that issue.

Billet also keeps project memory: `blt remember TOPIC TEXT` records a durable
project fact, `blt forget TOPIC` removes one, and `blt recall [TOPIC]` reads
one fact or, without a topic, prints all facts in `memory.md` order (or
`No project facts.` when memory is empty). `blt start` includes the
full memory after the workflow. If memory cannot be read, `start` keeps working
and tells you to run `blt check`. `blt check` warns when `memory.md` is
larger than 2048 bytes.

## Reference

The sections below cover commands, file formats, integrations, and other
reference material.

### Installation details

`brew upgrade blt` installs later releases. The shell installer downloads the
latest release for the platform, checks it against the release's `SHA256SUMS`,
and installs `blt` into `~/.local/bin`. Then it copies the archive's `loop/` to
`~/.local/share/blt/loop/` and runs its `install.sh`, which installs the
blt-loop skill for all agents and the `blt-loop` command next to `blt`. If that
fails without `--alias`, `blt` stays, and the last line is
`Next: ~/.local/share/blt/loop/install.sh`. With `--alias`, a failure keeps the
earlier install, prints the same `Next:` line, and exits nonzero. A release
without `loop/` prints `blt X.Y.Z has no blt-loop`. Pass `--version X.Y.Z` or
`--dir DIR` after `sh -s --` to choose another release or directory,
`--alias NAME` to install a short alias skill next to blt-loop, and `--no-loop`
to skip blt-loop. It refuses an alias name that is a built-in command of an
agent, the name of another installed skill, or not a valid skill name. It
installs nothing when the checksum does not match.

On Windows, the installer accepts `-Version X.Y.Z` or `-Dir C:\Tools\blt` to
select a release or install directory, and `-Alias NAME` to install a short
alias skill. It verifies `SHA256SUMS` before it writes `blt.exe` and
`blt-loop.exe` and adds the directory to the user `PATH` when needed. The
`blt-<version>-<target>.zip` archive contains `blt.exe`, `LICENSE`,
`licenses/`, and `loop/`. The installer puts `loop/bin/loop.exe` in the
blt-loop skill for all agents, in the same places as `loop/install.sh`, and
puts `blt-loop.exe` next to `blt.exe`. It needs no Git Bash. `-NoLoop` skips
`blt-loop.exe` and the skill.

With Cargo and Rust 1.89 or newer, each of these commands installs `blt` and
`blt-loop`:

```sh
cargo install --locked blt         # from crates.io
cargo install --locked --git https://github.com/EntropyLogix/Billet --tag v1.5.7
cargo install --path . --locked    # from a checkout
```

To install the agent skill from a checkout, run `loop/install.sh`. It uses a
`blt-loop` built from the checkout, next to `blt` on `PATH`. Both programs
must match the checkout's version. It ignores a `blt-loop` not built from the
checkout, even with the same version. If it finds none, it refuses, names the
file it found, and prints a `Next:` line. If they are missing or differ, run
`cargo install --path . --locked` first.
Add `--alias NAME` to install a second small skill with that name next to
`blt-loop` for each agent. A call of the alias calls `/blt-loop` with the same
arguments and reads `../blt-loop/SKILL.md`. It has the same `allowed-tools` as
`blt-loop`. A new install or update rewrites the alias; `--remove-alias`
removes it, and `--uninstall` removes it with the blt-loop skill. The
installer refuses an alias name that is a built-in command of an agent, the
name of another installed skill, or not valid for a skill, and the refusal
ends with a `Next:` line. The name check is best effort; the person who picks
the alias owns any conflict it cannot see. Without `--alias`, no alias skill
is installed.

Installing while a run of `blt-loop work ID` or `blt-loop navigate cruise` goes on:
each role the engine starts uses the program at the path where the engine
started, after a check of its version. With the same version, the run goes on.
With another version (or no program, or no version line), the engine starts no
role, makes a `failed` stop with a `Reason:` line and ends; the run is not
ended. Run `blt-loop answer ID ANSWER --reason TEXT` with `again` (or `blt-loop work ID`,
or a navigator command) to start a new engine with the new program. Roles that already run
end as usual, and the new engine takes their results. macOS behaves as Linux.
On Windows a running program cannot be replaced, so the install fails while an
engine runs; stop the run first.

Every release on GitHub carries `blt` for macOS (arm64 and x86_64), Linux
(x86_64 and arm64, statically linked), and Windows (x86_64 and arm64) with a
`SHA256SUMS` file. Pushing a `v*`
tag runs `.github/workflows/release.yml`: it checks that the tag matches the
package version, runs the tests, builds the six archives (four Unix and two Windows), publishes the
release, and updates the Homebrew formula when the `TAP_TOKEN` secret is set;
without it, `packaging/homebrew/formula.sh VERSION SHA256SUMS` prints the
formula to commit by hand.

The `blt` binary needs no other checkout at runtime. Its only direct third-party
dependency is pinned `serde_json`, used for editing agent configuration during
`init` and for JSON-RPC messages in `blt mcp`. License texts for the resolved
runtime crates live in `licenses/`.

### Shell completion

`blt completion bash|zsh|fish|powershell` prints a completion script for that
shell. It completes command names, the options of each command, the
`--status` values, and issue IDs wherever an argument takes an ID; the IDs
come from the registry of the project you are in when you press Tab.

`install.sh` installs the bash script to
`~/.local/share/bash-completion/completions/blt` and the fish script to
`~/.config/fish/completions/blt.fish`. Bash (with the bash-completion package)
and fish load these files without any configuration. The installers never
edit `.bashrc`, `.zshrc`, or the PowerShell profile. After Homebrew or
`cargo install`, write the files yourself with
`blt completion bash > ~/.local/share/bash-completion/completions/blt` and
`blt completion fish > ~/.config/fish/completions/blt.fish`. To enable
completion in the current shell only:

```sh
eval "$(blt completion bash)"    # bash
blt completion fish | source      # fish
```

For zsh, add this line to `~/.zshrc`:

```zsh
source <(blt completion zsh)
```

For PowerShell, add this line to the profile file named by `$PROFILE`:

```powershell
blt completion powershell | Out-String | Invoke-Expression
```

### Registry location

`blt` finds its registry by walking up from the current directory. To name
it explicitly, for a script, a cron job, an MCP client started outside the
project, or code that is not below the registry, set `BLT_DIR` to the
registry's `.blt` directory itself, not the directory that holds it:

```sh
BLT_DIR=/path/to/project/.blt blt ready
```

When `BLT_DIR` is set and not empty, every `blt` command except `init`,
including MCP commands, uses that registry. A relative value is resolved
against the current directory. The precedence is `BLT_DIR`, then the
linked-worktree redirection below, then the upward search. A value that does
not name an existing, valid `.blt` directory is refused with a message naming
`BLT_DIR` and its value; `blt` never falls back to the search. A `..` after
a symbolic link is resolved as the operating system resolves it, against the
link's target. `show`, `check`, and `start` print
`Registry: PATH (from BLT_DIR)`, so a value inherited from a shell profile is
visible, and `check --json` always names the absolute path of the registry it
read. `blt init` ignores `BLT_DIR`, initializes the current directory only,
and warns that the variable is ignored. An unset or empty `BLT_DIR` changes
nothing. `blt-loop` asks `blt` for the registry, so it follows `BLT_DIR` in
the same way: its `Root:` and the loop documents are in the named registry.

### Linked worktrees

A linked Git worktree has no registry of its own. When a `.git` file identifies
a linked worktree, every `blt` command except `init`, including MCP commands,
uses the main checkout's registry at the same path relative to the repository
root. The branch's `.blt` is never read or written. `show`, `check`, and
`start` identify the registry they read, and `show` reports document paths in
the main checkout. Discovery asks Git through `git rev-parse` and
`git worktree list --porcelain` and ignores inherited `GIT_*` environment
variables. It needs Git 2.7 or newer.

A checkout is a linked worktree when Git reports a Git directory that differs
from its common directory. A checkout made with `git init --separate-git-dir`
and a submodule checkout are not linked worktrees: they keep the plain upward
`.blt` discovery and `blt init` works there. A plain checkout with a `.git`
directory does not run Git at all, so it stays usable without a Git
executable.

Discovery refuses a linked worktree of a bare repository, a linked worktree
whose main checkout Git does not list as a checkout (as for a linked worktree
of a `--separate-git-dir` checkout), and a linked worktree moved without
`git worktree repair`. Each refusal names the bare repository, the listed main
worktree, or the main checkout, and never falls back to the branch's registry.
A linked worktree whose main checkout has no registry is refused and names
that checkout. A `.git` file that Git cannot resolve, including when Git is
missing, is refused with the `.git` file and Git's error. `blt init` refuses
in all of these cases before changing files, and in a usable linked worktree
prints `Next: cd MAIN && blt init`. The rooted commands printed by blt-loop run
from the main checkout and therefore use this same registry. `blt-loop` asks
`blt` for the registry when it needs it and has no lookup of its own.
`BLT_DIR` takes precedence over this redirection and is the way to use a
registry from a linked worktree whose main checkout cannot be located.

### Issue numbers

People and agents refer to an issue by its handle: the project prefix and a
number, `B1`, `B2`, … in order of creation.
The prefix is set once with `blt init --prefix AN-` (default `B`) and lives in
`.blt/config.json`; changing it there changes every handle at once. Commands
also take the bare number (`blt show 12`) and ignore case (`b12`).

`.blt/config.json` may also hold a `loop` object with the project settings of
[blt-loop](#blt-loop), for example
`{"prefix": "B", "loop": {"mode": "worktree"}}`. `blt` accepts that object and
does not read it; blt-loop checks it (see
[Worktrees](loop/README.md#worktrees)). Any other key makes the file invalid.

Behind every handle is a random key that names the issue's file and
documents directory and that `depends_on` stores. A new issue gets a
ten-character key (`5a3f35c9e1`); six-character keys (`5a3f35`) stay
valid, and no file is renamed. A key of any other length is invalid.
`blt` 1.4.3 and older cannot read ten-character keys; a registry that has
them needs `blt` 1.4.4 or later, in every copy (see the release notes).
A key keeps copies of a registry edited on different machines from ever
merging two issues into one. Two copies can still give the same number to
different issues before they are synchronized: `list` and `ready` then
warn, the handle is refused as ambiguous, `blt check` reports both files,
and a person gives one of them a free number with
`blt update KEY --number N`. An issue whose number cannot be read, such as
a blocker whose file is gone, is shown by its key.

### MCP server

`blt mcp` is an optional Model Context Protocol server over stdio. The client
starts it for a session and ends it; `blt` does not run a daemon. Use it for an
agent without a shell or for a client where a person approves tool calls. An
agent with a shell can use the CLI and its hooks, which use less context than
the MCP tool schemas.

The server searches for `.blt/` upward from its working directory for every
tool call, so the client must start it in the project, or set `BLT_DIR` (see
[Registry location](#registry-location)) in the server's environment. `blt init`
does not register the server with a client. The server's `initialize` answer
gives the agent the full `blt start` text as its instructions: the workflow,
the project memory, and, with `BLT_DIR` or in a linked worktree, the
`Registry:` line, before the MCP paragraph. If memory cannot be read, the
warning goes to the server's stderr.

Claude Code, using the project scope, can register it with:

```sh
claude mcp add --scope project blt -- blt mcp
```

For a project permission policy that asks before human decisions, use the
following entries in `.claude/settings.json`:

```json
{
  "permissions": {
    "ask": [
      "mcp__blt__approve",
      "mcp__blt__revise",
      "mcp__blt__rework",
      "mcp__blt__close",
      "mcp__blt__reopen",
      "mcp__blt__release",
      "mcp__blt__init"
    ]
  }
}
```

Codex uses a TOML entry in `~/.codex/config.toml`, or in `.codex/config.toml`
for a trusted project:

```toml
[mcp_servers.blt]
command = "blt"
args = ["mcp"]
```

A client that starts the server outside the project names the registry with
`BLT_DIR` in the server's environment, for example in Claude Code's
`.mcp.json`:

```json
{
  "mcpServers": {
    "blt": {
      "command": "blt",
      "args": ["mcp"],
      "env": {"BLT_DIR": "/path/to/project/.blt"}
    }
  }
}
```

EntropyForge uses this server entry in `config/config.json`. The server runs
in the repository of the session. Set the client permission at the top level:

```json
{
  "mcpServers": {
    "blt": {
      "command": "blt",
      "args": ["mcp"]
    }
  },
  "permission": "ask"
}
```

### Command reference

```text
blt init [--no-hooks] [--prefix P]
blt start [--json|--hook-json]
blt add TITLE [--proposed] [-p|--priority N] [--body TEXT|-] [--dep ID ...]
blt ready [--json]
blt show ID [--json]
blt list [--status proposed|open|claimed|review|closed|all] [--release NAME] [--sort oldest|newest] [--json | --markdown FILE]
blt approve ID
blt revise ID --reason TEXT
blt claim ID [--by NAME] [--force]
blt unclaim ID
blt update ID [--title T] [-p|--priority N] [--body TEXT|-] [--release NAME] [--number N] [--if-hash H]
blt review ID [--summary TEXT]
blt rework ID --reason TEXT
blt close ID --reason TEXT [--summary TEXT]
blt reopen ID --reason TEXT
blt release NAME
blt dep add|rm ID BLOCKER
blt note ID TEXT [--by NAME]
blt defer ID --until YYYY-MM-DD | --clear
blt remember TOPIC TEXT
blt forget TOPIC
blt recall [TOPIC] [--json]
blt check [--json]
blt mcp
blt completion bash|zsh|fish|powershell
```

A bare `blt` prints a grouped summary of these commands (same as `blt help`,
`blt --help`, or `blt -h`). `blt help CMD`, `blt CMD --help`, or `blt CMD -h`
prints one command's options and examples. `--json` may appear before or after
the command for read commands. `--` stops option parsing. `--body -` reads
standard input; omitting `--body` never reads stdin. `ID` is a handle (`B12`,
`B12.3`), a bare number, or a key (see Issue numbers).

Text `blt list` without arguments groups issues by status in the order `review`,
`proposed`, `claimed`, `open`, `blocked`. An `open` issue appears in `blocked`
when it is not ready, and its row ends with the readiness reason in parentheses.
A `proposed` or `claimed` issue stays in its group; if it has a blocker that is
not closed, or another reason, its row ends with that reason too.
The `open` group contains exactly the issues shown by `blt ready`. A status,
release, or chronological sort filter keeps the flat list format; `--status all`
is flat too. Rows label priorities as `P0` through `P4`. JSON is always a flat
array, keeps numeric priorities, and adds each issue's `readiness` object.

`blt list --markdown FILE` writes the same selection to FILE as one Markdown
document for reading: a contents list followed by every issue with its status
line and full description. It prints only `wrote N issues to FILE`, so an agent
that runs it does not fill its context. The file is a snapshot; edit issues
with `blt`. It cannot be written inside `.blt/`, and the MCP server does not
offer it:

```sh
blt list --markdown ~/issues.md
blt list --markdown ~/closed.md --status closed --sort newest
```

`blt check` audits the registry and reports every problem in one run —
unreadable issue files, name/ID mismatches, statuses in the wrong directory,
duplicate IDs, a gap in the issue numbers (a number that skips one or more
unused numbers; give the issue the first unused number with
`blt update KEY --number N`), conflict markers, missing blockers, dependency
cycles, inconsistent fields, a pending or mismatched `.blt/.move` journal, an
unreadable `memory.md`, unexpected files, a left-behind number hold (text
output adds a `Next:` line to remove it), a leftover legacy `/.*.tmp-*` rule in
`.blt/.gitignore` (the anchored form never ignored nested temporary files), and
a missing `* text=auto eol=lf` rule or an old `* text eol=lf` rule in
`.blt/.gitattributes` (`blt init` writes the new rule and replaces the old rule
in place, so Git uses LF for text files under `.blt/` and leaves binary files
unchanged). Each problem prints as `path: problem` with a `hint:` line in text;
`check --json` prints `{"registry": PATH, "problems": [{path,problem,hint}]}`,
where `registry` is the absolute path of the `.blt` directory it read. Exit is
1 when problems exist, 0 when clean. `check` only reports — it never modifies
`.blt/`, finishes a pending move, or creates `.blt/.lock`. Agents do not
repair registries: when `blt ready` warns, run `blt check` and report the result
to a human instead of removing dependencies or editing files.

`blt ready` is tolerant: a corrupt or inconsistent open record is skipped with
one `blt: warning:` line on stderr while valid issues are still listed and the
exit stays 0. `blt list` is tolerant the same way — every readable issue is
listed and each skipped file (unreadable, conflicted, duplicated, or in the
wrong directory) produces one warning. Pointed reads still fail on an
unusable record: `show ID` refuses an ID whose own file is unusable, as does
`claim`. Read commands (`start`, `ready`, `show`, `list`, `recall`, `check`)
also work on a checkout without write access to `.blt/`; they never need to
create `.blt/.lock`. On a writable registry a read command may finish an
interrupted move under an upgraded lock; where it cannot write, a pending move
is reported as an error.

`blt defer ID --until YYYY-MM-DD` hides an issue from `ready` until that date
(a deferral ending today no longer hides it); `blt defer ID --clear` removes
the marker and is allowed on a closed issue.

Use `blt list --sort oldest` or `blt list --sort newest` to order by creation
date rather than priority. Unknown creation dates sort last in either
direction. The text view includes the stored creation date; JSON keeps the
same fields.

`blt show ID` gives the hash of the issue: a `Hash:` line (JSON `hash`) of
16 hex digits, a hash of the whole issue file. `blt update ID ... --if-hash H`
writes only if the issue is still at H. If it changed, `update` names the time
of the last change, writes nothing, and exits 1. Without `--if-hash` there is
no check. Agents use it for every rewrite of a description, with H from a
`blt show ID` right before the update.

Every issue has a `priority` from 0 (highest) to 4; `blt add` without `-p`
sets 2. `ready` and the default `list` order issues by priority.
`blt update ID -p N` changes it in any status and records no history entry.
A file whose `priority` is missing, `null`, or outside 0–4 is invalid:
`blt check` reports it, `ready` and `list` skip it with a warning,
`show` and writes refuse it, and a person fixes the field by hand.

### Issue documents

Long analyses, measurements, implementation instructions, and review or audit
reports for one issue live under `.blt/docs/KEY/`, named by the issue's key.
Files may be browsed and hand-edited directly. Agents use `blt` for registry
changes so mutations are serialized by `.blt/.lock` and cross-directory moves
are journaled through `.blt/.move`. People and agents write issue documents
directly under `.blt/docs/KEY/`. The directory stays put across status changes
and renumbering. `blt` does not create, edit, move, or remove these files. The
issue description keeps the current contract and can reference the documents
that support it.

For example:

```text
.blt/docs/5a3f35/analysis.md
.blt/docs/5a3f35/review/round-1.md
.blt/docs/5a3f35/review/round-2.md
```

`blt show B12` always ends with its `Documents: .blt/docs/5a3f35/`
line. It adds `(none)` when the directory has no files, or indents the sorted
file paths by two spaces. JSON `show` returns the directory in `docs_dir` and
the files in `docs`. `blt check` reports a file directly under
`.blt/docs/` or a directory that is not named after an existing issue.

### Dependencies

Work that must happen before an issue is a separate issue and a blocker,
added with `blt dep add ID BLOCKER`: ID waits for BLOCKER. An issue is absent
from `ready` while any of its blockers is active. A closed blocker stays in
`depends_on` and stops blocking until it is reopened. `blt show ID` reports the
same decision on its `Ready:` line. It also prints a `Blocks:` line with the
issues that wait for ID, in any status; JSON `show` returns them in `blocks`.
The line is computed when the command runs and is not stored in a file.

Billet has no subtasks. Large work stays in one issue, and its steps go in
the issue's documents. A blocker is only for work that already exists or is
outside the issue's scope and must happen first.

When an agent discovers such prerequisite work, it creates the issue,
adds the dependency, records a note, and releases its claim:

```sh
blocker=$(blt add "Fix prerequisite" --proposed)
blt dep add CURRENT "$blocker"
blt note CURRENT "Blocked by prerequisite work"
blt unclaim CURRENT
```

Use `blt dep rm ID BLOCKER` only to undo a dependency added by mistake, and
leave a note explaining the correction.

### Releases

Plan a release with an ordinary issue and dependencies. Add the release issue,
then add each planned issue as a dependency:

```sh
rel=$(blt add "Release 1.3.0")
blt dep add "$rel" ID
blt dep add "$rel" ANOTHER_ID
blt show "$rel"
```

The release issue shows its scope and what still blocks it. Move work to a
different release with `blt dep rm` followed by `blt dep add`.

An issue deliberately postponed stays `proposed`, because it is not work yet,
or receives `blt defer ID --until YYYY-MM-DD`. It belongs to a release through
the release issue's dependencies. Issues have no planning-release field.

The developer prepares package metadata, documentation and packaging. The
person runs the release actions after review: `blt release`, the version tag and
publication. The developer does not run those actions unless the person gives
separate permission.

The person publishes a release with one script:

```sh
packaging/release.sh 1.3.0
```

Each step stops on an error:

1. Check: `git`, `cargo`, `blt` and `gh` are installed, `gh auth status`
   passes, and there is a crates.io token (`~/.cargo/credentials.toml` from
   `cargo login`, or `CARGO_REGISTRY_TOKEN`); the tree is on `main` with no
   changes, `main` is not behind `origin/main`,
   `packaging/check-release.sh 1.3.0` passes, and the tag `v1.3.0` does not
   exist here or on `origin`.
2. Run the gates: `cargo fmt --check`,
   `cargo clippy --locked --all-targets -- -D warnings`,
   `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
   when the `x86_64-pc-windows-msvc` Rust target is installed (when it is not,
   the script says so in one line and goes on), `cargo test --locked` and
   `cargo package --locked --target-dir target/package-check`. The package
   check builds in `target/package-check`, not `target`.
3. Ask, then push `main` and wait for its `ci` run.
4. Start a trial run of `.github/workflows/release.yml` on `main` and wait for
   it. A trial run tests and builds, and publishes nothing.
5. Check again that the tree has no changes, run `blt release 1.3.0`, commit
   the `.blt` change and add the tag `v1.3.0`.
6. Ask, then push `main` and the tag, wait for the `release.yml` run of the
   tag, and show `gh release view v1.3.0`.
7. Ask, then run `cargo publish --locked --target-dir target/package-check`.
8. Print `Next:` with `blt-loop archive ID...` for the issues of the
   release.

If the answer to the publish question is not `y`, or `cargo publish` fails,
the tag and the GitHub release stay, and the script stops. When you are ready,
or after you fix the problem, run
`cargo publish --locked --target-dir target/package-check` on the tag, then
`blt-loop archive ID...` for the issues of the release.

The script reads each answer from the terminal, after it drops input typed
before the question. With no terminal it stops.

GitHub can fail a job that got no runner: the job ran no step. When every
failed job of a run ran no step, the script runs `gh run rerun ID --failed` and
waits again, at most 3 times for one run. Then it stops and prints the rerun
command. When a failed job ran a step, the script stops.

If the run of the tag failed with no runner, do not delete the tag: run
`gh run rerun ID --failed` and wait for the run. When the rerun passes, run
`gh release view v1.3.0` and `blt-loop archive ID...` for the issues of the
release; do not run the script again. If the run of the tag failed in the
code before `gh release create`, nothing is published. Delete the tag, fix the
problem, and run the script again:

```sh
git push --delete origin v1.3.0
git tag -d v1.3.0
```

The repository has no changelog file. `release.yml` gives
`packaging/notes/TAG.md` (for example `packaging/notes/v1.3.0.md`), when it
exists, to `gh release create --notes-file`; GitHub adds the generated notes
after it.

If `blt release 1.2.4` was forgotten, `blt release 1.2.5` seals every still
unsealed closed issue. Correct an individual issue with
`blt update ID --release 1.2.4`.

`release` records where an issue actually shipped. It does not record planned
scope, so it is set only on closed issues.

### Agent integrations

`blt init` installs agent integration into the project by default, so running
it in an already-initialized checkout is the opt-in path:

- `AGENTS.md` gains one fixed line that points agents at `blt start`:

  ```text
  This project tracks work with `blt` (https://github.com/EntropyLogix/Billet): if the `blt` workflow is not already in your context, run `blt start` and follow its rules; if `blt` is missing, ask a person to install it.
  ```

  The line is the same with and without hooks, so there are no markers to
  maintain. A client with the SessionStart hook below already has the
  workflow in its context and does not run `blt start` a second time; a
  client without it runs `blt start` itself. `init` appends the line when
  missing and leaves every other byte alone; `blt check` reports a file
  without it. The older line, which says ``run `blt start` before you begin``,
  still passes `blt check`. `init` replaces it with the current line in
  place; when the file also has the current line, `init` removes each older
  line with its line ending and changes no other bytes.
- `.claude/settings.json` and `.codex/hooks.json` each gain one SessionStart
  hook group running `blt start --hook-json` (no matcher: it fires for every
  session source, including after `/clear` and compaction). Codex 0.133 added the compact
  source; 0.145 or later restores the workflow before continuing an
  automatically compacted turn. The merge is byte-surgical: the new hook group
  text is spliced into the original bytes, so every existing key, group, array
  order, and byte of unrelated content is preserved — nothing is re-serialized
  or reformatted. Inserted lines follow the file's own indentation (measured
  tab or N-space unit), its newline style (LF or CRLF), and a one-line file
  gains the group compactly without added whitespace. A file that is not
  valid JSON with the expected hook shape,
  that spells `hooks` or `SessionStart` twice (including escaped spellings),
  or that already contains a different or duplicated Billet handler,
  refuses init rather than being repaired. `blt` must be on `PATH` for both
  clients. Codex shows the new project hook once via `/hooks` for manual
  confirmation; Claude applies its own project trust. No global settings and
  no Git hooks are touched.
- `blt init --no-hooks` skips the hook configuration (it does not remove
  existing hooks) but still updates `AGENTS.md`.

Devin CLI needs no integration of its own: it reads `AGENTS.md` and imports
the hooks in `.claude/settings.json`, including this SessionStart hook.

Google Antigravity (`agy`) reads `AGENTS.md` and project customizations from
`.agents/`. Its CLI also reads skills from
`~/.gemini/antigravity-cli/skills/`, while Antigravity 2.0 reads the shared
personal directory `~/.gemini/config/skills/`; the current `agy` CLI does not
read the global `~/.agents/skills/` copy. It has its own SessionStart hooks in
`.agents/hooks.json` and does not import `.claude/settings.json` or
`.codex/hooks.json`. Since `AGENTS.md` already tells `agy` to run `blt start`,
`blt init` does not add an Antigravity hook. The Antigravity hook protocol uses
`injectSteps`, so the Claude Code and Codex `--hook-json` payload is not reused.
Register the MCP server with `agy mcp add blt blt mcp`; the command stores the
personal server in `~/.gemini/config/mcp_config.json`, and a project can keep
its own server configuration in `.agents/mcp_config.json`.

The hook payload is the same text as `blt start`: the workflow and the
project memory from `.blt/memory.md`, wrapped as
`{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":…}}`.
It reads no issue contents and takes no lock. In a plain checkout
or with `BLT_DIR` it runs no other executables; in a linked worktree it runs
Git to find the main checkout's registry. With `BLT_DIR` or in a linked
worktree it appends the `Registry:` line naming the registry.

### blt-loop

[`loop/`](loop/) is the review skill of Billet for Claude Code, Codex, Devin,
Google Antigravity, OpenCode, and Pi. It runs a review loop on top of Billet; the `blt`
binary does not depend on it. `install.sh` installs it with `blt` (see
[Install](#install)); each release archive has `loop/`. Or run
`loop/install.sh` from a clone. To install a short alias for the skill on your
machine, run `loop/install.sh --alias NAME`; see [Installation
details](#installation-details). In Google
Antigravity (`agy`), start a role with `/blt-loop dev ID`; in OpenCode, use
`@blt-loop dev ID`; in Pi, use `/skill:blt-loop dev ID`. `blt-loop work ID`
can run role sessions in `claude`, `codex`, `agy`, `opencode`, `devin` or
`pi`; `agy`, `opencode`, `devin` and `pi` role sessions are not limited to
the project, and they have network access (see
[`loop/README.md`](loop/README.md#supervisor)).
Start the designer with `blt-loop design ID`, the architect with
`blt-loop arch ID`, and the navigator with `blt-loop navigate`.
`blt-loop stats [--by agent|role|issue] [--json]` shows round stats by
agent, role or issue from `.blt/stats.jsonl` and the round documents not
yet in that file. It only reads: it writes no file. The loop file `"stats"`
setting can turn collection off (see
[`loop/README.md`](loop/README.md#stats)).
The `"write"` setting of the person's loop file gives the developer and the
closer more directories to write to, for example a second repository (see
[`loop/README.md`](loop/README.md#write-directories)).
With the `"invoke"` setting of the person's loop file, an agent can also
start a role when the person asks in words, in the same session or in a new
one (see [`loop/README.md`](loop/README.md#roles-from-words)).

A copy installed before blt-loop 1.4.5 cannot warn about its version.
Install the skill again once to get the check. blt-loop warns when `blt`
is newer than the skill; then it gives the command to install the skill
again. It also warns when `blt` on PATH is older than the skill; then it
names that `blt` and gives the install link.

Its designer, architect and contract auditor work on `open` issues, so a
person approves a proposal before them.
A gate audit (`blt-loop audit ID --gate`) runs first in a review round by
a cheap agent that cannot accept: it sends the work back on
`changes needed`, or passes it to the lead on `no findings`. Add a `gate`
role entry to a profile to start each round of `work` or cruise with
the gate.
[`loop/README.md`](loop/README.md#the-loop) describes the loop, and its
[Worktrees](loop/README.md#worktrees) section how blt-loop works with linked git
worktrees.

The `BLT_LOOP_WAIT` environment variable changes the default wait limit of
`blt-loop navigate cruise` without `--wait`; with `--wait` only `--wake`
sets the time. The `BLT_LOOP_CLOSE_WAIT` environment variable changes the default
wait limit while closing an issue. Both default to 540 seconds, which stays
below the 10 minute limit of an agent's foreground shell command.

In a fork, `blt-loop contribute ID` sends one closed issue to the upstream
repository as a pull request, and `blt-loop sync` takes new upstream work and
gives new numbers to the issues that are only in the fork (see
[`loop/README.md`](loop/README.md#work-in-a-fork)). The owner of the upstream
repository lists open fork pull requests with `blt-loop receive`, then
reviews and takes one with `blt-loop receive N` in the main checkout: it
audits only the diff, merges with "Rebase and merge" after the GitHub `ci`
run for the exact head is green, and fast-forwards `main`.

Archiving closed issue documents is an optional local step after close, not
part of a release: `blt-loop archive ID...` writes `summary.md` and removes
the other documents from the working tree without a commit,
`blt-loop audit ID...` optionally checks uncommitted summaries, and `blt-loop close ID...` commits
them (or a person commits by hand). See [`loop/README.md`](loop/README.md#the-loop).

### Issue file format

Each issue is `<id>.md` under `.blt/open` or `.blt/closed`: a
`---`-delimited block of fixed-order one-line YAML fields (quoted scalars,
`status` plain, `null`/`[]` for absent values), then a blank line, an optional
`## Closing Summary` blockquote, the free-form Markdown body, and the managed
`## History` and `## Notes` sections. Those three headings are reserved at
column 0 outside fenced code; everything else in the body is preserved
byte-for-byte.

### Scope notes

- Coordination is per-checkout via the local `.blt/.lock` file lock. There is
  no global arbitration between independently edited copies; conflicts surface
  as diagnostics (duplicate IDs, merge markers, move-journal mismatches) for
  explicit resolution.
- New IDs come from a hash of fresh OS randomness and a random per-machine
  install identifier stored under `$XDG_STATE_HOME` (or
  `~/.local/state`); the IP, MAC, and hostname are never used, and the install
  identifier never enters the project.
- `blt` never runs Git, installs Git hooks, or picks winners by timestamp;
  people using the project choose when and how to synchronize `.blt/`.

## Development

The tests need `git` on `PATH`.

```sh
cargo fmt --all -- --check
cargo test --locked
cargo +1.89 test --locked
cargo clippy --locked --all-targets -- -D warnings
```

## Contributing

Report bugs and ideas as GitHub issues, and send changes as pull requests to
`main`. See [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems in
private, as [SECURITY.md](SECURITY.md) says.

## License

Billet is released under the [MIT License](LICENSE). Third-party notices
and license texts are listed in [licenses/THIRD-PARTY.md](licenses/THIRD-PARTY.md).

[AI Navigator](https://billet.entropylogix.com/#navigator): Claude
