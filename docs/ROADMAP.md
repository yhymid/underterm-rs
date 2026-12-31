# underterm-rs — pełna roadmapa i status projektu

> Stan dokumentacji: 2026-12-31. Gałąź: `rust-rewrite`. Dokument opisuje stan repozytorium i plan dojścia do kompletnego, wydajnego emulatora terminala. Statusy odnoszą się do kodu istniejącego w repo, a nie do samego planu.

## 1. Cel i zasady projektu

- Projekt jest pełnym rewrite'em Rust projektu [tarilka0gg/underterm](https://github.com/tarilka0gg/underterm).
- Docelowo: lekki, szybki emulator terminala dla Wayland i X11, z obsługą grafiki Kitty i obrazów/wideo pod tekstem.
- Gałąź `rust-rewrite` ma pozostać **100% Rust**:
  - bez plików źródłowych C/C++;
  - bez nagłówków C/C++;
  - bez Makefile/CMake/Meson i pozostałości starego build systemu;
  - bez linkowania ani uruchamiania upstreamowego programu C jako runtime;
  - upstream może być używany jako zewnętrzna referencja zachowania.
- Zachować rozdział odpowiedzialności:
  - core nie zna systemu okienkowego;
  - parser dekoduje strumień bajtów i emituje zdarzenia;
  - terminal stosuje zdarzenia do ekranów i scrollbacku;
  - session zarządza PTY i procesem;
  - renderer zamienia stan terminala na piksele;
  - frontend Wayland/X11 obsługuje okno, wejście, prezentację i zdarzenia systemowe.
- Preferować safe Rust. Workspace ma `unsafe_code = "forbid"`; nie luzować tego globalnie tylko po to, aby łatwiej zrobić mmap. Jeśli niezbędny będzie kod unsafe, powinien być wydzielony do minimalnego, osobnego modułu/crate'u z uzasadnieniem, invariants i testami.
- Nie deklarować zgodności z upstreamem na podstawie podobnego wyglądu lub pojedynczych testów. Każdy istotny obszar musi mieć testy i udokumentowane różnice.

## 2. Stan repozytorium — co już jest zrobione

Dokumentacja zresearchowana i zaktualizowana na branchu `rust-rewrite` dnia 2026-12-31. Najnowszy stan kodu bazowego opisywany w tej roadmapie to commit `b019e0fea7bd5dc8dca9d7a564f118f2929209fc`; późniejsze commity w tej serii zmieniają dokumentację, nie implementację runtime. Poprzedni CI run #181 dla kodu bazowego przeszedł Rust-only guard, rustfmt, workspace tests i Clippy. CI dla nowych commitów dokumentacyjnych należy sprawdzić osobno.

### 2.1 Workspace i crate'y

- [x] `underterm-core` — niezależny model ekranu.
- [x] `underterm-parser` — parser VT/ANSI oparty o `vte`.
- [x] `underterm-scrollback` — ograniczona historia przewiniętych wierszy.
- [x] `underterm-session` — podstawowa warstwa PTY i cykl życia procesu, oparta o `portable-pty`.
- [x] `underterm-terminal` — orkiestracja ekranów i kodowanie wejścia terminala.
- [x] `underterm-renderer` — renderer CPU oparty o `fontdue`.
- [x] `underterm-wayland` — prymitywy buforów SHM, damage, puli buforów i stanu okna; **nie jest jeszcze klientem Wayland**.
- [x] Workspace Cargo, Rust 2024 edition, MSRV zadeklarowany jako Rust 1.85.
- [x] Globalny lint zabraniający unsafe.
- [x] CI dla branch `rust-rewrite`: Rust-only guard, `cargo fmt`, `cargo test`, `cargo clippy`.
- [x] Zasada, że nie dodajemy starego kodu C do gałęzi rewrite.

### 2.2 `underterm-core`

- [x] Siatka komórek terminala, kursor, atrybuty i kolory.
- [x] Kolory domyślne, indeksowane i RGB.
- [x] Atrybuty: bold, faint, italic, underline, blink, inverse, hidden, strikethrough.
- [x] Szerokość komórek i komórki kontynuacji dla szerokich znaków.
- [x] Unicode width przez `unicode-width`.
- [x] Wraparound i delayed wrap.
- [x] Line feed, carriage return, backspace, tab.
- [x] Scroll region, scroll up/down.
- [x] Insert/delete chars i lines.
- [x] Erase chars/line/display.
- [x] Hyperlink ID w komórkach.
- [x] Czyszczenie osieroconych komórek wide glyph po edycjach wiersza i resize.
- [x] Fallible allocation i kontrola przepełnień wymiarów.
- [x] Reset ekranu przywraca domyślny wraparound, saved cursor, rendition i hyperlink.
- [ ] Reflow logicznych linii podczas zmiany szerokości.
- [ ] Pełna obsługa grapheme clusters, combining marks, variation selectors, emoji ZWJ.
- [ ] Tab stops jako konfigurowalny stan terminala (jeśli nie są jeszcze kompletne).
- [ ] Testy różnicowe zachowania core względem referencyjnego terminala.

