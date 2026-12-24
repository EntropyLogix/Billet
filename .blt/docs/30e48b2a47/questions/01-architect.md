# Questions: architect, B292

## Question

Adamie, B292 wymaga decyzji: którego programu ma używać działający silnik (`cruise`/`work`) po instalacji, która podmieniła jego plik.

Co ustaliłem z kodu (szczegóły w `.blt/docs/30e48b2a47/architecture.md`):
- Na Linuksie `env::current_exe()` po rename daje `.../bin/loop (deleted)`, więc start roli się nie udaje (`detach`, `prepare_dev`, `session _commit`). Ścieżka z początku uruchomienia (`self_path` w `main.rs`) wskazuje już nowy program.
- Agenci w rolach i tak wołają `blt-loop` ze ścieżki skilla, więc po instalacji używają nowej wersji w każdej opcji.
- Pliki stanu nie mają numeru formatu.
- macOS: `current_exe()` daje ścieżkę, więc tam już dziś startuje nowy program. Windows: działającego `.exe` nie da się podmienić, więc `install.ps1` w trakcie przebiegu się nie uda (to opiszę w README i handoffie).

Opcje:

- **A1 — nowy program pod ścieżką z początku, zawsze.** Najprostsze, to samo na każdej platformie. Ryzyko: stary silnik czyta pliki stanu pisane przez nową wersję workera; gdy format się zmienił, błąd może być niejasny.
- **A2 — nowy program pod ścieżką z początku, ale z kontrolą wersji (rekomenduję).** Przed startem roli silnik sprawdza `--version` programu pod tą ścieżką. Ta sama wersja: startuje rolę. Inna wersja: nie startuje roli, zatrzymuje zgłoszenie stopem z powodem (np. „blt-loop został zastąpiony wersją X, silnik działa w wersji Y”) i kończy się; `Next:` każe uruchomić `blt-loop work ID` (albo `navigate`) na nowo, więc dalej działa już nowa wersja w całości. Zero mieszania wersji silnika i workerów.
- **B — stary program.** Na Linuksie przez `/proc/self/exe` (działa po usunięciu pliku); na macOS trzeba by kopiować program na start każdego przebiegu. Silnik i workery w jednej wersji, ale agenci i tak w nowej; więcej kodu zależnego od platformy.

Pytanie: wybierasz A2? Jeśli A2 — czy przy innej wersji silnik ma się zatrzymać (jak wyżej), czy jednak startować rolę nowym programem i tylko wypisać ostrzeżenie (A2 tylko dla tej samej wersji, A1 dla innej)?

## Answer

A2, agreed with Adam (2026-12-24). Same version at the start path: the engine starts the role with it. Other version: the engine starts no new role with it; it stops with a clear reason that names both versions, and `Next:` gives the command to start the run again, which then uses only the new version. No warning-only mode. Roles that already run may end; their work must not be lost, and the new run goes on from it. If the program is missing or gives no version, the stop names that reason. This is the answer for point 2 of the issue when the versions differ. Put the macOS and Windows behaviour in the README and the handoff.
