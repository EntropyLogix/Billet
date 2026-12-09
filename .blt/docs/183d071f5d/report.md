# Report: Basic English and token check for 1.5.0 (B142)

Base: `v1.4.4..HEAD`.
Scope: `loop/SKILL.md` (whole file), and all files changed since `v1.4.4` in `loop/roles/*.md`, `loop/templates/*.md`, `src/instructions.rs`, `loop/bin/loop`, and `src/*.rs`.

Token count command (run in `/config/workspace/Billet-b142` for each `FILE`):

```sh
python3 -c 'import re, sys; t = open(sys.argv[1], encoding="utf-8").read(); print(len(re.findall(r"\w+|[^\w\s]", t)), len(t.encode("utf-8")))' FILE
```

## File counts

| File | Tokens before | Tokens after | Delta | Bytes before | Bytes after | Note |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `loop/SKILL.md` | 1315 | 1238 | -77 | 4576 | 4198 | shortened description and body |
| `loop/roles/architect.md` | 566 | 566 | 0 | 2231 | 2231 | unchanged (`--if-hash` only since `v1.4.4`) |
| `loop/roles/auditing.md` | 793 | 777 | -16 | 3419 | 3356 | tightened first-round list, fixed "kind" |
| `loop/roles/closer-branch.md` | 897 | 860 | -37 | 3255 | 3116 | tightened conflict steps, fixed referents |
| `loop/roles/closer-main.md` | 297 | 296 | -1 | 1076 | 1062 | fixed header referent and step 2 text |
| `loop/roles/closer.md` | 588 | 547 | -41 | 2219 | 2068 | tightened permission and stop rule |
| `loop/roles/config.md` | 1439 | 1437 | -2 | 5053 | 5044 | tightened new `receive` and `navigator` lines |
| `loop/roles/designer.md` | 620 | 620 | 0 | 2510 | 2510 | unchanged (`--if-hash` only since `v1.4.4`) |
| `loop/roles/dev.md` | 653 | 653 | 0 | 2395 | 2395 | unchanged (`--if-hash` only since `v1.4.4`) |
| `loop/roles/invoke-off.md` | 134 | 134 | 0 | 431 | 431 | unchanged (command list update only) |
| `loop/roles/invoke.md` | 722 | 702 | -20 | 2556 | 2463 | merged duplicate `navigate` rule |
| `loop/roles/lead.md` | 517 | 517 | 0 | 1869 | 1869 | unchanged (`--if-hash` only since `v1.4.4`) |
| `loop/roles/navigator.md` | 1161 | 1058 | -103 | 4688 | 4210 | Basic English pass, fixed chapter prefix rule |
| `loop/roles/receive-audit.md` | 263 | 246 | -17 | 1086 | 1006 | Basic English pass, fixed 500-char target |
| `loop/roles/supervisor.md` | 1615 | 1610 | -5 | 6050 | 6040 | tightened new preparation and report lines |
| `loop/templates/audit.md` | 78 | 78 | 0 | 250 | 250 | unchanged (one field line added) |
| `src/instructions.rs` | 1549 | 1549 | 0 | 5778 | 5778 | unchanged (`--if-hash` only since `v1.4.4`) |
| `src/check.rs` | 6262 | 6262 | 0 | 29696 | 29696 | unchanged (`NumberGap` text already clear) |
| `src/commands.rs` | 29697 | 29697 | 0 | 109265 | 109265 | unchanged (`--if-hash` rename only) |
| `src/mcp.rs` | 3622 | 3622 | 0 | 13100 | 13100 | unchanged (no agent text change) |
| `src/names.rs` | 877 | 877 | 0 | 3293 | 3293 | unchanged (no agent text) |
| `src/store.rs` | 11062 | 11062 | 0 | 39941 | 39941 | unchanged (no agent text change) |
| `src/text.rs` | 3830 | 3830 | 0 | 14634 | 14634 | unchanged (`--if-hash` text already clear) |
| `loop/bin/loop` | 128064 | 128057 | -7 | 457014 | 456984 | tightened 1.5.0 `usage()` lines |
| **Total** | **196621** | **196295** | **-326** | **716385** | **714940** | **no file grew** |

## Sentences with two meanings fixed

| Where | Before | Two meanings | After |
| --- | --- | --- | --- |
| `loop/roles/navigator.md` | `When the notes have chapters, give the chapter of the talk in every command (CHAPTER.TOPIC and CHAPTER.T3), even for general.` | Could mean every `navigate` command (`use`, `chapter`, `make`, `place`) takes a chapter prefix, or only topic and thread commands. | `When the notes have chapters, name the chapter in every topic or thread command (CHAPTER.TOPIC, CHAPTER.T3), even for general.` |
| `loop/roles/receive-audit.md` | `Keep the note under 500 characters in all.` | "the note" could mean the whole output or one finding's three strings. | `keep each finding's three strings under 500 characters in all.` |
| `loop/roles/auditing.md` | `First round (Round kind: in the header): check each kind below.` | "kind" also named `Round kind:` and each finding's `Kind:`. | `First round (Round kind: in the header): check each case below.` |
| `loop/roles/closer.md` | `allows, for this issue only, the steps below: ... Do not ask the person before these steps; the conflict fix still needs the person's yes in this session.` | "these steps" covered both normal and conflict-fix steps before adding an exception. | `allows, for this issue only, the steps below without asking: ... With the person's yes in this session for a conflict fix, this also allows ...` |
| `loop/roles/closer-branch.md` | `At each stop, before editing or staging...` and `do the check above before you fix it.` | "each stop" could mean any closer stop; "the check above" could mean `--check-base` or the gitlink check. | `At each rebase conflict, before editing or staging...` and `run the gitlink check above first.` |
| `loop/roles/closer-main.md` | `run the Save the pass command from this check. ... If finish asks for a new gate run, start again with {{CLOSE_COMMAND}}.` | `closer-main.md` has no check step (the command is in the header), and "finish" had no clear link to step 2. | `run the header's Save the pass command. ... If step 2 asks to run gates again, run {{CLOSE_COMMAND}} again.` |
| `loop/bin/loop` (`usage()`) | `give new numbers to issues only in this fork` | "only in this fork" could modify "give" or "issues". | `give new numbers to fork-only issues` |