### 2.3 `underterm-parser`

- [x] Parser inkrementalny strumienia bajtów przez `vte`.
- [x] CSI: ruch kursora, erase, insert/delete, scroll region.
- [x] SGR semicolon i colon, kolory truecolor/indexed.
- [x] OSC 8 hyperlinks z limitem liczby unikalnych linków.
- [x] DEC private mode events i możliwość wznowienia parsowania po zmianie trybu.
- [x] Scrollback rows dla hard linefeed, soft wrap i jawnego CSI scroll up.
- [x] Origin mode `?6`.
- [x] ED3 (`CSI 3 J`) jako osobny sygnał czyszczenia historii.
- [x] ESC 7/8/D/E/M: save/restore cursor, IND, NEL, RI.
- [x] RIS (`ESC c`) jako sygnał pełnego resetu.
- [ ] Pełny katalog CSI/ESC/OSC/DCS i odpowiedzi terminala.
- [ ] Bezpieczne limity dla wszystkich buforów parametrów i payloadów.
- [ ] DCS passthrough i odpowiednia obsługa nieznanych sekwencji.
- [ ] Synchronized output (`?2026`) i poprawne buforowanie aktualizacji.
- [ ] DECRQM/DECRQSS oraz odpowiedzi na zapytania aplikacji.
- [ ] Pełna obsługa tab stops, charset designation i trybów DEC.
- [ ] Testy fuzzingowe parsera i testy każdego podziału sekwencji między porcje wejścia.

### 2.4 `underterm-scrollback`

- [x] Ograniczony FIFO historii.
- [x] Konfigurowalny limit zachowanych wierszy.
- [x] Metadane soft-wrap.
- [x] Integracja z wierszami wypychanymi przez parser/terminal.
- [ ] Reflow logicznych linii po resize.
- [ ] Polityka limitu pamięci w bajtach, nie tylko liczbie wierszy.
- [ ] Opcjonalna kompresja zimnej historii.
- [ ] Scrollback viewport, scroll offset, selection anchors.
- [ ] Testy długotrwałego obciążenia i stabilności pamięci.

### 2.5 `underterm-session`

- [x] Podstawowe tworzenie PTY.
- [x] Start procesu potomnego i API wejścia/wyjścia/resize.
- [x] Konfiguracja środowiska terminala.
- [ ] Nieblokujące, asynchroniczne czytanie i zapis.
- [ ] Integracja z event loop frontendów.
- [ ] Obsługa SIGCHLD, reap child, statusu wyjścia.
- [ ] Poprawne zamykanie: SIGHUP/SIGTERM, timeout, SIGKILL jako ostateczność.
- [ ] Obsługa błędów spawn/partial initialization i pełne sprzątanie zasobów.
- [ ] Resize propagation do PTY przez TIOCSWINSZ i SIGWINCH.
- [ ] Backpressure: ograniczone kolejki wejścia/wyjścia i brak nieograniczonego buforowania.
- [ ] Testy: proces kończy się sam, ignoruje sygnał, tworzy dużo outputu, zamyka stdin, kończy się z kodem błędu.
- [ ] Testy na Linux i innych wspieranych platformach.

### 2.6 `underterm-terminal`

- [x] Primary/alternate screen.
- [x] Tryby application cursor, origin, wraparound, cursor visibility.
- [x] Tryby alternate screen `?47`, `?1047`, `?1049`.
- [x] Mouse tracking basic/button-motion/any-motion.
- [x] SGR mouse i legacy X10.
- [x] Focus reporting.
- [x] Bracketed paste.
- [x] Kodowanie klawiszy i modyfikatorów.
- [x] ED3 czyści scrollback bez czyszczenia widocznego ekranu.
- [x] RIS resetuje oba ekrany, scrollback i tryby.
- [ ] Pełna macierz trybów DEC/xterm.
- [ ] Keyboard protocol rozszerzony (np. Kitty keyboard protocol), jeśli zgodny z kierunkiem produktu.
- [ ] Clipboard OSC 52 z polityką bezpieczeństwa i zgodą użytkownika.
- [ ] Selection model: zaznaczanie, kopiowanie, link detection.
- [ ] Synchronized output i batching zmian.
- [ ] Testy zachowania programów TUI (vim, tmux, htop, less, shells, editors).

