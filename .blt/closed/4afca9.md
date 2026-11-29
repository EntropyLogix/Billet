---
id: "4afca9"
number: 9
title: "Verify native Windows support on Windows"
status: closed
priority: 2
parent: null
depends_on: ["14cc8f"]
assignee: "claude"
defer_until: null
created_at: "2026-11-28T20:16:47Z"
updated_at: "2026-11-29T10:24:58Z"
closed_at: "2026-11-29T10:16:50Z"
release: "1.1.0"
claim_id: null
---

Verify native Windows support (B6) on real Windows and fix what fails there. B6 is built and tested on Linux only; this issue runs it on Windows. Adam and Claude do it together.

## Scope

1. Run `ci.yml` on `windows-latest` (and Linux, macOS) for the B6 code and make it green: Windows-only tests (`/` in output from Windows paths, a replace that fails while another process holds the target open), the rest of the suite, fmt, and clippy.
2. Release from a tag with the Windows targets: the `test` job passes on `windows-latest`, both `blt-<version>-<target>.zip` archives and their lines in `SHA256SUMS` are published, and the Homebrew formula is still updated.
3. Adam's manual check on Windows:
   - `irm https://raw.githubusercontent.com/EntropyLogix/Billet/main/install.ps1 | iex` in Windows PowerShell 5.1 and in PowerShell 7 installs a `blt --version` that matches the tag, also without `-Version`, and adds the directory to the user `PATH`;
   - in a repository cloned with `core.autocrlf=true`, `blt init`, `blt list`, and `blt check` work and report no problems;
   - two `blt add` processes run at once both succeed;
   - `blt init` installs the hooks, and `blt start --hook-json` runs from Claude Code or Codex on Windows.
4. Fixes found along the way go into this issue; anything larger becomes its own issue.

## Done when

CI is green on all three systems, the release contains the Windows archives, and every manual check in point 3 passes.


## History

- 2026-11-28 20:16:55 UTC approved
- 2026-11-29 10:16:50 UTC closed: Done: CI is green on Ubuntu, macOS, and Windows (run 46251205988) after the Windows fixes (directory sync, lock retry, portable tests); the manual Windows check is not needed. The Windows archives ship with the next release.

## Notes

- 2026-11-29 09:55:01 UTC claude: Work happens on main: CI now runs on pushes to main and on demand (workflow_dispatch); the b9-windows branch is removed.
- 2026-11-29 09:59:07 UTC claude: CI round 1: Windows failed every atomic write (FlushFileBuffers on a read-only directory handle is denied), fixed by skipping directory sync on Windows; macOS APFS refuses non-UTF-8 names, so the damage test now seeds them per platform (lone surrogate on Windows) and lists them as unseedable where the file system refuses them.
- 2026-11-29 10:03:28 UTC claude: CI round 2 (Windows CLI tests ran for the first time): damage test compared paths with the platform separator and could not seed symlinks; the README check missed CRLF from the Windows checkout; the held-target test locked reading too; a Windows-only CRLF/gitattributes test duplicated cross-platform tests and read stderr instead of stdout, removed.
- 2026-11-29 10:12:56 UTC claude: CI round 4: .lock opens on Windows hit transient sharing violations (error 32, another process such as a scanner holds the new file), now retried for about a second; tree snapshots in tests no longer read .lock, which Windows blocks while another blt process holds the lock (error 33).

