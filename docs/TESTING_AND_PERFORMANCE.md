# underterm-rs — testowanie, benchmarki i profilowanie

> Dokument roboczy dla gałęzi `rust-rewrite`. Komendy uruchamiaj z katalogu głównego workspace.

## 1. Szybka walidacja przed commitem

```bash
cargo fmt --all -- --check
cargo test --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
```

Jeżeli zmieniasz zależności:
```bash
cargo check --workspace --all-targets
cargo test --workspace --all-targets
git diff -- Cargo.toml Cargo.lock
```
Po świadomym wygenerowaniu lockfile powtórz wszystkie komendy z `--locked`. Nie commituj zmiany zależności, jeśli CI nie może odtworzyć builda z Cargo.lock.

Dodatkowe kontrole:
```bash
cargo doc --workspace --no-deps
cargo tree -e features
cargo audit
```
`cargo audit` wymaga narzędzia zainstalowanego osobno; nie instalować automatycznie zależności w skryptach projektu.

## 2. Testy według warstw

### Core / screen
- Wymiary 1x1, typowe, bardzo duże i wartości powodujące overflow.
- Allocation failure i brak panic przy niepoprawnych wymiarach.
- Cursor: granice, wrap, delayed wrap, save/restore, scroll region.
- Wide glyph: nadpisanie lewej/prawej komórki, erase, insert/delete, scroll, resize.
- Kolory i atrybuty: reset, inverse, faint, hidden, underline, strikethrough.
- Unicode: ASCII, CJK, combining marks, emoji, variation selectors, ZWJ.
- Resize: zachowanie kursora, top-left intersection, scrollback i reflow.
- Property tests: losowe operacje na gridzie i invarianty po każdej operacji.

### Parser
- Każda sekwencja podana w całości.
- Ta sama sekwencja podzielona na każdy możliwy punkt graniczny.
- Losowe chunkowanie wejścia.
- Sekwencje puste, niekompletne, błędne i zbyt długie.
- ESC/CSI/OSC/DCS, parametry brakujące, zerowe, ujemne (jeśli parser je reprezentuje), overflow.
- Nieznane sekwencje nie mogą zawieszać parsera ani rozdymać pamięci.
- Testy regresyjne dla każdego naprawionego błędu.
- Fuzzing: arbitralny strumień bajtów, maksymalny rozmiar wejścia, brak panic i ograniczony czas.

### Terminal / input
- Primary/alternate screen transitions.
- Każdy DEC mode włączenie/wyłączenie i reset.
- ED3 oraz RIS.
- Key encoding: zwykłe, modyfikatory, application cursor, function keys.
- Mouse: press/release/motion/wheel, SGR i legacy, tracking filters.
- Paste: bracketed i duże payloady.
- Focus in/out.
- TUI integration: vim, tmux, htop, less, shell prompt, editor.
- Zrzuty wejścia/wyjścia jako fixtures; porównywać bajty, nie tekst po normalizacji.

### Scrollback
- Limit 0, 1, mały i duży.
- Wyrzucanie najstarszych wierszy.
- Soft-wrap i logical line reflow.
- Scrollback clear nie może przypadkiem czyścić widocznego ekranu.
- Długotrwały test append/eviction bez wzrostu pamięci ponad limit.
- Testy viewport anchors przy reflow.

### Session / PTY
- Start i exit procesu z kodem 0 i niezerowym.
- Child zamyka się sam, otrzymuje sygnał, ignoruje sygnał.
- Duży burst output, partial writes, broken pipe.
- Resize i SIGWINCH.
- Shutdown i reap bez zombie.
- Backpressure: konsument wolniejszy niż producent.
- Błędy podczas częściowego tworzenia sesji muszą zwolnić już utworzone zasoby.
- Testy nie mogą zależeć od konkretnego shella, jeśli można użyć małego helper process.

### Renderer
- Golden images dla fontów, kolorów i stylów.
- Testy rozmiaru frame, stride, clipping i bounds.
- Cold cache vs warm cache.
- Full repaint vs single-cell/dirty-row update.
- Pixel diff z tolerancją wyłącznie tam, gdzie rasteryzacja zależy od platformy.
- Testy cache eviction i maksymalnej pamięci cache.
- Testy Unicode/fallback osobno od testów core.