### 2.7 `underterm-renderer`

- [x] CPU RGBA frame.
- [x] Rasteryzacja glifów przez `fontdue`.
- [x] Ograniczony cache glifów.
- [x] Reuse `render_into`.
- [x] Kolory, inverse, faint, bold, italic syntetyczny, underline, strikethrough.
- [x] Fallible allocation i kontrola rozmiaru frame.
- [ ] Rysowanie kursora i kształty kursora.
- [ ] Font discovery i fallback systemowy.
- [ ] Shaping tekstu i ligatury (np. HarfBuzz), z zachowaniem semantyki komórek terminala.
- [ ] Combining marks, emoji, grapheme cluster composition.
- [ ] Blink timing i redukcja redraw przy blink.
- [ ] GPU renderer (opcjonalny, dopiero po benchmarkach CPU).
- [ ] Renderer damage-aware, żeby nie renderować całego ekranu po zmianie pojedynczej komórki.
- [ ] Cache linii/wierszy lub tile cache, jeśli pomiary wykażą korzyść.
- [ ] Testy golden image i porównania pixel-diff.

### 2.8 `underterm-wayland`

- [x] Format SHM ARGB8888/XRGB8888.
- [x] Walidacja wymiarów, stride i rozmiaru puli.
- [x] Konwersja kanałów i premultiplication dla ARGB.
- [x] Aktualizacja całego frame i prostokątnych regionów.
- [x] Buffer pool: Available/Rendering/InFlight.
- [x] Damage tracker: clipping, merge, limit prostokątów, full-surface fallback.
- [x] Window state: logiczny/fizyczny rozmiar, integer scale, configure staging, serial handoff.
- [x] Coalescing redraw i frame callback pacing.
- [ ] Połączenie z `wl_display` i obsługa błędów połączenia.
- [ ] Registry i binding wymaganych globali.
- [ ] `wl_compositor`, `wl_shm`, `xdg_wm_base`.
- [ ] `wl_surface`, `xdg_surface`, `xdg_toplevel`.
- [ ] Rzeczywisty mmap-backed SHM pool i buforów.
- [ ] Ack configure serial w prawidłowym momencie.
- [ ] Commit surface, buffer release i resize bez używania bufora in-flight.
- [ ] Event queue/event loop i frame callbacks.
- [ ] Keyboard przez `wl_seat`/`wl_keyboard`, keymap XKB.
- [ ] Pointer, wheel, buttons, focus.
- [ ] HiDPI, fractional scaling (jeśli protokół dostępny), output change.
- [ ] Clipboard/primary selection przez odpowiednie protokoły.
- [ ] Testy na kilku compositorach (np. Sway, KWin, GNOME/Mutter).

### 2.9 Brakujące części produktu

- [ ] Binarka aplikacji i entry point.
- [ ] CLI: uruchamianie komendy, shell, katalog roboczy, env, tytuł.
- [ ] Konfiguracja i reload bez restartu.
- [ ] Font configuration, rozmiar, spacing, kolory, opacity.
- [ ] Logowanie diagnostyczne z poziomami i bez zalewania stderr.
- [ ] X11 frontend.
- [ ] Kitty Graphics Protocol.
- [ ] Obrazy w scrollbacku i poprawne usuwanie zasobów.
- [ ] Wideo: transport/aktualizacja klatek, synchronizacja, throttling i lifecycle.
- [ ] Packaging, instalacja, desktop entry, ikony, man page.
- [ ] Dokumentacja użytkownika i troubleshooting.
- [ ] Release workflow, wersjonowanie, changelog, artefakty.

## 3. Roadmapa realizacji — od małych zadań do dużych

Kolejność jest celowa: najpierw poprawność i obserwowalność, potem backend, a dopiero później kosztowne funkcje i optymalizacje. Nie przeskakiwać do GPU/codeców, gdy podstawowy pipeline nie ma pomiarów.

### Etap 0 — zabezpieczenie fundamentu

1. [ ] Dodać `docs/ARCHITECTURE.md` z diagramem przepływu danych i granicami crate'ów.
2. [ ] Dodać ADR (Architecture Decision Records) dla: event loop, font stack, GPU, obrazów, konfiguracji.
3. [ ] Ustalić policy MSRV i testować dokładnie Rust 1.85 plus stable.
4. [ ] Dodać `cargo test --workspace --all-targets --locked` jako wymagany check.
5. [ ] Dodać test, który sprawdza brak plików C/C++ i legacy build files (już istnieje guard w CI).
6. [ ] Dodać `cargo doc --workspace --no-deps` do walidacji.
7. [ ] Dodać minimalny smoke test uruchomienia przyszłej binarki.
8. [ ] Zapisać obecny benchmark baseline przed większymi zmianami.
9. [ ] Każdy bug reprodukować testem, następnie poprawiać implementację.

