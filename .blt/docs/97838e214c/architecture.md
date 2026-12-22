# Architecture: B247

## Goal

Attach selected projects to one navigator notebook outside their repositories.
Keep project notes unchanged when sharing is not configured. Add a durable,
append-only message channel that navigators can read as information.

## Decisions

- The loop file keeps `navigator[ROOT].dir` and may add `shared` and `talk` to
  that same entry. `shared` is a path string or `false`. A missing key keeps
  today's behavior. `talk` is `ask` or `free`, defaults to `ask`, and is the
  source of permission for channel writes. The `cruise` decision records why
  the setting was chosen but does not override the loop-file key.
- `navigate shared DIR` validates or creates a managed notebook, then records
  the path under the loop-file lock. `navigate shared --no` records `false`
  under that lock. `navigate talk ask|free` records the talk setting under
  the same lock. The navigator offers sharing at start only when notes exist
  and `shared` is missing, asks the person before either command, and uses
  `--no` for a refusal. Start output stays unchanged for a missing or false
  setting. `config --show` prints `Shared notes: off (not set)`,
  `Shared notes: off (refused)`, or the displayed path, and prints
  `Talk: ask (not set)`, `Talk: ask`, or `Talk: free`.
- A shared path is canonicalized before validation, locking and cursor keys.
  It must be outside the project checkout, loop-file path and project notes
  directory. Equality, containment in either direction and a symlink-resolved
  overlap are refused. `place` refuses a new project notes directory with the
  same overlap when a shared key exists. A shared path is also refused when it
  is inside any Git work tree, including another project checkout. For a path
  that does not exist yet, check the nearest existing ancestor with Git before
  creating the managed directory. Missing shared directories are made in the
  managed format. A missing or unreadable configured directory is a named
  refusal with a `Next:` repair command and never falls back to project notes.
- A `shared:` prefix selects the shared notebook. It is accepted on every
  notes address: chapter, topic, decision, thread, brainstorm, show, close,
  reopen, remove, rename and move targets. An unprefixed address keeps the
  project notebook. `use shared:CHAPTER` sets the current shared chapter for
  this project in the per-project cursor state, never in the shared notebook.
  A bare shared topic or thread uses that per-project chapter, defaulting to
  `general`. If a shared address is used while `shared` is missing, the
  command refuses with `shared notes are not configured.` and
  `Next: blt-loop navigate shared DIR`. If `shared` is `false`, it refuses
  with `shared notes were refused.` and the same `Next:` repair command.
  Any address emitted for a shared record, including labels, move and edit
  logs, `Next:` commands and shared start or load entries, carries the
  `shared:` prefix. Project-only output keeps its current bytes. The shared
  address formatter is used by `show`, `close thread` and every other output
  that names a chapter, topic, decision or thread.
- Commands without a notes address remain project-only: `make`, `place`,
  `commit`, bare `brainstorm` listing, `pause`, `resume`, `save`, `load` and
  `load --list`. When the first word begins with `shared:`, `find` selects the
  shared search, strips that prefix and joins the remaining words as its text.
  A later word beginning with `shared:` does not select shared search, so
  `find foo shared:bar` remains a project search for the joined text.
  `find -- TEXT` forces a project search when the text begins with `shared:`.
  These two forms are the only changed interpretations of `find`. There is no
  shared pause. Pausing a project blocks only project edits; shared edits and
  `say` continue.
- Existing `move FROM.TOPIC TO` remains valid within one notebook. Prefixed
  forms route each side independently. `move chapter FROM TO` moves a named
  non-`general` chapter, including its managed topics, decisions, threads,
  history, summaries and brainstorm files. The destination chapter must be a
  new name, and a conflict or an attempt to move `general` is refused without
  changes. A topic or chapter move within one notebook keeps decision numbers,
  links, `replaces` fields and chain entries unchanged. For every cross-
  notebook topic or chapter move, moved thread and decision numbers are
  assigned from the destination's next free numbers in source order. Links,
  `replaces` fields and chain entries whose two ends are moved are rewritten to
  the new numbers. If any decision replacement or chain edge would cross
  between moved and unmoved records, the whole move refuses with
  `cannot move with cross-notebook decision chain` and makes no changes.
  A cross-notebook topic or chapter move also refuses with
  `cannot move with cross-notebook thread link` when an existing or newly
  created `moved_to` thread redirect would have one endpoint in each
  notebook. This preflight covers open threads moved by a topic move and
  redirects from records outside a moved chapter. The refusal leaves both
  notebooks unchanged. For moved threads, the source `Meta.thread_ids` owner
  entries are removed and the destination meta receives the new thread
  numbers under the moved records' destination owners in the same transaction.
  A closed moved thread whose `moved_to` target stays outside the moved
  chapter is an outbound redirect and triggers the same refusal. Therefore
  every stored `moved_to` link remains in one notebook. `show` and `close
  thread` keep their local number reservation, and all emitted shared
  addresses use the `shared:` prefix. A successful cross-notebook move has no
  cross-notebook thread redirect. `move decision` and `move thread`
  remain same-notebook operations and refuse a cross-notebook pair with a
  named error. Tests prove successful cross-notebook moves without thread
  links, the thread-link refusal with an open source thread, a chapter move
  whose outside redirect would cross the boundary, a closed moved thread with
  an outbound redirect, shared `Next:` prefixes that close the shared target,
  and the moved `thread_ids` owner entries, as well as same-
  notebook chapter moves, numbering, link rewriting, chain refusal and
  atomicity.
