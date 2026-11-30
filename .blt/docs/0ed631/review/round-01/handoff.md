# Handoff: B27, round 01

## Summary

Usunięte powtórzenia reguł w promptach crew. Reguły podziału na subtaski
są teraz tylko w `roles/splitting.md`, reguła językowa w `roles/common.md`
jest krótsza i ma ten sam sens, a `SKILL.md` ma jedną spójną regułę
językową. Akapity w `architect.md` i `designer.md` są przełamane na nowo.
Żadna reguła nie zmieniła znaczenia.

Kod jest w linked worktree `/config/workspace/Billet-b27` (branch
`b27-crew-prompt-dedup`, utworzony z `main` 1b271b3), bez commitów.
Zainstalowany crew jest sprzed B21, więc ten handoff nie ma linii
`Worktree:`. Rolę uruchomiłem z głównego checkoutu (`Root:`), a
fingerprint policzyłem w worktree. Audytor powinien czytać kod i liczyć
fingerprint w `/config/workspace/Billet-b27`.

## Changes

- `crew/roles/architect.md`, krok 5: zostało odesłanie do guideline'u
  podziału, reguła o dokumencie subtaska (dodaje szczegóły, nie zmienia
  decyzji przodka; decyzja w jednym miejscu) i `dep add` dla innej pracy,
  która musi być zrobiona wcześniej. Usunięte: tworzenie subtasków przez
  `blt add --parent` oraz „start jako proposal, zatwierdzane razem z
  {{ID}}” (oba w `splitting.md`, sekcje Approval i How). Kroki 4–6
  przełamane bez osieroconych słów.
- `crew/roles/designer.md`, krok 5: analogicznie; została reguła o
  dokumencie designu subtaska. Krok 6 przełamany.
- `crew/roles/dev.md`, punkt Subtasks: usunięte „they start `open`,
  because {{ID}} is approved” (Approval w `splitting.md`); zostało, kiedy
  programista proponuje podział i co robi potem (note, unclaim, pętla na
  subtaskach, powrót {{ID}}).
- `crew/roles/common.md`: akapit o języku z 7 zdań do 4. Ten sam sens:
  odpowiedzi (każda wiadomość) i dokumenty crew w języku opisu zgłoszenia,
  język osoby, gdy pisze w innym; komenda crew i angielskie instrukcje nie
  zmieniają języka; kod, komendy, identyfikatory, ścieżki i cytowany output
  bez zmian; nagłówki szablonu bez zmian, bez dodatkowych sekcji.
- `crew/SKILL.md`: „Present the output in the person's language” zastąpione
  „Translate the explanations into the language of your reply”, więc
  pokazywanie `status`/`flow` podlega tej samej regule co odpowiedzi
  (ostatni akapit `SKILL.md`).

Liczba słów: `common.md` 436 → 407, `architect.md` 368 → 336,
`designer.md` 388 → 362, `dev.md` 571 → 558, `SKILL.md` 327 → 329.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Reguły subtasków tylko w `splitting.md` | `grep -nE 'approved together\|start(s)? .?(open\|proposed\|as proposals)\|--parent\|dep add' crew/roles/*.md`: `--parent`, „approved together” i `open`/`proposed` tylko w `splitting.md`; `dep add` poza nim tylko w liście dozwolonych komend architekta i designera oraz w kroku 5 architekta (inna praca, która musi być zrobiona wcześniej). Każda rola ładuje `splitting.md` (`crew/bin/crew:445`, `:564`, `:645`), co sprawdza `tests/cli.rs:6235` |
| 2. Reguła językowa w `common.md` | `git diff main -- crew/roles/common.md`: wszystkie elementy starego akapitu obecne w nowym (wymienione w Changes) |
| 3. Spójna reguła w `SKILL.md` | `git diff main -- crew/SKILL.md`: jedyna reguła wyboru języka to ostatni akapit; sekcja status/flow odsyła do „language of your reply” |
| 4. Przełamanie akapitów | `awk 'length($0) < 20 && NF && $0 !~ /^#\|^- \|^\\\|/' crew/roles/architect.md crew/roles/designer.md`: zostały tylko końce akapitów („issue.”, „conversation.”, „ancestor.”, „and `{{BLT}} note`.”) i „6. **Finish.** Run” przed linią z długą komendą; żadnych osieroconych „its”, „done,”, „tell”, „the” |
| 5. Testy i bramki | `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked` w worktree: exit 0; 11 testów jednostkowych i 46 testów w `tests/cli.rs` przeszło. Testy tekstu promptów (`tests/cli.rs:6228–6243`) nie wymagały zmian |

## Checks run

- `cargo fmt --check`: OK
- `cargo clippy --all-targets --locked -- -D warnings`: OK
- `cargo test --locked`: 11 + 46 passed, 0 failed

## Disputed

Brak.

## Unrelated problems recorded

- B28 (proposal): `crew/README.md` opisuje regułę językową jako „in the
  person's language”, niezgodnie z `common.md` i `SKILL.md`. Poza zakresem
  B27, który obejmuje tylko prompty.

Fingerprint: HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff 9a5ebbf1cd3a untracked e69de29bb2d1
