# Questions: B286, architect

## Question

Adamie, przeczytałem kod `navigate save/load` i hooka `blt start --hook-json`, uruchomiłem `tmp/talk/trial.py` na transkrypcie z dwóch dni (17 MB → rozmowa 465 KB, 6005 linii; Twoja najdłuższa wiadomość z wklejką ma 3,9 KB) i sprawdziłem dokumentację Claude Code. Hook może dodać najwyżej 10 000 znaków, dlatego podaje tylko polecenie do uruchomienia, a samej rozmowy nie zawiera. Identyfikator sesji po kompakcji się nie zmienia, co widać w transkrypcie. Szkic: `.blt/docs/433d1b8d15/architecture.md`. B286 czeka teraz na B268 (te same pliki).

Do decyzji. Przy każdym punkcie jest moja rekomendacja; wystarczy „tak” albo inna odpowiedź.

1. **Nazwy.** Opcja `--talk` (ostatnia sesja nawigatora) i `--talk Nd` (ostatnie N dni, wszystkie sesje). Ustawienie projektu w pliku pętli obok `talk`: `"load_talk": "last"` albo `"load_talk": "3d"`. Bez ustawienia `load` działa jak dziś. Rekomendacja: tak.

2. **Po kompakcji: `navigate --talk`, a nie `navigate load --talk`.** Opcja działa w `navigate` i w `navigate load`. Po kompakcji hook (i reguła z B281) każe uruchomić `blt-loop navigate --talk`: dostajesz rolę, notatki i rozmowę tej sesji do chwili obecnej. Nie dostajesz zapisanego stanu, który mógł być stary albo dotyczyć innej sesji. Rekomendacja: tak.

3. **Długie wklejki zostają w całości**, bez cięcia i bez przełącznika. Największa ma 3,9 KB, a cięcie łamałoby zasadę „nic nie skracamy”. Rekomendacja: tak.

4. **Skąd wiadomo, które sesje należą do nawigatora.** Od teraz `navigate` i `navigate load` zapisują sesję w rejestrze. Na początek rejestr bierze ostatnią sesję z dzisiejszego pliku `started`, czyli Twoją sesję ea75a321, więc próba na prawdziwej rozmowie zadziała. Starszych sesji `--talk Nd` nie znajdzie; żeby je znaleźć, trzeba by przeszukiwać wszystkie transkrypty projektu, a to więcej kodu. Rekomendacja: tylko rejestr.

5. **Rozmiar.** Rozmowa z dwóch dni ma 465 KB, czyli więcej, niż zmieści model z kontekstem 200k. `load` podaje rozmiar, a nagłówek pliku mówi: jeśli całość się nie mieści, przeczytaj najpierw najnowszą część. Rekomendacja: to wystarczy, bez dodatkowego limitu.

6. **Ponowny zapis wczytanej rozmowy.** Ten problem znika sam: `load` nie wypisuje rozmowy, tylko ścieżkę, a agent czyta plik narzędziem. Wyniki narzędzi są wycinane, więc wczytana rozmowa nie trafia do nowej. Nie trzeba żadnego znacznika. Rekomendacja: tak, z testem.

## Answer

Agreed with Adam. First: no hook at all (navigator note on item 7): delete decision 8, step 5, the library function and the change in `src/commands.rs`. The rule in the role text (B281) names the command and still says to put the rule in the summary.

1. Names: `--talk [Nd]`; the setting next to `talk`: `"load_talk": "Nd"`. Only one measure, days; no `last`. `--talk` alone uses the setting, else 1 day. No setting and no `--talk`: as today.
   Reason: the whole last session can be two days and 465 KB. After a compaction it would fill the context again at once and bring the next compaction.
   Days are the last N days that have a talk, by local date, not N days back from now: after a week off the person gets the last talk, not nothing. All registered sessions of the project count, oldest first.
2. Yes: `navigate --talk` after a compaction (role, notes, talk; no saved state), and `navigate load --talk` in a new session.
3. Yes: pastes stay whole.
4. Yes: only the register, with the session of `started` as the first entry.
5. The size is said before the reading, as you plan. Add: the output names the older days that are not loaded, each with its file, so that the navigator can look something up there later. For that keep one talk text for each session or for each day, what is simpler; nothing is lost and nothing is loaded without need. If a day does not fit, the frame says to read the newest part first.
6. Yes, with the test.

Also: times in the talk are local time with the date in the day header, since people say "at 15:00"; the stamps of `save` stay as they are. The words of the person after a slash command (command arguments) are the person's words and stay (navigator note).

Keep it this small. Now write the contract and finish.
