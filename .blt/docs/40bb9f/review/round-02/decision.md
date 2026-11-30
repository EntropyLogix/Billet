# Decision: B21, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Test D1 nie może pisać poza katalogiem testu

- Change: w `crew_linked_worktree` ustaw odziedziczone `ROOT` na katalog wewnątrz katalogu testu (np. przynętę z własnym `.blt`) zamiast `/tmp`, tak by regresja nie zapisywała niczego poza katalogiem testu.
- Where: `tests/cli.rs:6309` i `:6351` (`crew_with_root(…, Some(Path::new("/tmp")))`).
- Done when: w kopii repo zbudowanej od zera mutant usuwający `ROOT=` z inicjalizacji zmiennych w `crew/bin/crew` powoduje niepowodzenie `crew_linked_worktree`, a po tym przebiegu `/tmp/.blt` nie istnieje i przynęta jest nietknięta poza tym, co test sprawdza.

### D2 (P3) Bez komentarzy w `crew/bin/crew`

- Change: usuń komentarze dodane w `crew/bin/crew` (`# Sets ROOT …`, `# The worktree holding the code …`, `# Records in the handoff …`); to, co mówiły, wyraź nazwami. `AGENTS.md`: „No comments in code, except for an external constraint the code cannot express.”
- Where: `crew/bin/crew`.
- Done when: `git diff main...HEAD -- crew/bin/crew | grep -E '^\+\s*#[^!]'` nic nie wypisuje, a bramki przechodzą.

### D3 (P3) Pusta linia przed akapitem o worktree w README

- Change: oddziel pustą linią akapit „With linked git worktrees …” od zdania o Antigravity.
- Where: `README.md`, sekcja „Optional: blt-crew”.
- Done when: `git diff main...HEAD -- README.md` pokazuje pustą linię między tymi akapitami.

### D4 (P3) Worktree bez zmian w `.blt`

- Change: cofnij niezacommitowaną zmianę w kopii rejestru `.blt/open/40bb9f.md` w worktree (pozostałość claimu z 18:17 UTC).
- Where: `/config/workspace/Billet-b21/.blt/`.
- Done when: `git -C /config/workspace/Billet-b21 status --short .blt` nic nie wypisuje.

### D5 Rebase na obecny `main` przed oddaniem

- Change: zrób `git rebase main` brancha przed oddaniem rundy 03 (`main` ma po poprzednim rebase `f5bd3c1` i `5b67e2a`; `git merge-tree` nie pokazuje konfliktów).
- Where: worktree `/config/workspace/Billet-b21`.
- Done when: `main` jest przodkiem `HEAD`, bramki przechodzą na zrebase'owanym kodzie, a handoff rundy 03 ma fingerprint po rebase.

## Rejected points

| Point | Reason |
| --- | --- |
| — | Brak innych raportów w rundzie 02; wszystkie punkty raportu prowadzącego potwierdzone (lead-1 mutantem i zaobserwowanym `/tmp/.blt`, lead-2–lead-4 odczytem). |

## Decided by the person

- Zasada „bez komentarzy w kodzie” (wpisana do `AGENTS.md` w `f5bd3c1`) obowiązuje także zmiany B21 (→ D2).

## Sources

- `.blt/docs/40bb9f/review/round-02/audit-lead.md` — lead-1 → D1, lead-2 → D2, lead-3 → D3, lead-4 → D4; D5 jak D4 z rundy 01, bo `main` przesunął się po rebase. D1–D4 z rundy 01 sprawdzone i wykonane.