**Kryterium wyjścia:** stabilny CI, opis architektury, reprodukowalne testy i pierwszy baseline wydajności.

### Etap 1 — terminal correctness

1. [ ] Zbudować tabelę obsługiwanych sekwencji: nazwa, bajty, efekt, test, status.
2. [ ] Dodać parser tests dla każdej sekwencji w porcjach 1 bajt, losowych chunkach i całym buforze.
3. [ ] Dodać testy granic parametrów CSI/OSC/DCS i malformed input.
4. [ ] Uzupełnić DECSC/DECRC o wymagany zakres stanu zgodny z referencją; nie zakładać, że zapis samej pozycji wystarcza.
5. [ ] Zweryfikować tab stops, charset, scroll region, origin mode i wrap semantics.
6. [ ] Dodać grapheme clusters i combining marks; osobno rozróżnić scalar value, grapheme cluster i terminal cell.
7. [ ] Dodać resize tests dla wide chars, soft-wrap i cursor.
8. [ ] Zaimplementować scrollback reflow z anchorami viewportu.
9. [ ] Dodać synchronized output i ograniczenia pamięci.
10. [ ] Wprowadzić testy aplikacyjne TUI oraz fixtures z rzeczywistych sesji.

**Kryterium wyjścia:** parser i model ekranu przechodzą test suite oraz nie psują typowych TUI.

### Etap 2 — PTY i procesy

1. [ ] Zdefiniować API sesji: start, read-ready, write, resize, signal, shutdown, exit status.
2. [ ] Zaimplementować nieblokujące IO i bounded queues.
3. [ ] Zaimplementować child watcher/reaping.
4. [ ] Ustalić shutdown policy i timeouty.
5. [ ] Propagować resize do PTY.
6. [ ] Dodać testy backpressure, output burst, child exit, broken pipe, EINTR i partial writes.
7. [ ] Dodać telemetrię: bytes in/out, queue depth, child state, IO latency.
8. [ ] Zintegrować session z abstrakcją event loop bez zależności od konkretnego frontend'u.

**Kryterium wyjścia:** długotrwały proces shell/TUI działa bez blokowania UI, wycieków i nieograniczonego wzrostu pamięci.

### Etap 3 — działający Wayland MVP

1. [ ] Wybrać `wayland-client` i `wayland-protocols`; potwierdzić wersje i MSRV w Cargo.lock.
2. [ ] Zbudować moduł połączenia i registry; wykrywać brak wymaganych globali.
3. [ ] Bind compositor, shm, xdg_wm_base.
4. [ ] Utworzyć surface, xdg_surface i xdg_toplevel.
5. [ ] Obsłużyć pierwsze configure, ack serial i dopiero potem commit.
6. [ ] Dodać rzeczywiste SHM pool/buffers z poprawnym rozmiarem, stride, mmap i ownership.
7. [ ] Utrzymywać co najmniej dwa bufory, nie modyfikować in-flight.
8. [ ] Obsłużyć wl_buffer.release i bezpieczne ponowne użycie.
9. [ ] Podłączyć damage tracking do commit.
10. [ ] Podłączyć frame callback i ograniczyć render do potrzebnej częstotliwości.
11. [ ] Dodać keyboard/keymap i pointer.
12. [ ] Zintegrować event loop z PTY.
13. [ ] Uruchomić shell w oknie i pokazać tekst.
14. [ ] Testować resize, minimize, close, compositor restart, HiDPI.
15. [ ] Testować Sway, KWin i Mutter; dokumentować ograniczenia protokołów.

**Kryterium wyjścia:** terminal otwiera okno Wayland, renderuje tekst, przyjmuje klawiaturę, obsługuje resize i poprawnie zamyka PTY.

### Etap 4 — renderer i typografia

1. [ ] Dodać font discovery z cache.
2. [ ] Dodać font fallback per grapheme cluster.
3. [ ] Zintegrować shaping (HarfBuzz) i rasteryzację (np. FreeType) dopiero po ustaleniu architektury fontów.
4. [ ] Zapewnić monospace cell metrics i kontrolę ligatur.
5. [ ] Obsłużyć combining marks, variation selectors, emoji ZWJ.
6. [ ] Dodać kursory block/beam/underline i blink.
7. [ ] Dodać golden tests dla kolorów, glyph metrics i clippingu.
8. [ ] Wdrożyć dirty rows/cells i partial redraw.
9. [ ] Benchmarkować CPU renderer; dopiero potem ocenić GPU.
10. [ ] Zachować fallback CPU dla słabszego sprzętu i debugowania.

