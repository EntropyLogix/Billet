# Audit: B37, round 02 (lead)

## Verdict

changes needed

## Code state

Linia `Code:` z crew: „matches the handoff” (HEAD 16b447e8d8d8fd1166daa7e2df3dd25916b45758 diff e69de29bb2d1 untracked e69de29bb2d1). Audytowany worktree: `/config/workspace/Billet-b37`, gałąź `b37-crew-basic-english`, jeden commit 16b447e na 737fd80 (`main`). Kod czytany jako `git diff main...HEAD`.

## Findings

### lead-1 (P2) Instrukcja odcisku w dev.md zgubiła „zastąp” i przeczy sama sobie

- Where: `crew/roles/dev.md:45-47` (krok 3 w **Hand over**).
- Problem: Na `main` (`crew/roles/dev.md:50-54`) tekst mówi: „replace the text after `Fingerprint:` in the handoff with its output. Keep `Fingerprint:` at the start of that line”. Nowy tekst: „put its output after `Fingerprint:` in the handoff. Keep that line, and the `Worktree:` and `Branch:` lines above it, as crew wrote them”. Zniknęło „zastąp tekst”, a „Keep that line … as crew wrote them” każe zostawić linię `Fingerprint:` bez zmian, choć właśnie trzeba w niej wpisać wynik. Szablon `crew/templates/handoff.md:18` ma po `Fingerprint:` tekst zastępczy („as the last step, run …”), więc dosłowne „put its output after” zostawia ten tekst przed wynikiem. To łamie punkt 2 kontraktu (znaczenie i reguły bez zmian, linie czytane przez crew bez zmian).
- Reproduce: `git show main:crew/roles/dev.md | sed -n 50,54p` i `sed -n 44,47p crew/roles/dev.md`. Sonda: crew czyta odcisk przez `grep '^Fingerprint: HEAD '` (`crew/bin/crew:360`, `:1089`); linia `Fingerprint: as the last step, run … put its output here HEAD 16b4 …` nie przechodzi tego wzorca (wynik sondy: „NOT read”), linia `Fingerprint: HEAD 16b4 …` przechodzi.
- Expected: Tekst jasno mówi, że wynik `{{CREW}} fingerprint` zastępuje cały tekst po `Fingerprint:`, że `Fingerprint:` zostaje na początku linii, oraz że linie `Worktree:` i `Branch:` zostają takie, jak zapisał je crew. Tekst nadal krótszy niż na `main` (dev.md 540 słów).

### lead-2 (P2) `crew/roles/config.md` nie został skrócony

- Where: `crew/roles/config.md` (cały plik).
- Problem: Punkt 1 kontraktu obejmuje `crew/roles/*.md` poza `closer*.md` i wymaga, by tekst każdej roli był krótszy. `config.md` (rola configurator, dodana w caf636a o 18:43, po napisaniu kontraktu o 16:51) ma 365 słów na `main` i 365 w HEAD. Plik jest już napisany w podobnym prostym stylu co teksty closera.
- Reproduce: `git show main:crew/roles/config.md | wc -w` → 365; `wc -w < crew/roles/config.md` → 365; `git log --format='%h %ci' -- crew/roles/config.md` → caf636a 2026-11-30 18:43.
- Expected: Decyzja osoby: albo `config.md` też jest skrócony, albo kontrakt wyłącza go jak `closer*.md`.

## Verified claims

- Bramki (uruchomione w worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0, wyniki 11, 0, 112, 0 passed, 0 failed. Zgadza się z handoffem.
- Poprzednia decyzja: D1 zrobione — `crew/roles/common.md:3-5` „Write every message to the person, and every crew document, in the language …”. D2 zrobione — `crew/roles/dev.md:17-18` (sekcja **Large work**) „Continue if the person says so.”. D3 zrobione — `crew/roles/designer.md` **Add to the contract** „Keep every decision in one place: if an architecture document exists, do not repeat or change its decisions.”; `crew_review_loop` przechodzi w pełnym zestawie.
- Rebase: `git log` pokazuje 16b447e na 737fd80; diff względem `main` zmienia tylko `crew/`; brak znaczników konfliktu (przegląd diffu). „Never start a role (`designer`, `architect`, `dev`, `audit`, `close`, `config`) yourself.” jest w `crew/SKILL.md` jak na `main`.
- Punkt 1 (długość): słowa `main` → HEAD: SKILL.md 345→339, architect 379→367, auditing 476→425, audit 89→80, common 411→397, designer 342→322, dev 540→463, lead 410→376; `closer*.md` bez zmian (`git diff --quiet main HEAD -- crew/roles/closer*.md` exit 0); config.md patrz lead-2. Opis SKILL.md kończy się `Syntax: …` z formami `argument-hint` (diff).
- Punkt 2 (placeholdery, kod, nagłówki): skrypt porównał dla każdego pliku zbiór `{{…}}`, zbiór fragmentów w backtickach i linie `#` między `main` a HEAD. Jedyna różnica: dev.md ma o jedno wystąpienie `{{ID}}` mniej (ten sam placeholder nadal jest). Testy w `tests/` nie zmienione, a przechodzą, więc zdania porównywane przez testy zostały. Znaleziona zmiana znaczenia: lead-1.
- Punkt 3: `crew/roles/auditing.md`, **Mutants**: wybór punktów, warunek „new or changed test … costs much”, brak mutantów dla tekstu/dokumentów/konfiguracji i punktów sprawdzonych sondą, tylko testy danego punktu, lista punktów z mutantami i bez. Reguła dla każdego audytu, także lead („These rules are for every audit, the lead's own audit included.”); `lead.md` krok 1 nadal „Audit by the rules above”.
- Punkt 4: `crew/roles/common.md`, **Tool output**: ciche wyjście, tylko błędy, diff względem bazy, całe pliki tylko gdy diff nie wystarcza. Wspólne dla wszystkich ról.
- Punkt 5: `crew/README.md:197-202` opisuje punkty 3 i 4.
- Mutanty (kopia repozytorium w katalogu tymczasowym, tylko `cargo test --locked --quiet --test cli crew_`, kopia usunięta):
  - M1 usunięcie `Syntax: …` z opisu SKILL.md (punkt 1): zabity.
  - M3 `{{DECISION}}` → `{{DECISON}}` w dev.md (punkt 2): zabity.
  - M4 zmiana komendy `rework … --reason` w lead.md (punkt 2): zabity.
  - M2 dodatkowe zdanie w closer.md (punkt 1, closer bez zmian), M5 powrót do pełnego zestawu testów w regule mutantów (punkt 3), M6 usunięcie reguły **Tool output** (punkt 4), M7 usunięcie akapitu README (punkt 5), M8 inne słowo werdyktu w audit.md (punkt 2), M9 inny nagłówek szablonu handoff (punkt 2): przeżyły. To punkty tekstowe; sprawdziłem je bezpośrednio diffem i skryptem porównującym, co punkt 3 kontraktu uznaje za wystarczające. Nie zgłaszam ich jako błędów.

## Not verified

- Czy nowe teksty działają tak samo w praktyce na innych modelach (np. czy agent dev poprawnie wypełnia `Fingerprint:` po zmianie z lead-1). Potwierdziłaby to runda z nowymi tekstami zainstalowanymi przez `crew/install.sh`; ta sesja używa starych tekstów z `~/.claude/skills/blt-crew`.
