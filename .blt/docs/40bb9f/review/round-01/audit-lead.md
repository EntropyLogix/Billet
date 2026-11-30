# Audit: B21, round 01 (lead)

## Verdict

changes needed — jedno ustalenie P2 i dwa P3; pozostałe punkty kontraktu potwierdzone i chronione testami.

## Code state

Zainstalowany crew (sprzed B21) w nagłówku roli pokazał `WARNING: CHANGED since the handoff`, bo liczy fingerprint w Root (`/config/workspace/Billet`, gdzie jest już commit B16 `6a8cbb3`). To dokładnie zachowanie, które B21 naprawia, a nie zmiana kodu. Crew z worktree (`/config/workspace/Billet-b21/crew/bin/crew status B21`, uruchomiony w main checkoucie) pokazuje `Worktree: /config/workspace/Billet-b21 (branch b21-crew-worktrees)` i `Code: matches the handoff (HEAD 2aa98818… diff 6c3ca15fd658 untracked e69de29bb2d1)`. Audytowałem kod w tym worktree.

## Findings

### lead-1 (P2) Odziedziczona zmienna `ROOT` wyłącza przekierowanie i crew używa kopii rejestru z brancha

- Where: `crew/bin/crew`, `locate` (`[ -n "${ROOT:-}" ] && return 0`); `ROOT` nie jest zerowany przed pierwszym `locate`.
- Problem: jeśli w środowisku jest ustawiona zmienna `ROOT` (popularna nazwa), `locate` kończy się od razu: crew nie wyznacza głównego checkoutu, nie wchodzi do niego i nie ustawia `BLT`, więc `blt show` czyta `.blt` z bieżącego katalogu — w worktree kopię brancha. Kontrakt: crew w linked worktree nie używa kopii rejestru z worktree.
- Reproduce: `cd /config/workspace/Billet-b21 && ROOT=/tmp /config/workspace/Billet-b21/crew/bin/crew status B21` → `Issue: B21 (open)`, `No review rounds yet.`, `Next: blt-crew dev B21`; bez `ROOT` w środowisku → `Issue: B21 (review, dev)` z rundą 01.
- Expected: wartość `ROOT` (i innych wewnętrznych zmiennych crew) ze środowiska nie wpływa na wybór rejestru; z ustawionym `ROOT` crew w worktree pokazuje rejestr głównego checkoutu, a test to sprawdza.

### lead-2 (P3) Ostrzeżenie o nieistniejącym worktree i odmowa dla repozytorium bare nie są chronione testem

- Where: `crew/bin/crew`, `code_state` (`if [ ! -d "$code_dir" ]`) i `locate` (`grep -qx bare && refuse …`); `tests/cli.rs`.
- Problem: oba zachowania są zaimplementowane i opisane w handoffie (bare tylko sondą ręczną), ale mutanty je usuwające przechodzą całą suitę crew.
- Reproduce: w kopii repo (bez skopiowanego `target`, świeży build) zamiana `if [ ! -d "$code_dir" ]; then` na `if false; then` → `cargo test --locked --test cli crew` 4 passed; zamiana `grep -qx bare &&` na `grep -qx nevermatches &&` → 4 passed.
- Expected: testy: (a) handoff z `Worktree:` wskazującym nieistniejący katalog daje w nagłówku audytora i w `status` linię `WARNING: the recorded worktree … does not exist.`; (b) crew w linked worktree repozytorium bare odmawia z kodem 2 i komunikatem o braku głównego checkoutu. Oba mutanty giną.

### lead-3 (P3) Zawijanie linii w rolach po podstawieniu `{{BLT}}`

- Where: `crew/roles/dev.md` (krok „Subtasks”: linia z `{{BLT}} note` i `{{BLT}} unclaim`, 83 znaki; pusta linia między pierwszym a drugim punktem listy „While you work”), `crew/roles/auditing.md` (punkt „Code state”, linia 81 znaków), oraz akapity wydłużone podstawieniem w `architect.md`, `designer.md`, `splitting.md` (79–80 znaków).
- Problem: zmienione akapity są szersze niż sąsiednie, a lista w `dev.md` ma pustą linię, której nie ma w pozostałych listach ról.
- Reproduce: `git diff -U0 main -- crew/roles/ | grep '^+[^+]' | awk 'length($0)-1 > 78'`; `sed -n 34,42p crew/roles/dev.md`.
- Expected: zmienione akapity zawinięte jak sąsiednie, lista bez pustej linii; treść bez zmian. Linia `Fingerprint:` w `crew/templates/handoff.md` zostaje jednoliniowa (crew ją czyta).

## Verified claims

- Bramki w `/config/workspace/Billet-b21`: `cargo test --locked` → 11 + 44 passed; `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -- -D warnings` → bez ostrzeżeń.
- Mutanty `crew/bin/crew` w kopii repo ze świeżym buildem (`cargo test --locked --test cli crew`; przebieg kontrolny: 4 passed):
  - M1 brak przekierowania w linked worktree → zabity (`crew_linked_worktree`).
  - M2 `dev` nic nie zapisuje → zabity (`crew_linked_worktree`, `crew_review_loop`).
  - M3 fingerprint liczony w Root zamiast w zapisanym worktree → zabity (`crew_linked_worktree`).
  - M4 zmieniony kod zgłaszany jako zgodny → zabity (`crew_linked_worktree`, `crew_review_loop`).
  - M5 komendy `blt` bez `cd Root` → zabity (`crew_linked_worktree`).
  - M6 brak rejestru w main → użycie kopii z brancha → zabity (`crew_linked_worktree`).
  - M7 brak ostrzeżenia o nieistniejącym worktree → przeżył (lead-2).
  - M8 linia `Code:` w `status` w każdym statusie → zabity (`crew_review_loop`).
  - M9 brak odmowy dla repozytorium bare → przeżył (lead-2).
  - M10 `status` bez linii `Worktree:` → zabity (`crew_linked_worktree`).
  - M11 ponowny zapis zostawia starą linię `Worktree:` → zabity (`crew_linked_worktree`).
  - Uwaga: pierwszy przebieg tych mutantów na kopii ze skopiowanym `target` był nieważny — testy wołają crew przez `env!("CARGO_MANIFEST_DIR")`, więc bez przebudowy uruchamiały oryginalny skrypt z worktree; wyniki powyżej pochodzą z przebiegu ze świeżym buildem.
- Sondy (crew z worktree, rejestr w main checkoucie): `status` z podkatalogu worktree (`crew/roles`) → poprawny `Worktree:` i `Code: matches`; `dev B21` w statusie `review` → odmowa „code is frozen”, handoff bez zmian.
- Dokumentacja: `crew/README.md` `## Worktrees` i akapit w `README.md` opisują rejestr zawsze w main checkoucie, renderowanie `cd ROOT && blt`, zapis worktree i brancha, fingerprint w worktree, zalecaną nazwę `bN-short-slug` i drogę plików `.blt` do `main` — zgodnie z kontraktem.
- Wymaganie dodane przez osobę (każda komenda `blt` w instrukcjach ról jako `cd <Root> && blt …`): przeczytany diff ról; chronione mutantem M5.

## Not verified

- Integracja: branch odchodzi od `2aa9881`, a `main` ma już commit B16 `6a8cbb3`. `git merge-tree` worktree (WIP jako `git stash create`) z `main` daje konflikt treści w `README.md` (automatyczne scalenie `crew/README.md` i `tests/cli.rs`). To praca integracyjna, nie wada B21; nie sprawdzałem testów po rozwiązaniu konfliktu.
