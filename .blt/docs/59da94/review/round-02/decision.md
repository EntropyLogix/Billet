# Decision: B20, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Test kolejności kaskady przy ≥10 podzadaniach

- Change: kod `subtree` w `src/commands.rs` jest poprawny i zostaje bez zmian. Dodaj test, w którym rodzic ma na jednym poziomie co najmniej 10 podzadań (np. 11 `proposed`), i sprawdź dokładne wyjście `blt approve` rodzica w kolejności drzewa (`… B1.9`, `B1.10`, `B1.11`), a następnie dokładne wyjście `blt revise` tego rodzica w tej samej kolejności.
- Where: `tests/cli.rs` — nowy przypadek w `subtasks_inherit_their_parents_approval` albo osobny test obok niego.
- Done when: mutant zamieniający w `subtree` (`src/commands.rs:2478`) `.map(|n| n.parse::<u64>().unwrap_or(u64::MAX))` na `.map(|n| n.to_string())` (porządek leksykograficny) powoduje niepowodzenie testu, a bez mutanta test przechodzi.

### D2 (P3) Zawinięcie akapitu w SPEC.md

- Change: zawiń akapit o `approve`/`revise` tak, by linia `  unchanged. Both` nie była ucięta; treść bez zmian.
- Where: `SPEC.md:134`–`142`.
- Done when: `sed -n 130,145p SPEC.md` pokazuje akapit zawinięty jak sąsiednie, a `git diff` względem rundy 02 zmienia w SPEC.md tylko układ linii tego akapitu.

## Rejected points

| Point | Reason |
| --- | --- |
| — | Brak raportów innych audytorów w rundzie 02; oba punkty raportu prowadzącego potwierdzone (lead-1 mutantem, lead-2 odczytem pliku). |

## Decided by the person

Brak punktów dla osoby: żadne ustalenie nie zmienia kontraktu ani zakresu.

## Sources

- `.blt/docs/59da94/review/round-02/audit-lead.md` — lead-1 → D1, lead-2 → D2. D1–D3 z rundy 01 sprawdzone i wykonane.