### Wayland
- Testy state machine niezależne od compositora.
- Configure: zero dimensions, resize, repeated configure, serial ordering.
- Buffer lifecycle: acquire, submit, release, cancel, no reuse in-flight.
- SHM: stride overflow, pool size, format, alpha premultiplication, region bounds.
- Damage: clipping, merge, overflow budget, full-surface fallback.
- Integration: uruchomienie na kilku compositorach i sprawdzenie realnego okna, wejścia, resize, minimize/restore, close.
- Testy protokołu nie mogą być zastąpione testami samego modelu stanu.

## 3. Testy różnicowe i zgodność

- Utrzymywać katalog fixtures z wejściem bajtowym, oczekiwanym screen state i odpowiedziami terminala.
- Porównywać z referencją: upstream underterm (jako zewnętrzne źródło zachowania), xterm i popularne emulatory.
- Dla każdej rozbieżności zdecydować: bug rewrite, różnica upstream, świadoma decyzja lub nieobsługiwana funkcja.
- Nie uruchamiać C jako zależności runtime; differential test może korzystać z osobno zbudowanego programu referencyjnego w środowisku testowym, ale release Rust nie może go potrzebować.
- Używać zrzutów screen state, a nie wyłącznie screenshotów, bo pixel output może się różnić przez fonty i rasteryzację.
- Dodawać fixtures dla popularnych programów TUI i realnych sekwencji.

## 4. Fuzzing i odporność

- Fuzz parser bytes.
- Fuzz screen operations (random sequences of resize/erase/insert/scroll/write).
- Fuzz OSC/CSI parameter parsing and image protocol payloads.
- Invariants: brak panic, brak overflow, brak nieograniczonego wzrostu, brak naruszenia wide-cell invariants.
- Ustalić maksymalny czas i maksymalny rozmiar pojedynczego wejścia.
- Po znalezieniu błędu: zredukować corpus do minimalnego przypadku i dodać zwykły regression test.
- Rozważyć cargo-fuzz/libFuzzer oraz sanitizery tam, gdzie są dostępne.

## 5. Benchmark baseline — co mierzyć

Nie wpisywać arbitralnych targetów FPS/MB/s przed pomiarem. Najpierw zebrać baseline na określonym sprzęcie, OS, compositorze, fontach, rozmiarze okna i wersji kompilatora.

### Startup
- Czas procesu do pierwszego widocznego frame.
- Cold start i warm start.
- Czas font discovery i ładowania konfiguracji.
- Peak RSS podczas startu.

### Input latency
- Klawisz → bajty do PTY.
- PTY output → parser update.
- Parser update → frame ready.
- Frame ready → compositor presentation (jeśli można wiarygodnie zmierzyć).
- Raportować p50/p95/p99, nie tylko średnią.

### Throughput
- ASCII plain text.
- UTF-8 i CJK.
- SGR-heavy output.
- OSC/CSI-heavy.
- Duży output z `cat`/generatora.
- Scroll-heavy output.
- Benchmark w tym samym rozmiarze terminala i z tym samym fontem.

### Rendering
- Full repaint.
- Single-cell update.
- Dirty row.
- Scroll one line.
- Resize.
- Cold/warm glyph cache.
- Pixel conversion CPU→SHM.

### Memory
- Idle RSS.
- RSS po starcie shell.
- RSS po 100k/1M wierszy scrollback.
- Peak podczas dużego obrazu/wideo.
- Heap allocation count i bytes.
- Cache bytes i eviction count.
- Memory plateau po długim soak teście.

### Responsiveness under load
- Wpisywanie podczas intensywnego outputu.
- Wpisywanie podczas decode obrazów/wideo.
- Scrollback podczas intensywnego outputu.
- Resize podczas aktywnego PTY.
- Długi test z wieloma redraw requests.

## 6. Narzędzia profilujące