**Kryterium wyjścia:** poprawny Unicode, niski input-to-photon latency i brak pełnego repaintu przy każdej zmianie.

### Etap 5 — X11 frontend

1. [ ] Oddzielić frontend od terminal core przez wspólny interfejs window backend.
2. [ ] Wybrać bibliotekę/protokół (np. `x11rb`) po przeglądzie API.
3. [ ] Window lifecycle, expose, resize, DPI, clipboard, keyboard/pointer.
4. [ ] Integracja z tym samym rendererem i session.
5. [ ] Testy Xorg i XWayland.
6. [ ] Sprawdzić, czy X11 nie wymusza zależności Wayland w buildzie i odwrotnie.

**Kryterium wyjścia:** ten sam terminal core działa na X11 bez duplikacji logiki.

### Etap 6 — Kitty Graphics Protocol i multimedia

1. [ ] Przeanalizować aktualną specyfikację Kitty Graphics Protocol.
2. [ ] Parser transportu: APC, chunking, base64, limity rozmiaru i walidacja.
3. [ ] Obsłużyć image IDs, placements, deletion i lifecycle.
4. [ ] Warstwa decode formatów przez bezpieczne biblioteki.
5. [ ] Cache obrazów z budżetem pamięci i eviction policy.
6. [ ] Kompozycja obrazów pod/nad tekstem, alpha blending i clipping.
7. [ ] Obrazy muszą przewijać się z właściwymi liniami i znikać wraz z historią.
8. [ ] Dodać testy protocol fixtures i golden images.
9. [ ] Dopiero potem wideo: frame scheduling, decode queue, drop frames przy przeciążeniu, sync do refresh.
10. [ ] Dodać throttling i limity CPU/GPU/memory dla nieufnych payloadów.

**Kryterium wyjścia:** grafika zgodna ze specyfikacją, stabilna pamięć i brak blokowania wpisywania tekstu przez dekodowanie.

### Etap 7 — konfiguracja, UX, wydania

1. [ ] Format konfiguracji i schema/versioning.
2. [ ] Config defaults, validation, migration, reload.
3. [ ] CLI: shell/command, cwd, env, title, font, dimensions, logging.
4. [ ] Clipboard/selection, URL handling i accessibility.
5. [ ] Packaging dla dystrybucji Linux, desktop file, ikony, man page.
6. [ ] Release CI: testy, artefakty, SBOM, checksums, podpisy jeśli wymagane.
7. [ ] User docs, FAQ, troubleshooting.
8. [ ] Test upgrade/config migration i testy instalacji na czystym systemie.

**Kryterium wyjścia:** użytkownik może zainstalować, skonfigurować i używać aplikacji bez ręcznego uruchamiania komponentów developerskich.

### Etap 8 — hardening i stabilizacja

1. [ ] Fuzz parser, config parser, image protocol i wejście z PTY.
2. [ ] Testy soak 8–24h z dużym outputem.
3. [ ] Testy memory plateau i resource leak.
4. [ ] Testy crash/restart compositora i utraty display.
5. [ ] Testy terminal compatibility suite.
6. [ ] Testy wielu fontów, DPI, rozdzielczości i compositorów.
7. [ ] Audyt zależności, licencji i podatności.
8. [ ] Release candidate i freeze nowych funkcji.

## 4. Optymalizacja — pełna lista kierunków

Optymalizacja ma być oparta o profilowanie. Najpierw baseline, potem hotspot, zmiana, ponowny benchmark. Nie optymalizować na podstawie intuicji.

### 4.1 Parser i strumień wejścia

- [ ] Przetwarzać bajty bez niepotrzebnego konwertowania całego strumienia do String.
- [ ] Ograniczyć alokacje w hot path; używać małych buforów/stack storage tam, gdzie rozmiary są ograniczone.
- [ ] Reuse buforów i wektorów parametrów CSI/OSC.
- [ ] Unikać tworzenia String dla każdej sekwencji i komórki.
- [ ] Zminimalizować dispatch i branching w najczęstszych ścieżkach tekstu.
- [ ] Batchować zwykły tekst między kontrolami, jeśli parser pozwala zachować semantykę.
- [ ] Ustawić twarde limity długości OSC/DCS/CSI i zachowanie po przekroczeniu.
- [ ] Unikać quadratic behavior przy długich sekwencjach i niepoprawnym wejściu.
- [ ] Benchmark: ASCII throughput, UTF-8, SGR-heavy, OSC-heavy, random bytes, split sequences.
- [ ] Profilować parser osobno od renderera i PTY.

