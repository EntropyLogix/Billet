# Audit: B24, round 01 (lead)

## Verdict

changes needed: one P3 behavior defect (lead-1), one P3 SPEC inconsistency
(lead-2), and `blt-crew` ignoring `BLT_DIR` (lead-3, P2 after the person
added it to the contract). Every claim in the handoff was confirmed; every
contract point of the original contract has a mutant, and all mutants were
killed.

## Code state

`blt-crew audit B24` and `blt-crew status B24` report: matches the handoff
(HEAD 5d66cb3a79a66b37095427013e5e15af3f9c3b1e diff 4eeaf7a80ee5 untracked
e69de29bb2d1). Audited in /config/workspace/Billet-b24 as it is.

## Findings

### lead-1 (P3) A `..` after a symbolic link is resolved lexically, so `BLT_DIR` can select a registry the value does not name

- Where: src/store.rs:436 (`named_registry`: `normalize(&cwd.join(given))`),
  with `normalize` at src/store.rs:138.
- Problem: `normalize` removes `..` lexically. When a component before `..`
  is a symbolic link, the operating system resolves `..` against the link's
  target, but `blt` drops the link. `blt` then reads and writes a different
  directory than the one the value names, and does not refuse.
- Reproduce (probe run with the worktree's `target/debug/blt`, in a scratch
  directory `S`): `blt init --no-hooks` in `S/proj`; `mkdir -p S/real/x`;
  `ln -s S/real/x S/link`; from `S/else` run
  `BLT_DIR=S/link/../proj/.blt blt ready`. Result: exit 0, lists `B1 P2 hello`
  from `S/proj/.blt`, although `S/link/../proj/.blt` is `S/real/proj/.blt`
  for the OS (`ls S/link/../proj` fails: it does not exist).
- Expected: the value is resolved as the operating system resolves it, so
  this case is refused with the message naming `BLT_DIR` and its value
  (`… which does not exist`), and a value whose `..` follows a symbolic link
  to an existing registry uses that registry. The `Registry:` line keeps
  naming an absolute path. A test covers the symbolic-link case.

### lead-2 (P3) SPEC says `check` identifies the registry in JSON, but `check --json` does not

- Where: SPEC.md, "Installation And Project Discovery", the sentence
  "`show`, `check`, and `start` (text, JSON, and `--hook-json`) identify the
  registry as `Registry: PATH (from BLT_DIR)`"; code src/commands.rs:2029-2032
  (`header` is empty when `json`).
- Problem: the sentence reads as if all three commands identify the registry
  in text and JSON. `check --json` prints only the problem array.
- Reproduce: `BLT_DIR=…/proj/.blt blt check --json` from an unrelated
  directory prints `[]`; the same with text prints
  `Registry: …/proj/.blt (from BLT_DIR)` then `registry is clean`.
- Expected: SPEC and code agree. Whether `check --json` must carry the
  registry is a point for the person (see the decision); either the SPEC
  states that JSON `check` does not identify it, or JSON `check` does.

### lead-3 (P2) `blt-crew` ignores `BLT_DIR`: it claims in one registry and writes crew documents into another

- Where: crew/bin/crew:96-125 (`locate`: `ROOT` comes from Git and
  `find_registry`, never from `BLT_DIR`), and every `$ROOT/$DOCS/...` use.
- Problem: with `BLT_DIR` set, the `blt` calls crew makes use the named
  registry, but crew's `Root:` and the documents it creates come from the
  current directory. Out of the original contract; the person added it to
  B24 in this round (see the decision).