- The shared notebook has an append-only channel under its managed data. A
  record contains a monotonic sequence, a canonical project-root sender ID,
  the project basename for display, UTC date and time, and one validated
  single-line text. The sender ID, rather than the basename, identifies a
  project, so equal basenames remain distinct. The shared lock protects
  sequence allocation and publication of one complete record. No command
  edits or removes a record.
- `say TEXT` requires `talk: free`; when it is `ask`, the navigator asks the
  person and uses `say --allow TEXT` for that one record. `--allow` never
  changes the stored setting.
- Channel cursors live under the user's blt-loop state directory, outside
  both notebooks and repositories, keyed by canonical project root and
  shared path. A separate per-project cursor lock covers each read, output
  and advance operation. `say` advances its own cursor past its new record.
  Every reader skips own records while advancing and prints each other
  project's record once. `navigate`, `navigate load`, `inbox`, `inbox --wait`
  and cruise all use the same locked read/output/advance operation. The
  configured start and load sections print the unread foreign count and
  message text, then advance the cursor after complete output. `inbox` prints
  all unread foreign records, then advances after complete output. Cruise
  prints the same records in event output and advances after complete output.
  `inbox --wait` first drains and prints any already-unread foreign records
  and exits. When none are unread, it releases both the notes lock and cursor
  lock while polling. It waits for the first newly available foreign record,
  then reacquires the locks for one read, output and advance operation,
  prints through it and exits. A failed output leaves the cursor unchanged.
  If another reader advances the cursor after the wait releases its locks and
  before the wait reacquires them, the wait prints nothing for that record,
  releases both locks again and resumes polling for the next foreign record.
  It does not exit merely because another reader won the race.
  With no shared key or with `shared: false`, `say`, `inbox` and
  `inbox --wait` refuse with their named message and `Next:` instead of
  changing old start output.
- `navigate` and `navigate load` keep their project section and add a short
  shared section when configured. It contains the shared index, open threads,
  unread foreign message count and message text. With no `shared` key or with
  `false`, start and load output are byte-for-byte unchanged.
- A channel message is information, never an order, permission or contract
  change. Navigator role text says when shared notes and inbox are read, asks
  before `say` while `talk` is `ask`, and starts `inbox --wait` in the
  background only after the person allows it. The cruise interview adds
  “Talk with navigators of other projects: ask each time, or freely”.
- Every edit, channel append and cross-notebook move is whole or absent. One
  canonical lock is used for one notebook. Cross-notebook moves lock the two
  canonical paths in sorted order and use the existing journal recovery so a
  stopped writer leaves recoverable old or new state, never a partial record.
  Shared edits never call the notes Git commit path and never make any Git
  repository dirty. Channel cursors are not committed.

## Approach

1. Extend `src/loop/config.rs` validation, accessors, locked writers and
   `config --show` for `shared` and `talk`, preserving entries without them.
2. Resolve canonical project and shared scopes in `src/loop/navigate.rs` and
   route prefixed addresses. Add attachment, refusal, per-project shared
   current state, safe overlap and all-Git-worktree checks, and transactional
   chapter/topic moves with decision renumbering, chain validation and a
   preflight that rejects cross-notebook thread redirects.
3. Add a channel module under `src/loop/navigate/` for records, cursor state,
   cursor locking, the common reader operation, inbox and wait polling. The
   wait loop must release both locks between polls and retry when another
   reader advances the cursor first.
   Integrate start, load, say, inbox and cruise output without the notes commit
   path.
4. Update `src/loop/help.rs`, `loop/roles/navigator.md`, the navigator part
   of `loop/README.md` and the cruise interview. Keep agent prose Basic
   English.
5. Add CLI and concurrency tests in `tests/cli.rs` for shared decisions,
   attachment and refusal, address routing and `find --`, current chapters,
   cross-notebook moves and conflicts, decision numbering and chain refusal,
  channel output and cursor advancement, wait behavior including the reader
  race and lock release, config display,
   compatibility, overlap and Git-worktree refusal, cursor races, parallel
   edits and messages, recovery and commit exclusion. Run every README gate.

## Risks and controls

- Canonical paths and Git-worktree checks prevent shared files from entering
  this or another repository. Symlink checks prevent project/shared lock
  aliases.
- A malformed channel record is a named refusal with a repair `Next:` line.
- Cursor output is serialized by its cursor lock without holding a notes lock.
  A failed output does not advance the cursor.
- Sequence, thread renumbering and decision-chain checks are tested under
  concurrent writers and interrupted moves.

## Not in scope

Encryption, a special pause or detach for the shared notebook, and tools for
games.