### 4.2 Screen/grid

- [ ] Zmierzyć layout pamięci Cell i padding; rozważyć compact representation tylko po pomiarze.
- [ ] Rozdzielić hot fields (glyph, width, colors/attrs) od rzadkich metadanych (hyperlink).
- [ ] Rozważyć palette/index color representation zamiast duplikowania pełnego RGB w każdej komórce.
- [ ] Ograniczyć clone całych wierszy; preferować przenoszenie/rotację buforów.
- [ ] Używać row-level dirty flags i generacji zmian.
- [ ] Unikać pełnego normalize wszystkich wierszy po pojedynczej edycji; lokalizować dotknięte zakresy.
- [ ] Utrzymywać invariant wide glyph lokalnie.
- [ ] Preallocate grid/scrollback przy znanych wymiarach.
- [ ] Fallible reserve dla dużych wymiarów i limit maksymalnej powierzchni.
- [ ] Rozważyć row ring buffer dla scroll operations zamiast kopiowania całej siatki.
- [ ] Benchmark: scroll 1 line, insert/delete, resize, random edits, large grids.

### 4.3 Scrollback

- [ ] Mierzyć bytes per row i całkowitą pamięć, nie tylko liczbę wierszy.
- [ ] Reuse slotów/ring buffer zamiast częstych alokacji.
- [ ] Przechowywać logical lines/soft-wrap tak, by reflow nie kopiował niepotrzebnie całej historii.
- [ ] Rozważyć internowanie powtarzalnych atrybutów/kolorów.
- [ ] Kompresować tylko zimne bloki; gorący viewport powinien pozostać natychmiast dostępny.
- [ ] Lazy decode/reflow dla odległej historii.
- [ ] Ograniczyć liczbę i długość hyperlinków.
- [ ] Polityka eviction i budżet pamięci konfigurowalne.
- [ ] Benchmark: 100k/1M linii syntetycznych, scroll, resize/reflow, search.

### 4.4 Renderer

- [ ] Glyph atlas/cache z limitem bajtów, nie tylko liczbą wpisów.
- [ ] Klucz cache uwzględnia font face, glyph ID, size, hinting i style.
- [ ] Separate metrics cache od bitmap cache.
- [ ] Pre-rasterize często używane glify ASCII.
- [ ] Reuse frame buffer i scratch buffers.
- [ ] Dirty rectangles/rows; redraw tylko zmienione regiony.
- [ ] Batch glyph blits i ograniczyć per-cell function calls.
- [ ] Unikać konwersji kolorów i alokacji w pętli renderowania.
- [ ] SIMD tylko dla wykazanych hotspotów: blend, fill, pixel conversion.
- [ ] Wykorzystać row-major memory access i cache locality.
- [ ] Nie trzymać zbędnych kopii całego frame.
- [ ] Culling dla obszarów poza viewportem.
- [ ] Blink/cursor animować osobno, nie renderować całej sceny.
- [ ] GPU backend rozważać po pomiarze CPU, kosztów transferu i synchronizacji.
- [ ] Benchmark: cold/warm glyph cache, ASCII, Unicode, full repaint, 1-cell update, scroll.

### 4.5 Wayland/present

- [ ] Bufory SHM reużywać; nie alokować mmap przy każdym frame.
- [ ] Nie zapisywać do bufora in-flight.
- [ ] Używać frame callback jako pacing, nie pętli renderującej bez limitu.
- [ ] Coalesce wiele zmian przed jednym frame.
- [ ] Przesyłać damage rects, nie pełną powierzchnię, jeśli backend/compositor na tym korzysta.
- [ ] Utrzymywać 2–3 bufory jako punkt startowy; liczbę dobrać benchmarkiem i opóźnieniem.
- [ ] Unikać niepotrzebnego memcpy Frame -> SHM; rozważyć renderer zapisujący bezpośrednio do docelowego bufora.
- [ ] Weryfikować format pixel i endianness.
- [ ] Monitorować dropped frames, frame callback latency i time spent rendering.
- [ ] Fractional scaling nie może powodować niekontrolowanego mnożenia pamięci.

### 4.6 PTY i event loop

