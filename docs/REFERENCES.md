# underterm-rs — źródła, specyfikacje i dokumentacja techniczna

> Lista referencji do implementacji i planowania rewrite'u. Linki oznaczone jako „sprawdzone przy przygotowaniu dokumentacji” zostały otwarte/zweryfikowane podczas opracowania dokumentów 2026-12-31. Nie przypisujemy wstecznie każdej strony do wcześniejszych commitów, jeśli nie ma zapisu potwierdzającego, że była wtedy czytana.

## 1. Źródło projektu i porównanie zachowania

- [Upstream underterm — GitHub](https://github.com/tarilka0gg/underterm) — oryginalny projekt, struktura i zachowanie do porównania. To referencja, nie zależność runtime rewrite'u.
- [underterm-rs — rust-rewrite](https://github.com/yhymid/underterm-rs/tree/rust-rewrite) — docelowa gałąź Rust.
- [Bazowy commit implementacji](https://github.com/yhymid/underterm-rs/commit/b019e0fea7bd5dc8dca9d7a564f118f2929209fc) — stan kodu runtime opisywany w dokumentacji; późniejsze commity w serii researchowej aktualizują dokumentację.
- [CI run #181](https://github.com/yhymid/underterm-rs/actions/runs/52269838127) — ostatni sprawdzony zielony workflow dla aktualnego HEAD.

## 2. Rust i Cargo

- [The Rust Programming Language](https://doc.rust-lang.org/book/) — ownership, borrowing, concurrency, error handling.
- [Rust Standard Library](https://doc.rust-lang.org/std/) — API standardowe.
- [Rust Reference](https://doc.rust-lang.org/reference/) — szczegóły języka.
- [The Cargo Book](https://doc.rust-lang.org/cargo/) — workspace, features, dependencies, profiles, lockfile.
- [Rust Clippy](https://doc.rust-lang.org/clippy/) — linty i jakość kodu.
- [rustfmt](https://github.com/rust-lang/rustfmt) — formatowanie i check w CI.
- [Rustdoc Book](https://doc.rust-lang.org/rustdoc/) — dokumentacja API.

## 3. Parser terminala i protokoły VT

- [XTerm Control Sequences — Thomas Dickey](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) — najważniejsza referencja dla CSI, ESC, OSC, DEC/xterm modes i odpowiedzi terminala. **Sprawdzone przy przygotowaniu dokumentacji.**
- [ECMA-48](https://www.ecma-international.org/publications-and-standards/standards/ecma-48/) — standard sterowania terminalami.
- [vte crate](https://crates.io/crates/vte) — biblioteka parsera VT używana przez `underterm-parser`.
- [Unicode Standard Annex #11 — East Asian Width](https://www.unicode.org/reports/tr11/) — szerokość znaków; **sprawdzone przy przygotowaniu dokumentacji.**
- [Unicode Standard Annex #29 — Text Segmentation](https://www.unicode.org/reports/tr29/) — grapheme clusters i segmentacja tekstu; **sprawdzone przy przygotowaniu dokumentacji.**
- [Unicode Core Specification](https://www.unicode.org/versions/latest/) — normatywne informacje o Unicode.

## 4. Wayland

- [Wayland Protocol Documentation / Explorer](https://wayland.app/protocols/) — core protocol, xdg-shell, SHM i rozszerzenia; **sprawdzone przy przygotowaniu dokumentacji.**
- [wayland-client — crates.io](https://crates.io/crates/wayland_client) — Rust client API; aktualnie zweryfikowany listing wskazywał wersję 0.31.15, ale wersję zależności trzeba dobrać i przypiąć w Cargo.lock w momencie implementacji.
- [wayland-client API docs](https://docs.rs/wayland-client/latest/wayland_client/) — Connection, EventQueue, Dispatch i proxy objects.
- [wayland-protocols API docs](https://docs.rs/wayland-protocols/latest/wayland_protocols/) — wygenerowane bindingi rozszerzeń, w tym xdg-shell; **sprawdzone przy przygotowaniu dokumentacji**.
- [Wayland-rs project docs](https://smithay.github.io/wayland-rs/) — przegląd crate'ów.
- [Wayland core protocol XML](https://gitlab.freedesktop.org/wayland/wayland/-/blob/main/protocol/wayland.xml) — źródło protokołu core.
- [wayland-protocols repository](https://gitlab.freedesktop.org/wayland/wayland-protocols) — źródła XML protokołów.

## 5. Renderer, grafika i wydajność terminala

- [Kitty Graphics Protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/) — docelowy protokół grafiki; **sprawdzone przy przygotowaniu dokumentacji**.
- [Kitty performance notes](https://github.com/kovidgoyal/kitty/blob/master/docs/performance.rst) — podejście do latency, redraw pacing, glyph cache i throughput; **sprawdzone przy przygotowaniu dokumentacji**.
- [fontdue](https://crates.io/crates/fontdue) — obecna rasteryzacja CPU.
- [FreeType](https://freetype.org/) — font rasterization.
- [HarfBuzz](https://harfbuzz.github.io/) — shaping i ligatury.
- [Pixman](https://pixman.org/) — referencja do compositing/blending, nie obowiązkowa zależność.
- [Sixel](https://www.vt100.net/docs/vt3xx-gp/chapter14.html) — dodatkowy protokół grafiki do rozważenia poza MVP.

## 6. Testy i benchmarki

- [Cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html) — unit/integration tests.
- [Criterion.rs](https://criterion-rs.github.io/book/) — statystyczne benchmarki; profiling workflow **sprawdzone przy przygotowaniu dokumentacji**.
- [Criterion profiling](https://criterion-rs.github.io/book/user_guide/profiling.html) — profilowanie benchmark executable.
- [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph) — CPU flamegraphs przez perf; **sprawdzone przy przygotowaniu dokumentacji**.
- [heaptrack](https://github.com/KDE/heaptrack) — heap allocation profiling na Linux; **sprawdzone przy przygotowaniu dokumentacji**.
- [dhat crate](https://docs.rs/dhat/latest/dhat/) — heap/ad-hoc profiling; należy pamiętać o narzucie instrumentacji i ograniczeniach; **sprawdzone przy przygotowaniu dokumentacji**.
- [iai-callgrind](https://github.com/iai-callgrind/iai-callgrind) — deterministyczne pomiary instrukcji/cache i integracja z Valgrind; **sprawdzone przy przygotowaniu dokumentacji**.
- [Linux perf](https://perf.wiki.kernel.org/) — CPU counters i sampling.
- [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) — fuzzing Rust.
- [Miri](https://github.com/rust-lang/miri) — wykrywanie części klas błędów w unsafe i modelu pamięci; nie zastępuje testów integracyjnych.
- [Rust Performance Book](https://nnethercote.github.io/perf-book/) — praktyki optymalizacji Rust.

## 7. Biblioteki obecne w workspace

Z manifestów gałęzi `rust-rewrite`:
- `vte = 0.15` — parser VT.
- `unicode-width = 0.2` — szerokość znaków.
- `portable-pty = 0.9` — PTY.
- `fontdue = 0.9` — rasteryzacja fontów.
- Crate'y lokalne łączone przez path dependencies.

Planowane biblioteki, których **nie dodano jeszcze**:
- `wayland-client`, `wayland-protocols` — prawdziwy Wayland client.
- `x11rb` — X11 protocol client.
- HarfBuzz/FreeType bindings — shaping/rasteryzacja, wybór wymaga ADR.
- Criterion / iai-callgrind / cargo-fuzz / heaptrack — narzędzia developerskie, nie runtime dependencies.

Wersje zewnętrznych crate'ów zmieniają się. Przed dodaniem zależności:
1. sprawdź docs.rs i crates.io;
2. sprawdź MSRV, licencję, feature flags i zależności natywne;
3. sprawdź, czy nie wymusza C runtime/build dependencies sprzecznych z polityką Rust-only;
4. dodaj dependency z minimalnymi feature flags;
5. wygeneruj i commituj Cargo.lock;
6. zweryfikuj build z `--locked` i na MSRV.

## 8. Jak korzystać z referencji

- XTerm ctlseqs: źródło zachowania parsera i odpowiedzi terminala.
- Unicode UAX #11/#29: źródło semantyki szerokości i segmentacji; nie implementować grapheme logic wyłącznie na podstawie `char`.
- Wayland protocol XML + wayland-rs docs: źródło poprawnego lifecycle obiektów i kolejności request/event.
- Kitty Graphics Protocol: źródło semantyki transportu i placementów.
- Criterion/perf/flamegraph/heaptrack: pomiar, nie specyfikacja funkcjonalna.
- Upstream underterm: porównanie feature set i zachowania, ale nie kopiowanie C do branch Rust.

**Uwaga o historii researchu:** dostępny zapis wcześniejszej pracy potwierdza wykorzystanie upstream repo jako behavioral reference i planowanie Wayland/VT/renderera. Nie zachował kompletnej historii wszystkich otwartych stron z tamtych sesji. Dlatego linki powyżej są uczciwie opisane jako referencje projektu i strony sprawdzone przy przygotowaniu tej dokumentacji, a nie jako rzekoma kompletna lista historycznych wejść z każdego poprzedniego commita.


## 9. Dodatkowe źródła z drugiego research pass
Pełny opis 123 źródeł i wnioski: [RESEARCH_INDEX.md](RESEARCH_INDEX.md).

- [Alacritty](https://github.com/alacritty/alacritty)
- [Kitty performance](https://github.com/kovidgoyal/kitty/blob/master/docs/performance.rst)
- [Foot](https://codeberg.org/dnkl/foot)
- [WezTerm](https://github.com/wez/wezterm)
- [Ghostty](https://github.com/ghostty-org/ghostty)
- [Contour internals](https://contour-terminal.org/internals/)
- [Contour VT conformance](https://github.com/contour-terminal/contour/blob/master/docs/internals/vt-conformance.md)
- [esctest](https://github.com/contour-terminal/esctest)
- [Wayland protocol model](https://wayland.freedesktop.org/docs/book/Protocol.html)
- [xdg-shell](https://wayland.app/protocols/xdg-shell)
- [fractional-scale-v1](https://wayland.app/protocols/fractional-scale-v1)
- [viewporter](https://wayland.app/protocols/viewporter)
- [presentation-time](https://wayland.app/protocols/presentation-time)
- [linux-dmabuf-v1](https://wayland.app/protocols/linux-dmabuf-v1)
- [text-input-v3](https://wayland.app/protocols/xx-text-input-v3)
- [x11rb](https://docs.rs/x11rb/latest/x11rb/)
- [unicode-width](https://docs.rs/unicode-width/latest/unicode_width/)
- [unicode-segmentation](https://docs.rs/unicode-segmentation/latest/unicode_segmentation/)
- [cosmic-text](https://docs.rs/cosmic-text/latest/cosmic_text/)
- [swash](https://docs.rs/swash/latest/swash/shape/)
- [calloop](https://docs.rs/calloop/latest/calloop/)
- [mio](https://docs.rs/mio/latest/mio/)
- [Tokio process lifecycle](https://docs.rs/tokio/latest/tokio/process/)
- [Rust Performance Book profiling](https://nnethercote.github.io/perf-book/profiling.html)
- [samply](https://github.com/mstange/samply)
- [cargo-nextest](https://nexte.st/)
- [proptest](https://docs.rs/proptest/latest/proptest/)
- [insta](https://insta.rs/)
- [cargo-deny](https://embarkstudios.github.io/cargo-deny/)
- [UAX #14](https://www.unicode.org/reports/tr14/)
- [UTS #51](https://www.unicode.org/reports/tr51/)
- [UAX #44](https://www.unicode.org/reports/tr44/)
- [UAX #9](https://www.unicode.org/reports/tr9/)
- [UAX #15](https://www.unicode.org/reports/tr15/)
- [Unicode UCD](https://www.unicode.org/ucd/)
