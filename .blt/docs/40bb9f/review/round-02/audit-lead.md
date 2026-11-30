# Audit: B21, round 02 (lead)

## Verdict

changes needed — D1–D4 z rundy 01 wykonane; cztery ustalenia P3.

## Code state

Zainstalowany crew (sprzed B21) pokazał `WARNING: CHANGED since the handoff`, bo liczy fingerprint w Root (`main` ma już `f5bd3c1` i `5b67e2a`). Crew z worktree (`/config/workspace/Billet-b21/crew/bin/crew status B21`) pokazuje `Worktree: /config/workspace/Billet-b21 (branch b21-crew-worktrees)` i `Code: matches the handoff (HEAD 24f98a8a… diff e69de29bb2d1 untracked e69de29bb2d1)` — kod jest zacommitowany na branchu jako `24f98a8`. Ten sam wynik na początku i na końcu audytu.

## Findings

### lead-1 (P3) Test D1 ustawia `ROOT` na prawdziwy `/tmp`

- Where: `tests/cli.rs:6309` i `:6351` (`crew_with_root(…, Some(Path::new("/tmp")))`).
- Problem: przy regresji D1 crew uwierzy odziedziczonemu `ROOT=/tmp` i zapisze w `/tmp` maszyny, poza katalogiem testu. Zaobserwowane w tym audycie: mutant przywracający odziedziczone `ROOT` utworzył `/tmp/.blt/docs/<key>/review/round-01/handoff.md`; potem pełna suita w worktree dawała 37 niepowodzeń (`partial .blt registry at .blt`), bo katalogi testów leżą w `/tmp/billet-tests/` pod tym `/tmp/.blt`. Artefakt usunąłem; po usunięciu suita przechodzi.
- Reproduce: w kopii repo (świeży build) usunąć `ROOT=` z inicjalizacji zmiennych w `crew/bin/crew` i uruchomić `cargo test --locked --test cli crew_linked_worktree` → powstaje `/tmp/.blt`.
- Expected: `ROOT` w teście wskazuje katalog wewnątrz katalogu testu (np. przynętę z własnym `.blt`), tak że regresja kończy się niepowodzeniem tego testu i niczego nie zapisuje poza katalogiem testu.

### lead-2 (P3) Komentarze w `crew/bin/crew` łamią zasadę z `AGENTS.md`

- Where: `crew/bin/crew` — 10 dodanych linii komentarzy (`# Sets ROOT …`, `# The worktree holding the code …`, `# Records in the handoff …`).
- Problem: `AGENTS.md` (commit `f5bd3c1`, po oddaniu rundy 02) mówi: „No comments in code, except for an external constraint the code cannot express.” Te komentarze opisują działanie kodu.
- Reproduce: `git diff main...HEAD -- crew/bin/crew | grep -E '^\+\s*#[^!]'`.
- Expected: bez komentarzy; to, co mówiły, wyrażone nazwami funkcji i testami.

### lead-3 (P3) Akapit o worktree sklejony w README z akapitem o Antigravity

- Where: `README.md`, sekcja „Optional: blt-crew”, po linii „In Google Antigravity (`agy`), start a role with `/blt-crew dev ID`.”
- Problem: nowy akapit zaczyna się w następnej linii bez pustej linii, więc w Markdownie oba tematy tworzą jeden akapit.
- Reproduce: `git diff main...HEAD -- README.md`.
- Expected: pusta linia między akapitami.

### lead-4 (P3) Niezacommitowana zmiana w kopii rejestru na branchu

- Where: `/config/workspace/Billet-b21/.blt/open/40bb9f.md` (`git status` → ` M`).
- Problem: kopia rejestru w worktree ma claim B21 z 18:17 UTC (`status: claimed`, `assignee: "dev"`, `claim_id`), pozostałość sprzed poprawki. Nie jest w commicie, ale łatwo ją zacommitować, a `crew/README.md` każe trzymać `.blt` poza commitami brancha.
- Reproduce: `git -C /config/workspace/Billet-b21 diff .blt/open/40bb9f.md`.
- Expected: worktree bez zmian w `.blt` (`git status --short .blt` pusty).

## Verified claims

- Bramki w `/config/workspace/Billet-b21`: `cargo test --locked` → 11 + 46 passed (po usunięciu mojego artefaktu `/tmp/.blt`); `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -- -D warnings` → bez ostrzeżeń.
- D1: sonda `ROOT=/tmp crew/bin/crew status B21` w worktree → `Issue: B21 (review, dev)` i zapisany worktree (stan z rejestru main). Mutant „bez zerowania `ROOT`” zabity przez `crew_linked_worktree`.
- D2: mutanty „brak ostrzeżenia o nieistniejącym worktree” i „brak odmowy dla bare” zabite przez `crew_linked_worktree` (kopia ze świeżym buildem; przebieg kontrolny 4 passed).
- D3: `git diff -U0 main...HEAD -- crew/roles/ | grep '^+[^+]' | awk 'length($0)-1 > 76'` → brak wyników; lista „While you work” w `dev.md` bez pustej linii.
- D4: branch zrebase'owany (`24f98a8`); `git merge-tree --write-tree main HEAD` z obecnym `main` (`5b67e2a`) → bez konfliktów; obie treści w README zachowane (5 wystąpień „Antigravity” jak w `main`).
- Kontrakt: mutanty „brak przekierowania”, „`blt` bez `cd Root`”, „fingerprint w Root” zabite przez `crew_linked_worktree`.

## Not verified

- Nic.