- [ ] Oddzielić read/write PTY od render thread, jeśli pomiary pokażą blokowanie.
- [ ] Ograniczone kanały i backpressure.
- [ ] Batch read/write, ale z limitem czasu/rozmiaru, by nie zagłodzić UI.
- [ ] Nie budzić UI dla każdego bajtu; grupować porcje.
- [ ] Priorytet interakcji użytkownika przed długimi operacjami decode.
- [ ] Nie wykonywać font discovery, image decode, config IO na wątku UI.
- [ ] Używać monotonic clock do pomiaru latency.
- [ ] Unikać busy-wait i polling o zbyt krótkim interwale.
- [ ] Mierzyć p50/p95/p99 input-to-render i PTY-to-screen.

### 4.7 Multimedia i GPU

- [ ] Decode poza głównym wątkiem.
- [ ] Bounded decode queue i frame dropping dla wideo.
- [ ] Zero-copy tylko tam, gdzie API rzeczywiście gwarantuje kompatybilny format i ownership.
- [ ] Cache obrazów z limitami pamięci, TTL/LRU i usuwaniem nieużywanych placements.
- [ ] GPU upload batching i atlas tekstur.
- [ ] Minimalizować synchronizacje CPU↔GPU.
- [ ] Zmniejszać rozdzielczość preview, jeśli obraz jest wyświetlany mały.
- [ ] Nie dekodować ponownie tego samego obrazu dla każdego placement.
- [ ] Ustalić limity dla rozmiaru obrazu, liczby obrazów, payloadu i fps.
- [ ] Testować GPU reset/device loss i fallback CPU.

### 4.8 Pamięć i allocator

- [ ] Mierzyć RSS, peak RSS, heap allocations, allocation count i bytes per terminal cell.
- [ ] Zidentyfikować źródła krótkotrwałych alokacji.
- [ ] Reuse Vec/String/buforów.
- [ ] Rezerwować capacity z rozsądnym limitem.
- [ ] Nie preallocate ogromnych buforów bez uzasadnienia.
- [ ] Rozważyć allocator alternatywny dopiero po testach na docelowych systemach.
- [ ] Ograniczyć cache globalne i dodać eviction.
- [ ] Testować stabilny memory plateau przy długim scrollbacku i wideo.
- [ ] Unikać Arc/Mutex w gorącej pętli bez potrzeby; preferować ownership i message passing.
- [ ] Uważać na fragmentację i nadmierne capacity po chwilowych pikach.

### 4.9 Build i runtime

- [ ] Release profile: testować `opt-level=3`, LTO thin/fat, codegen-units, panic strategy na docelowym buildzie.
- [ ] Nie zakładać, że `panic=abort` zawsze jest najlepsze; rozważyć diagnostykę i granice FFI.
- [ ] Strip symbols w release, ale zachować osobne debug symbols do profilowania.
- [ ] Feature flags ograniczające opcjonalne backendy i protokoły.
- [ ] Sprawdzać wielkość binarki i czas linkowania.
- [ ] Nie włączać target-cpu=native dla uniwersalnych binarek bez świadomego wariantu builda.
- [ ] Zmierzyć cold start i czas do pierwszego frame.
- [ ] Cache font discovery i konfiguracji.
- [ ] Testować na sprzęcie słabszym i z ograniczoną pamięcią.

## 5. Rzeczy dodatkowe poza główną roadmapą

To są ważne kierunki, ale nie powinny blokować pierwszego działającego terminala:

- [ ] Accessibility: screen readers, focus semantics, selection APIs.
- [ ] IME i input methods, dead keys, compose sequences.
- [ ] Touch input i gesty (jeśli docelowe środowiska tego wymagają).
- [ ] Multi-window, tabs, splits, session restore.
- [ ] Search w scrollbacku i regex.
- [ ] URL/link detection i bezpieczne otwieranie.
- [ ] Shell integration: prompt markers, current directory, command status.
- [ ] Hyperlinks OSC 8: hover, click, security policy.
- [ ] OSC 52 clipboard: allowlist/confirmation.
- [ ] Sixel i inne protokoły grafiki (tylko po analizie popytu).
- [ ] Terminfo/terminfo entry i identyfikacja terminala.
- [ ] Compatibility mode dla popularnych emulatorów.
- [ ] Remote sessions/SSH integration (opcjonalnie, nie w core).
- [ ] Session logging/recording i replay.
- [ ] Export scrollback do pliku.
- [ ] Telemetry lokalna/debug overlay: FPS, latency, memory, dropped frames.
- [ ] Crash reporting opt-in i redaction danych terminala.
- [ ] Security model dla escape sequences, clipboard, hyperlinks, images i child process.
- [ ] Sandboxing lub ograniczenia zasobów dla dekodera obrazów.
- [ ] Packaging Flatpak/AppImage/dystrybucyjne paczki — zależnie od docelowego kanału.
- [ ] Benchmark suite porównujący z foot, kitty, alacritty, wezterm i upstream underterm na tym samym sprzęcie.
- [ ] Dokumentowane różnice i świadome nieobsługiwane sekwencje.

