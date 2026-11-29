# Audit: B20, round 03 (lead)

## Verdict

accepted — brak ustaleń; D1 i D2 z rundy 02 wykonane, każdy punkt kontraktu chroniony co najmniej jednym zabitym mutantem.

## Code state

`Code:` z crew: matches the handoff (HEAD 8da731737ad7eef303ac0363d04019b4e67b7dcb diff 4186a8933985 untracked 3896ead207a5).

## Findings

Brak.

## Verified claims

- Bramki (uruchomione w worktree): `cargo fmt --all -- --check` → kod 0; `cargo clippy --locked --all-targets -- -D warnings` → kod 0, bez ostrzeżeń; `cargo test` → 11 + 43 passed.
- D1 (rundy 02): `tests/cli.rs:620`–`639` — rodzic `proposed` z 11 podzadaniami `proposed`; oczekiwane wyjście budowane wprost jako `<rodzic>`, `.1` … `.11` (bez sortowania), dokładne porównanie wyjścia `approve` (tests/cli.rs:630) i `revise` (tests/cli.rs:635). Mutant O1 z kryterium (`.map(|n| n.to_string())` w `subtree`) → zabity przez `subtasks_inherit_their_parents_approval`. Dodatkowo O2 (odwrócona kolejność potomków) → zabity.
- D2 (rundy 02): `sed -n 120,145p SPEC.md` — akapit o `approve`/`revise` zawinięty do pełnej szerokości, bez uciętej linii. Żadna dodana linia w plikach `.md` (poza historią w `.blt/open/59da94.md`) nie przekracza 80 znaków (`git diff -U0 -- '*.md'` + `awk`).
- Kod produkcyjny: `git diff src/commands.rs` przeczytany w całości — `cmd_add` (dziedziczenie), `cmd_approve`/`cmd_revise` (kaskada, odmowa), `subtree`, `cascade`; zgodny z kontraktem i z opisem w SPEC.md.
- Mutanty (kopia repozytorium w ignorowanym `tmp/`, usunięta po audycie; `cargo test --test cli`):
  - `add`: A1 (dziedziczy tylko `open`), A2 (wpis `approved` bez rodzica), A3 (dziedziczy też pod `closed`) → zabite przez `subtasks_inherit_their_parents_approval`.
  - `approve`: P1 (brak kaskady) → zabity przez `subtasks_inherit_their_parents_approval`, `readiness_table`, `crew_review_loop`; P2 (wpis kaskady `approved` zamiast `approved via`) → zabity; P3 (wyjście tylko z rodzicem) → zabity.
  - `revise`: R1 (brak kaskady), R2 (`review` nie blokuje), R3 (`claimed` nie blokuje), R4 (odmowa wymienia tylko pierwszego), R5 (wpis kaskady bez powodu), R6 (zapis rodzica przed odmową — „nothing changes”) → zabite przez `subtasks_inherit_their_parents_approval`.
  - Tekst `blt start` / blok AGENTS: S1 (usunięcie zasady o nowym zakresie z `src/instructions.rs`) → zabity przez `start_covers_workflow_rules_in_order`.
  - crew: C1 (developer bez `splitting.md`), C2 (lead bez), C3 (designer/architekt bez) → zabite przez `crew_review_loop` (tests/cli.rs:5851–5855 — wytyczna u wszystkich ról poza audytorem).
- Dokumentacja: `grep -rniE "does not approve|approving a parent"` po README.md, SPEC.md, src, crew, AGENTS.md — brak starego stwierdzenia. README (sekcja o podzadaniach, przykład bez `--approved`) i SPEC.md:104–110, 123–143 opisują nowe reguły.
- crew: `crew/roles/splitting.md` zawiera kryteria z kontraktu jako dobrą praktykę („good practice where it helps, not an obligation”); `crew/roles/dev.md` — rozważenie przy czytaniu kontraktu, przed kodem, propozycja tylko gdy wytyczna pasuje; `crew/roles/lead.md` krok 4 — propozycja podziału zamiast kolejnej rundy i kontrola zakresu podzadań.
- Podzadania B20: `blt tree B20` — brak podzadań, nic do sprawdzenia pod kątem zakresu.

## Not verified

- Zachowanie po rzeczywistym przerwaniu w połowie kaskady (SPEC: „after an interruption the same command completes the rest”) — bez testu; potwierdziłoby je wstrzyknięcie błędu zapisu po pierwszym potomku i ponowne uruchomienie. Poza kontraktem B20, jak w rundzie 02.
