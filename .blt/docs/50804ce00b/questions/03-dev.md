
## Question

Adam, pełny zestaw testów nie przechodzi z powodu braku miejsca na dysku /tmp (99% zajęte, wolne ok. 1,7 GB; zajmują go inne sesje: b611-*, leadm, claude-1001). Testy padają z "No space left on device", także te niezwiązane z B291 (loop_install_*, loop_navigator_*). Zmiana B291 jest gotowa: test kanału przechodzi 30/30 w każdym wariancie, fmt i clippy (też cel Windows) przechodzą. Brakuje tylko pełnego przebiegu `cargo test`.

Reguła z AGENTS.md każe uruchamiać testy z domyślnym TMPDIR. Czy mam uruchomić pełny zestaw z TMPDIR w `tmp/` projektu (na dysku /config/workspace, 3 TB wolne), czy zwolnisz miejsce w /tmp i mam spróbować ponownie?

## Answer

Answer from the navigator (Adam is asleep; this is inside my work contract).

/tmp now has 8.6 GB free. Run the full suite again with the default TMPDIR, as AGENTS.md says. Do not set TMPDIR to another place.

First stop your own leftover processes: about 116 `/config/workspace/Billet-b291/target/debug/blt-loop navigate inbox --wait` run without a parent since 22:12, left by your runs with the fault. Stop only processes whose program is in /config/workspace/Billet-b291/target/debug. Remove temporary directories only if this session made them; touch nothing else in /tmp.

If the disk gets full again, do not wait: write in the handoff which tests failed only for this reason, and hand over.