## 6. Zasady ukończenia funkcji

Każde zadanie powinno mieć:
1. Opis problemu i oczekiwanego zachowania.
2. Test reprodukujący błąd lub test nowej funkcji.
3. Implementację z jasno określonymi invariantami.
4. Testy pozytywne, negatywne, graniczne i regresyjne.
5. Benchmark, jeżeli zadanie dotyka hot path, pamięci, IO lub renderowania.
6. Aktualizację dokumentacji statusu.
7. CI PASS na aktualnym HEAD.
8. Brak niezamierzonych zmian poza zakresem.

**Definition of Done:** funkcja działa, ma testy, nie narusza Rust-only, nie powoduje regresji benchmarków bez świadomej zgody, dokumentacja nie zawyża jej statusu.


## 10. Ustalenia z pogłębionego researchu (2026-12-31)

Szczegółowy katalog źródeł: [RESEARCH_INDEX.md](RESEARCH_INDEX.md).

### Wayland — korekty projektu
- [ ] Rozdzielić configure/ack/commit od buffer release i frame callback. To trzy osobne mechanizmy.
- [ ] Testować kolejność wielu configure eventów i ack serial.
- [ ] Dodać typ skali ułamkowej w 120ths; nie rozciągać integer scale ad hoc.
- [ ] Fractional scale obsłużyć wraz z wp_viewporter; surface-local size i buffer pixel size muszą pozostać spójne.
- [ ] Użyć wp_presentation do pomiaru rzeczywistego czasu prezentacji, jeśli compositor udostępnia protokół.
- [ ] Zachować SHM jako MVP. DMA-BUF dopiero po negocjacji formatów/modifierów, feedback i synchronizacji.
- [ ] IME/text-input traktować jako osobny etap; text-input-v3 jest oznaczony jako experimental w sprawdzonej dokumentacji.
- [ ] Testować Sway/wlroots, KWin i Mutter; dokumentować różnice wersji protokołów.

### Terminal i Unicode
- [ ] Nie traktować width pojedynczego char jako kompletnego modelu. Testować string/grapheme sequences, emoji ZWJ, variation selectors, combining marks i ambiguous width.
- [ ] Przypiąć wersję Unicode tables i aktualizować jawnie; nie pobierać UCD latest podczas builda.
- [ ] Dodać oficjalne GraphemeBreakTest, emoji-test i EAW cases.
- [ ] Podjąć decyzję, czy wspieramy bidi (UAX #9); nie wprowadzać częściowej obsługi przypadkowo.
- [ ] Rozdzielić terminal autowrap od Unicode line breaking UAX #14.
- [ ] Pamiętać, że vte dostarcza parser i callbacki, nie semantykę terminala, odpowiedzi ani limity.
- [ ] Dodać esctest jako automat, vttest jako manual/visual validation.

### Session i event loop
- [ ] Child process musi być jawnie reaped; nie polegać na samym drop handle.
- [ ] Testować drop session, self-exit, child ignorujący TERM, burst output, broken pipe, partial write, EINTR i display disconnect.
- [ ] Podjąć ADR: mio + Wayland socket readiness kontra calloop kontra async runtime. Nie dodawać Tokio bez uzasadnienia.
- [ ] Wprowadzić fair scheduling: limit czasu/bajtów na batch PTY, by nie zagłodzić UI.
- [ ] Bounded queues i backpressure są wymagane przed obrazami/wideo.

### Renderer i wydajność
- [ ] Porównać fontdue z cosmic-text na ASCII, CJK, emoji, fallback i cold start.
- [ ] Utrzymywać długowieczny shaping context i scratch buffers.
- [ ] Priorytety: input latency, smooth scrolling, CPU, glyph cache, parse-on-arrival i redraw-on-change.
- [ ] Mierzyć p50/p95/p99 key-to-PTY, PTY-to-model, model-to-frame i frame-to-present.
- [ ] Licznik FPS nie zastępuje pomiaru czasu prezentacji.

### Bezpieczeństwo
- [ ] Limity OSC/DCS/APC, liczby obrazów, dekodowanych wymiarów i łącznego cache.
- [ ] Wykrywać overflow przed alokacją/stride/pixel count; decode poza UI thread.
- [ ] Clipboard OSC 52 domyślnie ograniczyć lub wymagać zgody.
- [ ] OSC 8: walidować schematy i nie otwierać linków bez interakcji.
- [ ] Traktować escape sequences i multimedia od child process jako niezaufane wejście.