- Reproduce (probe with the worktree's `blt` and crew/bin/crew, scratch
  directory `S`): `git init` and `blt init --no-hooks` in `S/a` and `S/b`;
  `blt add "only in b" --approved` in `S/b`; from `S/a` run
  `BLT_DIR=S/b/.blt crew/bin/crew dev B1`. Result: `Root: S/a`,
  `claimed B1 as dev` (in `S/b`'s registry), and the handoff template is
  created at `S/a/.blt/docs/68881c/review/round-01/handoff.md`, while
  `S/b/.blt/docs` does not exist.
- Expected: with `BLT_DIR` set, crew's root is the directory holding the
  `.blt` that `BLT_DIR` names, its documents are created and read there, and
  its printed `cd ROOT && blt …` commands address that registry; an invalid
  `BLT_DIR` is refused with `blt`'s message; unset or empty behaves as
  before.

## Verified claims

Gates, run by me in /config/workspace/Billet-b24:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0 (lib 11 passed, cli 71 passed).
- `BLT_DIR=/nonexistent/.blt cargo test --locked`: exit 0, same counts.

Handoff evidence, read in tests/cli.rs and confirmed passing:

- Unrelated directory, absolute and relative value, cwd holding another
  registry, writes land in the named registry: `blt_dir_names_registry_from_unrelated_directory` (tests/cli.rs:1005-1028).
- Linked worktree and its subdirectory, precedence over the redirection, no
  Git on `PATH`, main and branch `.blt` unchanged; `--separate-git-dir`
  worktree refused with the `BLT_DIR` pointer and usable with `BLT_DIR`;
  `init` refusal there does not mention `BLT_DIR`:
  `blt_dir_precedes_linked_worktree_redirection` (tests/cli.rs:1193-1263).
- Invalid values (missing absolute, missing relative, holding directory,
  non-`.blt` directory, partial registry, file) refused for `ready`, `show`,
  `check`, `start`, `start --hook-json`, `add`, naming `BLT_DIR=VALUE`, cwd
  registry untouched and not read: `blt_dir_refuses_invalid_values_without_fallback`.
- `show`, `check`, `start` text/`--json`/`--hook-json` name the registry;
  empty value output identical to unset for those commands and for the
  no-registry error: tests/cli.rs:1031-1072.
- `init` with a valid, an invalid, and an empty value: `init_ignores_blt_dir`.
- MCP `show`, `note`, `start`, `init` warning, and MCP refusal: `mcp_uses_blt_dir`.
- SPEC.md and README.md: read `git diff main -- SPEC.md README.md`; the
  variable, the one accepted form (the `.blt` directory), the precedence
  `BLT_DIR` → worktree redirection → upward search, refusals, the `Registry:`
  line, `init`, and a `.mcp.json` example with `"env": {"BLT_DIR": …}` are
  documented. The B23 note (cannot-be-located refusal points to `BLT_DIR`,
  test from such a worktree) is done.

Code read: `discover_raw` checks `BLT_DIR` before `linked_worktree`, so no Git
runs; every registry-using path (`registry`, `with_registry`, `check`'s
`discover_raw`, `completion::issue_ids`) goes through it; `cmd_init` now locks
`cwd/.blt` directly and `store::init` does not discover, so `init` never
touches the `BLT_DIR` registry. Unset behavior is unchanged except the
intended cannot-be-located refusal text; `cmd_init`'s lock is the same
directory as before because `refuse_init_in_worktree` runs first and discovery
from `cwd` finds the just-created `cwd/.blt`.

Probes (built binary, scratch directory): trailing `/` and `/.` accepted;
a `.blt` that is a symbolic link refused as `must be a real directory (not a
symbolic link)`; a value of one space refused (`does not name a .blt
directory`), as a non-empty value should be; `list`, `recall` use the named
registry; text `show` from a relative value prints the absolute `Registry:`
and `Documents:` paths.

Mutants, each in a scratch copy, full `cargo test --locked` with `BLT_DIR`
removed. In that copy `release_scripts_trust_only_published_checksums` fails
also without a mutation (the copy has no `install.sh`), so it is excluded
from the results below. All killed:

| Contract point | Mutant | Killed by |
| --- | --- | --- |
| Uses the named registry | M1 `discover_raw` ignores `BLT_DIR` | unrelated, linked, invalid, mcp |
| Before the worktree redirection | M2 redirection checked before `BLT_DIR` | `blt_dir_precedes_linked_worktree_redirection` |
| Never falls back | M3 invalid value falls back to the search | invalid, mcp |
| Refusal names variable and value | M4 value dropped; M4b variable name dropped | invalid, mcp |
| One form only | M9 holding directory accepted as its `.blt`; M9b any directory name accepted | invalid |
| Valid registry required | M8 partial registry accepted; M11 symbolic link / file accepted; M13 file reported as missing | invalid |
| Relative value resolved | M10 no normalization (`Registry:` shows `..`) | unrelated |
| `show`/`check`/`start` name it | M5 no `Registry:` line from `BLT_DIR`; M5b `check` drops it; M5c `start --json` drops it | unrelated, linked, mcp (and B23 tests) |
| `init` ignores and says so | M6 no warning; M6b `init` locks through discovery | `init_ignores_blt_dir`, mcp |
| Empty behaves as unset | M7 empty value counts as set | unrelated, `init_ignores_blt_dir` |
| B23 note: refusal points to `BLT_DIR` | M12 pointer removed | `blt_dir_precedes_linked_worktree_redirection` |

## Not verified

- Windows behavior of `BLT_DIR` (drive-relative values, `\` separators):
  the new tests are `#[cfg(unix)]` except `mcp_uses_blt_dir`. Confirm by
  running the suite on Windows.
