# Handoff: B20, round 03

## Summary

Wdrożone D1 i D2 z decyzji rundy 02. Kolejność kaskady przy co najmniej 10 podzadaniach na jednym poziomie jest teraz chroniona testem; akapit o `approve`/`revise` w SPEC jest poprawnie zawinięty. Kod produkcyjny bez zmian.

## Changes

- D1: `tests/cli.rs:620`–`639` — w `subtasks_inherit_their_parents_approval` rodzic `proposed` z 11 podzadaniami `proposed` na jednym poziomie. Oczekiwane wyjście jest budowane wprost w kolejności `<rodzic>`, `.1` … `.11` (bez helpera sortującego). Test sprawdza dokładne wyjście `blt approve` rodzica, a potem dokładne wyjście `blt revise` tego rodzica. `src/commands.rs` bez zmian.
- D2: `SPEC.md:136`–`141` — akapit o `approve`/`revise` zawinięty do pełnej szerokości od linii `unchanged. Both commands …`; treść bez zmian.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: dokładne wyjście `approve` w kolejności drzewa (`… .9`, `.10`, `.11`) | tests/cli.rs:630 |
| D1: dokładne wyjście `revise` w tej samej kolejności | tests/cli.rs:635 |
| D1: mutant z kryterium | w kopii repo zamiana w `subtree` (`src/commands.rs:2478`) `.map(\|n\| n.parse::<u64>().unwrap_or(u64::MAX))` na `.map(\|n\| n.to_string())` → zabity przez `subtasks_inherit_their_parents_approval`; bez mutanta test przechodzi |
| D2: zawinięcie | `sed -n 130,145p SPEC.md` — akapit zawinięty jak sąsiednie; zmiana względem rundy 02 dotyczy tylko układu linii od `unchanged. Both` do końca akapitu, słowa bez zmian |

## Checks run

- `cargo test` → 11 + 43 testy, wszystkie przechodzą.
- `cargo fmt --all -- --check` → czysto.
- `cargo clippy --locked --all-targets -- -D warnings` → bez ostrzeżeń.

## Disputed

Brak.

## Unrelated problems recorded

Brak nowych.

Fingerprint: HEAD 8da731737ad7eef303ac0363d04019b4e67b7dcb diff 4186a8933985 untracked 3896ead207a5