### Criterion
- Dodać benchmarki w `benches/` dla parsera, core, scrollback i renderer.
- Używać Criterion do statystycznych pomiarów wall-clock i regresji.
- Profilować sam benchmark przez `--profile-time` lub uruchomić binarkę benchmarku bez analizy statystycznej.
- Wyniki zachowywać jako artefakty; nie porównywać różnych maszyn bez normalizacji.

### Linux perf i flamegraph
```bash
cargo install flamegraph
cargo flamegraph --release --bench parser
```
- Użyć `perf` do CPU cycles, instructions, cache misses, branch misses i context switches.
- Sprawdzić czy hotspot to parser, memory copy, rasteryzacja, font shaping czy synchronizacja.
- Flamegraph pokazuje gdzie zużywany jest CPU; nie mówi sam z siebie, czy zmiana poprawi latency.

### Pamięć
- `heaptrack ./target/release/underterm` — śledzenie alokacji, call stacks, tymczasowych alokacji i potencjalnych wycieków.
- `dhat` — heap profiling i ad hoc allocation profiling; tylko build diagnostyczny, bo allocator instrumentujący spowalnia program.
- `/usr/bin/time -v` — peak RSS i podstawowe dane procesu.
- `/proc/<pid>/status`, `smaps_rollup` — obserwacja RSS/PSS i mapowań.
- Nie wybierać globalnego allocatora na podstawie pojedynczego benchmarku; porównać obciążenie terminala, cache i PTY.

### System i grafika
- `perf stat` do liczników sprzętowych.
- `strace -c` do kosztów syscall (tylko diagnostycznie — narzut zmienia wyniki).
- `WAYLAND_DEBUG=1` do diagnozy protokołu, nie do benchmarków wydajności.
- GPU profiler odpowiedni dla użytego backendu dopiero po wprowadzeniu GPU.

## 7. Jak wykonywać eksperyment wydajnościowy

1. Zapisz commit, wersję Rust, kernel, CPU, RAM, compositor, font i rozdzielczość.
2. Użyj release build z debug symbols, jeśli profiler ich potrzebuje.
3. Uruchom benchmark kilka razy i zanotuj medianę/percentyle.
4. Zrób profil CPU i/lub heap.
5. Wybierz jeden hotspot i jedną hipotezę.
6. Zmień tylko ten obszar.
7. Uruchom wszystkie testy poprawności.
8. Powtórz benchmark na identycznych warunkach.
9. Sprawdź memory, latency i throughput — optymalizacja jednego nie może ukrywać regresji drugiego.
10. Zapisz wynik i decyzję; jeśli różnica jest w granicach szumu, nie komplikuj kodu.

## 8. CI — zalecane rozszerzenia

Obecny workflow wykonuje Rust-only guard, rustfmt, workspace tests i Clippy. Kolejne etapy:
- [ ] `cargo doc --workspace --no-deps`.
- [ ] Test MSRV 1.85 oraz stable.
- [ ] Linux test matrix; później inne wspierane platformy.
- [ ] Fuzz smoke job z ograniczonym czasem.
- [ ] Dependency audit.
- [ ] Benchmark smoke (nie pełne noisy wall-clock threshold w zwykłym CI).
- [ ] Nightly job dla Miri/sanitizer jeśli wybrane komponenty są kompatybilne.
- [ ] Artefakty benchmarków i porównania względem baseline.
- [ ] Release build smoke test.

## 9. Zasady interpretacji wyników

- Szybkość parsera w MB/s nie oznacza niskiej latencji wpisywania.
- Niski RSS w idle nie oznacza niskiego peak RSS przy obrazach.
- FPS bez input-to-photon latency może ukrywać opóźnienia.
- Dirty rendering nie pomoże, jeśli parser/PTY blokuje event loop.
- GPU może pogorszyć małe aktualizacje przez upload/synchronizację.
- Cache poprawia throughput, ale może zwiększyć RSS; musi mieć budżet.
- SIMD i unsafe nie są automatycznie szybsze.
- Wyniki z debug build nie są reprezentatywne dla release.
- Każdy benchmark musi opisywać scenariusz i środowisko.


## 10. Dodatkowe wymagania z researchu

