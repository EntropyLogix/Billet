# Audit: lead, B277, round 01

Code: matches the handoff (fingerprint checked by blt-loop).
Other auditor reports: none.

## Verdict

changes needed

## Findings

### lead-1 (P3, normal use) The new rule names only a project's notes
Place: `loop/README.md:810-814` (Navigator section).
The text says "a project's navigator notes". Shared notes (`blt-loop navigate shared DIR`, README 816-835) have the same numbers, state file and channel (`navigate inbox`), so two machines give the same Git conflicts there. The navigator note on B277 asks this. The issue says "navigator notes" with no limit to the project notes.
Reproduce: `git diff main -- loop/README.md`; read the new paragraph and the shared paragraph below it.
Expected: the rule and the handover cover project notes and shared notes (say shared notes in the same text), with one meaning.

## Verified claims
- Diff is only `loop/README.md`, 6 lines added: read with `git diff main`.
- One writer rule, handover (stop, commit, push; pull, start), and locks/`inbox --wait` one machine only: all present in the text. Checked by reading.
- `git diff main --check`: clean.
- Gates (fmt, clippy, tests): not rerun; the change is one Markdown file, no code can differ.
- Edge cases (missing files, failing tool, parallel work, submodules, OS, rerun): not used here, because the change is documentation only.
- Mutants: not used here, because points about text need none.
- Contract notes: none listed; none missing.

## Not verified
- Nothing.
