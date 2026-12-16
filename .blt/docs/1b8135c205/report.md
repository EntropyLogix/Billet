# Report: Basic English and token check for 1.5.2 (B176)

Base: `v1.5.1..HEAD`.
Scope: `loop/SKILL.md` (whole file), and all files changed since `v1.5.1` in `loop/roles/*.md`, `loop/templates/*.md` (none changed), `src/instructions.rs` (unchanged), `loop/README.md` (`## The loop` only, read by roles via `blt-loop flow`), and `src/*.rs`, `src/loop/**/*.rs`, `src/store/*.rs`.

Token count command (run in `/config/workspace/Billet-b176` for each `FILE`):

```sh
python3 -c 'import re, sys; t = open(sys.argv[1], encoding="utf-8").read(); print(len(re.findall(r"\w+|[^\w\s]", t)), len(t.encode("utf-8")))' FILE
```

## File counts

| File | Tokens before | Tokens after | Delta | Bytes before | Bytes after | Note |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `loop/SKILL.md` | 1300 | 1298 | -2 | 4374 | 4367 | fixed `invoke` output referent; wrapped `**Accept.**` |
| `loop/roles/closer.md` | 619 | 615 | -4 | 2316 | 2301 | fixed "In your report" and `` `close` `` |
| `loop/roles/dev.md` | 712 | 711 | -1 | 2649 | 2637 | fixed "Commit only work files" and extra "Before handing over" |
| `loop/roles/lead.md` | 569 | 569 | 0 | 2140 | 2125 | fixed Summary check and non-Basic-English words |
| `loop/roles/navigator.md` | 1502 | 1499 | -3 | 6042 | 6028 | fixed "on your own judgment", "without reading the notes", `remove` scope |
| `loop/README.md` | 18786 | 18785 | -1 | 75635 | 75631 | shortened `## The loop` (`accept` line) |
| `src/check.rs` | 6333 | 6333 | 0 | 30305 | 30305 | unchanged (gitattributes lines already clear) |
| `src/commands.rs` | 29857 | 29857 | 0 | 109321 | 109321 | unchanged (`init` help already clear) |
| `src/loop/accept.rs` | 6755 | 6754 | -1 | 24822 | 24809 | fixed "unresolved paths", "compute", "Prior evidence" |
| `src/loop/close.rs` | 17330 | 17330 | 0 | 73556 | 73556 | unchanged (refusal and `Next:` lines already clear) |
| `src/loop/close/git.rs` | 4652 | 4652 | 0 | 15523 | 15523 | unchanged (no agent text changed) |
| `src/loop/close/proof.rs` | 10405 | 10405 | 0 | 39791 | 39791 | unchanged (status text already clear) |
| `src/loop/config.rs` | 8520 | 8520 | 0 | 30470 | 30470 | unchanged (no agent text changed) |
| `src/loop/fingerprint.rs` | 2616 | 2616 | 0 | 9144 | 9144 | unchanged (untracked warning already clear) |
| `src/loop/issue.rs` | 7701 | 7701 | 0 | 26395 | 26395 | unchanged (no agent text changed) |
| `src/loop/main.rs` | 2252 | 2252 | 0 | 7314 | 7314 | unchanged (no agent text changed) |
| `src/loop/navigate.rs` | 16857 | 16857 | 0 | 59874 | 59874 | unchanged (`USAGE` and messages already clear) |
| `src/loop/navigate/batch.rs` | 14378 | 14378 | 0 | 59466 | 59466 | unchanged (internal IO error text) |
| `src/loop/navigate/edits.rs` | 13655 | 13655 | 0 | 53491 | 53491 | unchanged (output and error lines already clear) |
| `src/loop/navigate/model.rs` | 10382 | 10382 | 0 | 36093 | 36093 | unchanged (note format lines already clear) |
| `src/loop/navigate/views.rs` | 4813 | 4813 | 0 | 20282 | 20282 | unchanged (view lines already clear) |
| `src/loop/proposals.rs` | 1212 | 1212 | 0 | 4504 | 4504 | unchanged (`Proposals added:` already clear) |
| `src/loop/receive/contract.rs` | 7108 | 7108 | 0 | 29031 | 29031 | unchanged (no agent text changed) |
| `src/loop/report.rs` | 8259 | 8259 | 0 | 29088 | 29088 | unchanged (`Run of ...` line already clear) |
| `src/loop/report/proof.rs` | 4734 | 4734 | 0 | 16893 | 16893 | unchanged (no agent text changed) |
| `src/loop/review_role.rs` | 14929 | 14929 | 0 | 52662 | 52662 | unchanged (no agent text changed) |
| `src/loop/session_state.rs` | 5476 | 5476 | 0 | 20823 | 20823 | unchanged (no agent text changed) |
| `src/loop/skill.rs` | 15017 | 15017 | 0 | 59652 | 59652 | unchanged (alias text and errors already clear) |
| `src/loop/test_git.rs` | 356 | 356 | 0 | 1187 | 1187 | unchanged (test helper only) |
| `src/loop/text.rs` | 2645 | 2645 | 0 | 10235 | 10235 | unchanged (`USAGE` lines already clear) |
| `src/loop/version.rs` | 2004 | 2004 | 0 | 6515 | 6515 | unchanged (version warnings already clear) |
| `src/loop/work.rs` | 4171 | 4171 | 0 | 15865 | 15865 | unchanged (no agent text changed) |
| `src/store.rs` | 12555 | 12555 | 0 | 45894 | 45894 | unchanged (pending write errors already clear) |
| `src/store/review_write.rs` | 1770 | 1770 | 0 | 6233 | 6233 | unchanged (acceptance journal errors already clear) |
| **Total** | **260230** | **260218** | **-12** | **987585** | **987505** | **no file grew** |

## Sentences with two meanings fixed

| Where | Before | Two meanings | After |
| --- | --- | --- | --- |
| `loop/SKILL.md` | `When \`blt-loop invoke\` lets you, start the role the person asked for in words, as its output says.` | `its` sat next to `words` and `the role`, not `blt-loop invoke`. | `When \`blt-loop invoke\` lets you, follow it to start the role the person asked for in words.` |
| `loop/roles/closer.md` | `In your report, tell the person they can run ...` | Closer writes no report file (`common.md` forbids making other reports). | `Tell the person they can run ...` |
| `loop/roles/dev.md` | `Commit only work files.` | Could mean "commit work files before handing over", against line 8 ("Commit, push or tag only when the person asks."). | `keep only work files in the change;` |
| `loop/roles/lead.md` | `For handoffs starting \`Change after acceptance of round N\` ... Keep verdict rules.` | The handoff starts with `# Handoff:`, not `Change after...`; "Keep verdict rules." could mean keeping rules out of a file or using the same verdict rules. | `When Summary starts with \`Change after acceptance of round N\` ... Same verdict rules.` |
| `loop/roles/navigator.md` | `Write the closing summary so another session can go on without reading the notes.` | "the notes" could mean all notes (open notes included), not just the closed notes. | `Write a closing summary so another session can go on without reading the closed notes.` |
| `loop/roles/navigator.md` | `Close a chapter (\`close chapter CHAPTER SUMMARY\`) and run \`remove\` only when the person says so: a remove deletes the note for good, including its notes for a topic or chapter.` | "only when the person says so" could govern only `remove`; "its notes for a topic or chapter" had an unclear "its" referent. | `Only when the person says so, close a chapter (\`close chapter CHAPTER SUMMARY\`) or run \`remove\`: removing deletes the note for good, and all notes in that topic or chapter.` |
