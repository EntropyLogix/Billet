# Contract audit: B247

## Verdict

accepted with notes

## Findings

Check of the last audit (contract hash `df66c9204501faeb`, now `a8302ea918b116fd`):

- CA1 fixed: "Every address emitted for a shared record, including labels, move and edit logs, `Next:` commands and shared start or load entries, carries the `shared:` prefix. Project-only output remains byte-for-byte unchanged. This includes a `close thread` `Next:` command that must keep operating on the shared thread." Test: "shared `Next:` prefixes that close the shared target". Architecture says the same and names the shared address formatter.
- CA2 fixed: "source `Meta.thread_ids` owner entries are removed and destination meta receives the new thread numbers under the moved records' destination owners in the same transaction", and the refusal covers "a closed moved thread whose `moved_to` target stays outside the moved chapter". Tests: "closed moved-thread outbound redirect refusal, moved `thread_ids` owner entries".

As the navigator asked (note 15:53:12), I read the full contract once more. I found no gap that breaks normal use. The two points below are advice for the developer.

### CA1 (P3) Start and load when the configured shared directory is missing

- Where: contract "Shared notebook and settings", second point ("A missing or unreadable configured directory is a named refusal with a `Next:` repair command and never falls back to project notes"); "Commands and output", sixth point (start and load add a shared section).
- Problem: The contract does not say if `navigate` and `navigate load` refuse as a whole, or print the project section and then the named refusal for the shared section, when the shared directory is gone (for example a drive that is not mounted). A whole refusal stops project work for a fault outside the project. Today the start path refuses only for project notes (`src/loop/navigate.rs:1701-1706`).
- Reproduce: Read the two points above; set `shared` to a path, remove the directory, run `blt-loop navigate`.
- Expected: The developer prints the project section unchanged, then the named shared refusal with its `Next:` line, and keeps project-only commands working. A test shows this.

### CA2 (P3) Pause check runs before address routing

- Where: contract "Commands and output", fourth point ("A project pause blocks only project edits, not shared edits or channel writes"); code `src/loop/navigate.rs:1708-1721`.
- Problem: Today the pause check runs on the first word (`BLOCKED`) before any address is parsed. So `close thread shared:...` or `use shared:CHAPTER` would be blocked by a project pause. For a cross-notebook move, the contract does not say what a pause on the project does.
- Reproduce: Read `navigate.rs:1708-1721`; pause the project; run an edit with a `shared:` address.
- Expected: The developer checks the pause after routing, only for edits that write project notes. A cross-notebook move that writes project notes is blocked by a project pause; a move inside the shared notebook is not. Tests show both.

## Sources

- Contract: `blt show B247` (hash `a8302ea918b116fd`); last audit: `contract-audit-prev.md` (hash `df66c9204501faeb`).
- Architecture: `.blt/docs/97838e214c/architecture.md`.
- Code read: `src/loop/navigate.rs` (notes path 1690-1706, pause check 1708-1721, command dispatch 1722-1850).
- Navigator notes on B247 (15:53:12), AGENTS.md and project memory.

## Not verified

- I did not run or probe the code. All statements come from reading the contract, the architecture and the code above.
- Rare cases I did not check in depth: the order of `find shared:TEXT --full`, cursor key change when the `shared` path is changed, and concurrent `navigate shared DIR` from two projects at the same time.