### Conformance harness
- [ ] Zbudować headless harness terminal core niezależny od GUI.
- [ ] Rozważyć esctest jako automatyczny zestaw sekwencji po sprawdzeniu licencji i integracji CI.
- [ ] Używać vttest jako testu manualnego; zapisywać wersję i wyniki.
- [ ] Dla każdego testu określić oracle: byte response, terminal state, screenshot/golden czy ręczna inspekcja.
- [ ] Nie traktować wszystkich scenariuszy vttest jako automatycznie gate'owalnych.

### Unicode fixtures
- [ ] Przypiąć wersję UCD/Unicode do release'u.
- [ ] Wykorzystać GraphemeBreakTest, EastAsianWidth, LineBreak i emoji-test.
- [ ] Testować ambiguous width z CJK on/off.
- [ ] Testować emoji ZWJ i variation selectors na poziomie całego stringa/grapheme.
- [ ] Oddzielić testy segmentation, cell width, shaping i raster output.

### Wayland integration
- [ ] Testować buffer release niezależnie od frame callback; symulować opóźnione release.
- [ ] Testować fractional scaling 1.0, 1.25, 1.5, 1.75 i 2.0 z rounding i viewporter.
- [ ] Testować presentation feedback i fallback bez global.
- [ ] Testować bind najwyższej wersji globalu nieprzekraczającej wersji serwera.
- [ ] IME: preedit, commit, cancel, focus enter/leave i multi-seat.

### PTY / scheduler
- [ ] Test drop session i sprawdzić shutdown/reap zgodnie z polityką.
- [ ] Test escalation HUP/TERM, timeout, KILL i wait/reap.
- [ ] Test flood output z jednoczesnym wpisywaniem; mierzyć p99 input latency.
- [ ] Test queue saturation/backpressure i fairness.

### Renderer/font experiments
- [ ] Benchmark fontdue vs cosmic-text dla ASCII, CJK, emoji, fallback i cold start.
- [ ] Mierzyć allocations/frame i cache bytes.
- [ ] Testować persistent shaping context/cache i eviction.
- [ ] Dodać frame-to-present measurement z Wayland presentation-time.


## 11. Benchmarki porównawcze — dodatkowe wnioski

- [ ] Dodać zestawy workloadów podobne do VTE benchmark / Termbench: dense cells, long lines, scrolling (full/partial/top/bottom region), Unicode/CJK/emoji, kolor per cell, CSI-heavy, image payload.
- [ ] Mierzyć osobno throughput parsowania i czas do prezentacji. Benchmark typu cat + DSR może sprawdzić, czy parser przetworzył strumień przed odpowiedzią, ale nie dowodzi, że ostatnia klatka została już pokazana.
- [ ] Dla każdej tabeli wyników podać dokładny commit, wersję terminala, OS/kernel, CPU/GPU, compositor, font, rozmiar okna, scrollback limit, build profile, rozgrzanie cache i liczbę powtórzeń.
- [ ] Raportować medianę, p90/p95/p99 i rozrzut; nie tylko średnią.
- [ ] Nie używać wyników z różnych rozmiarów okna, fontów i maszyn do rankingu.
- [ ] Uwzględnić power/CPU idle i memory footprint; na terminalu ważna jest też praca bez aktywnego outputu.
- [ ] Traktować feature matrices (np. terminfo.dev) jako testowe snapshoty, nie normatywne specyfikacje.
- [ ] Nie przepisywać architektury na podstawie marketingowych deklaracji szybkości konkurencji. Z kodu referencyjnego wyciągać hipotezy, a decyzje potwierdzać własnym profilem.
- [ ] Dodać baseline compatibility profile inspirowany popularnymi terminalami: core VT, modern TUI, rich protocols, Unicode, graphics i IME; raportować każdą kategorię osobno.

Źródła benchmarków i architektury: [Warp performance benchmarks](https://docs.warp.dev/terminal/comparisons/performance/), [Terminfo.dev](https://terminfo.dev/), [Ghostty architecture notes](https://github.com/ghostty-org/ghostty/blob/main/README.md), [Tern benchmark study](https://web.stanford.edu/~kaicui/projects/tern/).
