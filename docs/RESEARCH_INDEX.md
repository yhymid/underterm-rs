# underterm-rs — katalog researchu technicznego

> Aktualizacja: 2026-12-31. Katalog zawiera 134 odrębne referencje zebrane w researchu. Oznaczenie „sprawdzone” oznacza, że strona lub jej indeksowana treść została zweryfikowana w tym researchu; nie oznacza przeczytania każdej strony w całości. Nie jest to deklaracja 1000 przeczytanych witryn. Normatywne specyfikacje mają pierwszeństwo przed blogami, kopiami i materiałami wtórnymi.

## Jak korzystać
- Normatywne/specyfikacja: definiuje protokół lub algorytm.
- API/reference: dokumentuje bibliotekę; przed dodaniem sprawdzić MSRV, licencję, feature flags i natywne build dependencies.
- Kod referencyjny: pokazuje rzeczywiste rozwiązania, ale nie jest automatycznie specyfikacją.
- Test/benchmark: określić oracle i ograniczenia testu.

## A. Upstream i konkurencyjne implementacje
1. [Upstream underterm](https://github.com/tarilka0gg/underterm) — źródłowy projekt C; behavioral reference, nie runtime dependency.
2. [underterm-rs](https://github.com/yhymid/underterm-rs/tree/rust-rewrite) — docelowa gałąź.
3. [Alacritty](https://github.com/alacritty/alacritty) — Rust, event loop, terminal state, renderer.
4. [Kitty source](https://github.com/kovidgoyal/kitty) — GPU glyph cache, parser, keyboard/graphics protocols.
5. [Kitty performance notes](https://github.com/kovidgoyal/kitty/blob/master/docs/performance.rst) — latency, smooth scroll, CPU, glyph cache, child IO, redraw pacing. Sprawdzone.
6. [Foot](https://codeberg.org/dnkl/foot) — lekki natywny Wayland terminal, benchmarki, font fallback, IME, synchronized updates, Sixel.
7. [Foot docs mirror](https://github.com/yonasBSD/foot) — pomocnicza dokumentacja; preferować upstream Codeberg.
8. [WezTerm](https://github.com/wez/wezterm) — terminal/mux, renderer i platform backends.
9. [Ghostty](https://github.com/ghostty-org/ghostty) — nowoczesna implementacja terminala.
10. [Contour internals](https://contour-terminal.org/internals/) — threading i przepływ input/output.
11. [Contour VT conformance](https://github.com/contour-terminal/contour/blob/master/docs/internals/vt-conformance.md) — harness esctest/vttest i golden screen dumps.
12. [GNOME VTE](https://gitlab.gnome.org/GNOME/vte) — biblioteka terminalowa.
13. [libvterm](https://www.leonerd.org.uk/code/libvterm/) — niezależny parser/model terminala.
14. [xterm](https://invisible-island.net/xterm/) — referencja kompatybilności.

## B. Normy terminala i VT
15. [XTerm Control Sequences HTML](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) — CSI, ESC, OSC, DCS, DEC modes i odpowiedzi. Sprawdzone.
16. [XTerm Control Sequences PDF](https://invisible-island.net/xterm/ctlseqs/ctlseqs.pdf) — archiwizowalna wersja; wynik wskazywał xterm patch #411 z 2026-08-23.
17. [ECMA-48](https://www.ecma-international.org/publications-and-standards/standards/ecma-48/) — standard control functions.
18. [vte Rust crate](https://docs.rs/vte/latest/vte/) — ANSI/VTE parser, Paul Williams state machine i Perform callbacks; wersja dokumentacji 0.15.0. Sprawdzone.
19. [vte source](https://github.com/alacritty/vte) — implementacja parsera.
20. [VTTEST](https://www.invisible-island.net/vttest/vttest.html) — interaktywny test VT100/220/420/xterm; nie jest kompletnym automatycznym oracle. Sprawdzone.
21. [esctest](https://github.com/contour-terminal/esctest) — automatyczne testy sekwencji escape.
22. [terminfo(5)](https://man7.org/linux/man-pages/man5/terminfo.5.html) — terminal capabilities.
23. [ncurses terminfo](https://invisible-island.net/ncurses/man/terminfo.5.html) — szczegółowa dokumentacja terminfo.
24. [Kitty keyboard protocol](https://github.com/kovidgoyal/kitty/blob/master/docs/keyboard-protocol.rst) — modyfikatory, press/release/repeat i jednoznaczne kodowanie klawiszy. Sprawdzone.
25. [Kitty graphics protocol](https://github.com/kovidgoyal/kitty/blob/master/docs/graphics-protocol.rst) — transport, placement, alpha, tekst nad/pod grafiką, scroll. Sprawdzone.
26. [OSC 52 / OSC 8](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) — clipboard i hyperlinks; wymagają polityki bezpieczeństwa.

## C. Unicode i typografia
27. [UAX #11 East Asian Width](https://www.unicode.org/reports/tr11/) — width property i ambiguous width; nie jest gotowym algorytmem terminal cell width. Unicode 18.0 rev. 46. Sprawdzone.
28. [UAX #29 Text Segmentation](https://www.unicode.org/reports/tr29/) — extended grapheme clusters; Unicode 18.0 rev. 49. Sprawdzone.
29. [UAX #14 Line Breaking](https://www.unicode.org/reports/tr14/) — break opportunities, odrębne od terminal autowrap.
30. [UTS #51 Emoji](https://www.unicode.org/reports/tr51/) — emoji sequences, presentation selectors i modifiers; Unicode 18.0 rev. 31. Sprawdzone.
31. [UAX #9 Bidirectional Algorithm](https://www.unicode.org/reports/tr9/) — tekst RTL; decyzja produktowa.
32. [UAX #15 Normalization](https://www.unicode.org/reports/tr15/) — NFC/NFD; nie normalizować bezrefleksyjnie danych programów.
33. [UAX #44 UCD](https://www.unicode.org/reports/tr44/) — format i semantyka Unicode Character Database.
34. [Unicode UCD](https://www.unicode.org/ucd/) — wersjonowane dane i pliki testowe. Sprawdzone.
35. [EastAsianWidth.txt](https://www.unicode.org/Public/UCD/latest/ucd/EastAsianWidth.txt) — dane EAW.
36. [GraphemeBreakProperty.txt](https://www.unicode.org/Public/UCD/latest/ucd/auxiliary/GraphemeBreakProperty.txt) — klasy grapheme break.
37. [GraphemeBreakTest.txt](https://www.unicode.org/Public/UCD/latest/ucd/auxiliary/GraphemeBreakTest.txt) — oficjalne testy segmentacji.
38. [LineBreak.txt](https://www.unicode.org/Public/UCD/latest/ucd/LineBreak.txt) — klasy line break.
39. [emoji-test.txt](https://www.unicode.org/Public/UCD/latest/ucd/emoji/emoji-test.txt) — testowe sekwencje emoji.
40. [unicode-width](https://docs.rs/unicode-width/latest/unicode_width/) — width dla char/str, emoji sequences, CJK feature. Sprawdzone.
41. [unicode-segmentation](https://docs.rs/unicode-segmentation/latest/unicode_segmentation/) — UAX #29. Sprawdzone.
42. [unicode-linebreak](https://docs.rs/unicode-linebreak/latest/unicode_linebreak/) — UAX #14.
43. [HarfBuzz manual](https://harfbuzz.github.io/) — shaping i glyph positioning. Sprawdzone.
44. [FreeType](https://freetype.org/freetype2/docs/) — font loading/rasterization.
45. [fontdue](https://docs.rs/fontdue/latest/fontdue/) — obecny CPU rasterizer.
46. [cosmic-text](https://docs.rs/cosmic-text/latest/cosmic_text/) — font discovery/fallback, shaping, layout, opcjonalny swash rasterizer. Sprawdzone.
47. [swash shaping](https://docs.rs/swash/latest/swash/shape/) — shaping contexts i cache; utrzymanie kontekstu amortyzuje alokacje. Sprawdzone.
48. [fontconfig](https://www.freedesktop.org/wiki/Software/fontconfig/) — font discovery/matching/cache.
49. [libxkbcommon](https://xkbcommon.org/) — keymap, keyboard state, compose i layout.

## D. Wayland i Linux graphics
50. [Wayland protocol specification](https://wayland.freedesktop.org/docs/html/) — display, registry, compositor, shm, buffers, data devices. Sprawdzone.
51. [Wayland protocol/model](https://wayland.freedesktop.org/docs/book/Protocol.html) — asynchroniczny request/event model. Sprawdzone.
52. [Wayland Explorer](https://wayland.app/protocols/) — katalog protokołów/statusów.
53. [wayland-rs](https://github.com/Smithay/wayland-rs) — Rust ecosystem.
54. [wayland-client docs](https://docs.rs/wayland-client/latest/wayland_client/) — Connection, EventQueue, Dispatch; wersja 0.31.15. Sprawdzone.
55. [Connection API](https://docs.rs/wayland-client/latest/wayland_client/struct.Connection.html) — connect_to_env, flush, prepare_read, roundtrip. Sprawdzone.
56. [EventQueue API](https://docs.rs/wayland-client/latest/wayland_client/struct.EventQueue.html) — dispatch_pending/blocking_dispatch.
57. [wayland-protocols](https://docs.rs/wayland-protocols/latest/wayland_protocols/) — extension bindings.
58. [xdg-shell](https://wayland.app/protocols/xdg-shell) — toplevel configure, geometry i lifecycle. Sprawdzone.
59. [Wayland core protocol](https://wayland.app/protocols/wayland) — wl_shm, wl_buffer, data devices.
60. [fractional-scale-v1](https://wayland.app/protocols/fractional-scale-v1) — preferred fractional scale w jednostkach 1/120; wymaga viewporter. Sprawdzone.
61. [viewporter](https://wayland.app/protocols/viewporter) — crop/scale buffer niezależnie od surface size. Sprawdzone.
62. [presentation-time](https://wayland.app/protocols/presentation-time) — feedback rzeczywistego czasu prezentacji. Sprawdzone.
63. [linux-dmabuf-v1](https://wayland.app/protocols/linux-dmabuf-v1) — GPU buffer sharing, format/modifier i coherency. Sprawdzone.
64. [primary-selection](https://wayland.app/protocols/primary-selection-unstable-v1) — primary selection. Sprawdzone.
65. [text-input-v3](https://wayland.app/protocols/xx-text-input-v3) — IME composition; strona oznacza protokół jako experimental. Sprawdzone.
66. [xdg-activation-v1](https://wayland.app/protocols/xdg-activation-v1) — activation tokens; staging. Sprawdzone.
67. [keyboard-shortcuts-inhibit](https://wayland.app/protocols/keyboard-shortcuts-inhibit-unstable-v1) — opcjonalne przejmowanie skrótów.
68. [Linux DMA-BUF docs](https://docs.kernel.org/driver-api/dma-buf.html) — kernel sharing/synchronization.
69. [memfd_create(2)](https://man7.org/linux/man-pages/man2/memfd_create.2.html) — anonymous file-backed memory.
70. [mmap(2)](https://man7.org/linux/man-pages/man2/mmap.2.html) — mapping semantics.
71. [Sway](https://github.com/swaywm/sway) — wlroots compositor do testów.
72. [Weston](https://gitlab.freedesktop.org/wayland/weston) — reference compositor.
73. [KWin](https://github.com/KDE/kwin) — KDE compositor.
74. [Mutter](https://gitlab.gnome.org/GNOME/mutter) — GNOME compositor.

## E. X11
75. [x11rb](https://docs.rs/x11rb/latest/x11rb/) — Rust X11 protocol client, feature flags; wersja 0.14.0. Sprawdzone.
76. [x11rb-protocol](https://docs.rs/x11rb-protocol/latest/x11rb_protocol/) — protocol data bez I/O. Sprawdzone.
77. [X.Org protocol docs](https://www.x.org/releases/current/doc/) — core/extensions.
78. [ICCCM](https://www.x.org/releases/current/doc/xorg-docs/icccm/icccm.html) — inter-client conventions.
79. [EWMH](https://specifications.freedesktop.org/wm-spec/latest/) — window manager hints.
80. [XKB protocol](https://www.x.org/releases/current/doc/xorg-docs/input/XKB-Protocol.html) — keyboard extension.
81. [XInput2](https://www.x.org/releases/current/doc/inputproto/XI2proto.txt) — input devices/events.
82. [MIT-SHM](https://www.x.org/releases/current/doc/xextproto/shm.html) — shared memory X extension.

## F. PTY, procesy i event loop
83. [pty(7)](https://man7.org/linux/man-pages/man7/pty.7.html) — PTY master/slave i UNIX 98 lifecycle. Sprawdzone.
84. [pts(4)](https://man7.org/linux/man-pages/man4/pts.4.html) — slave devices.
85. [openpty(3)](https://man7.org/linux/man-pages/man3/openpty.3.html) — allocate PTY pair.
86. [TIOCSWINSZ](https://man7.org/linux/man-pages/man2/TIOCSWINSZ.2const.html) — resize i SIGWINCH.
87. [termios(3)](https://man7.org/linux/man-pages/man3/termios.3.html) — line discipline.
88. [portable-pty](https://docs.rs/portable-pty/latest/portable_pty/) — obecna workspace PTY abstraction.
89. [mio](https://docs.rs/mio/latest/mio/) — low-level nonblocking readiness. Sprawdzone.
90. [mio Waker](https://docs.rs/mio/latest/mio/struct.Waker.html) — cross-thread wakeup. Sprawdzone.
91. [calloop](https://docs.rs/calloop/latest/calloop/) — callback event loop; opis skupia się na lekkim oczekiwaniu na event sources. Sprawdzone.
92. [Tokio process](https://docs.rs/tokio/latest/tokio/process/) — async child lifecycle; drop Child nie musi kończyć procesu, reaping jest ważny. Sprawdzone.
93. [epoll(7)](https://man7.org/linux/man-pages/man7/epoll.7.html) — Linux readiness API.
94. [io_uring](https://docs.kernel.org/io_uring/) — alternatywny async IO; benchmark przed adopcją.
95. [crossbeam-channel](https://docs.rs/crossbeam-channel/latest/crossbeam_channel/) — bounded channels/select.
96. [flume](https://docs.rs/flume/latest/flume/) — channels z async integration.

## G. Testowanie, fuzzing i profilowanie
97. [Rust Performance Book](https://nnethercote.github.io/perf-book/) — profiling-first optimization.
98. [Performance Book profiling](https://nnethercote.github.io/perf-book/profiling.html) — perf, Instruments, VTune, samply, flamegraph, Callgrind, DHAT. Sprawdzone.
99. [Criterion](https://criterion-rs.github.io/book/) — statistical microbenchmarks.
100. [iai-callgrind](https://github.com/iai-callgrind/iai-callgrind) — instruction/callgrind benchmarking.
101. [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph) — flamegraphs. Sprawdzone.
102. [Linux perf](https://perf.wiki.kernel.org/) — sampling/hardware counters.
103. [heaptrack](https://github.com/KDE/heaptrack) — heap allocation call stacks.
104. [dhat](https://docs.rs/dhat/latest/dhat/) — heap profiling.
105. [samply](https://github.com/mstange/samply) — sampling profiler.
106. [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) — libFuzzer harnesses.
107. [Miri](https://github.com/rust-lang/miri) — selected memory/UB checks.
108. [proptest](https://docs.rs/proptest/latest/proptest/) — property testing/shrinking.
109. [quickcheck](https://docs.rs/quickcheck/latest/quickcheck/) — property testing.
110. [insta](https://insta.rs/) — snapshot testing.
111. [cargo-nextest](https://nexte.st/) — test runner/retries/partitioning.
112. [cargo-audit](https://rustsec.org/) — RustSec audit.
113. [cargo-deny](https://embarkstudios.github.io/cargo-deny/) — licenses/advisories/bans/sources.
114. [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) — opt-level, LTO, codegen-units, strip, panic.
115. [perf stat](https://man7.org/linux/man-pages/man1/perf-stat.1.html) — cycles, instructions, cache, context switches.
116. [strace](https://strace.io/) — syscall tracing; avoid measuring performance with tracing enabled.

## H. Multimedia i bezpieczeństwo
117. [Rust image crate](https://docs.rs/image/latest/image/) — decoding; set dimension/allocation limits.
118. [FFmpeg docs](https://ffmpeg.org/documentation.html) — codec/decode/hardware acceleration reference.
119. [FFmpeg codecs](https://ffmpeg.org/ffmpeg-codecs.html) — codec behavior.
120. [RustSec advisory database](https://github.com/RustSec/advisory-db) — crate security advisories.
121. [OWASP Denial of Service Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Denial_of_Service_Cheat_Sheet.html) — resource exhaustion principles.
122. [XDG Desktop Portal](https://flatpak.github.io/xdg-desktop-portal/) — desktop-mediated permissions/integrations.
123. [AT-SPI](https://gnome.pages.gitlab.gnome.org/at-spi2-core/) — Linux accessibility.

## I. Wnioski badawcze — decyzje i wymagania
1. Wayland configure/ack/commit, buffer release i frame callback to odrębne mechanizmy. Ack serial potwierdza konfigurację; release pozwala ponownie użyć bufor; frame callback steruje pacing redraw.
2. Fractional scale wymaga osobnego typu skali w 120ths i współpracy z viewporter. Nie sprowadzać tego do integer scale.
3. wp_presentation może raportować rzeczywisty czas prezentacji; wykorzystać do frame latency, nie tylko FPS.
4. DMA-BUF nie oznacza automatycznie zero-copy. Potrzebne format/modifier feedback, synchronizacja, coherency i poprawne ownership. SHM jest rozsądnym MVP.
5. IME jest osobnym wejściowym kanałem; text-input-v3 w badanej dokumentacji jest experimental. Obsłużyć preedit/commit i negocjację.
6. Child process musi być jawnie reaped. Dokumentacja Tokio ostrzega, że drop handle nie musi zabić procesu i że niezebrany child zostaje zombie.
7. vte wykonuje parser state machine i callbacki Perform; nie dostarcza semantyki terminala, screen model ani odpowiedzi na zapytania.
8. Unicode width nie sprowadza się do width pojedynczego char. Testować graphemes, emoji ZWJ, variation selectors, combining marks, ambiguous width i fallback.
9. UAX #11 nie jest gotowym algorytmem terminalowym. Potrzebne świadome reguły i kompatybilność z popularnymi terminalami.
10. Porównać fontdue z cosmic-text: discovery, fallback, shaping, raster, cold start, RSS i zależności. Nie wymieniać stacku bez benchmarków.
11. Długowieczny shaping context/cache amortyzuje alokacje; nie tworzyć go per frame.
12. Kitty opisuje cele jako latency wpisywania, smooth scrolling i CPU use; cache glyphów, oddzielone child IO/render, parse-on-arrival i redraw-on-change.
13. esctest jest automatyczny, vttest interaktywny. Potrzebne różne oracle i headless harness.
14. Każde zadanie powinno wskazywać specyfikację, fixture, test i moduł implementacji.

## J. Dodatkowe źródła porównawcze i środowiskowe
124. [xterm.js](https://github.com/xtermjs/xterm.js) — porównawcza implementacja web terminal; Unicode, IME, accessibility, GPU renderer. Nie jest native Linux backend.
125. [WezTerm documentation](https://wezterm.org/index.html) — Rust terminal/multiplexer, tabs/panes, ligatures, emoji, fallback, hyperlinks. Sprawdzone.
126. [WezTerm source build guide](https://wezterm.org/install/source.html) — feature-gated Unix X11/Wayland build options and native build considerations. Sprawdzone.
127. [ArchWiki xterm](https://wiki.archlinux.org/title/xterm) — praktyczne ustawienia TERM, locale, UTF-8 i keyboard compatibility. Sprawdzone.
128. [tinf Rust crate](https://docs.rs/tinf/latest/tinf/) — Rust terminfo parser/capability access, candidate for diagnostics or tests rather than mandatory runtime dependency.
129. [xterm.js package/addons](https://www.npmjs.com/package/@xterm/xterm) — useful comparison for addon boundaries: clipboard, fit, image, search, serialize, Unicode and WebGL. Sprawdzone.

## K. Benchmarki porównawcze i badania
130. [Warp terminal performance benchmarks](https://docs.warp.dev/terminal/comparisons/performance/) — zestaw porównań z Alacritty/WezTerm i opis VTE benchmark/Termbench; źródło samo wskazuje ograniczenia porównywania i brak pełnego input latency. Nie traktować historycznych liczb jako aktualnego rankingu. Sprawdzone.
131. [Terminfo.dev](https://terminfo.dev/) — współczesna macierz feature compatibility oparta o automatyczne testy; pomocna do ustalenia feature baseline, nie normatywna specyfikacja. Sprawdzone.
132. [Ghostty architecture and compatibility notes](https://github.com/ghostty-org/ghostty/blob/main/README.md) — opis xterm audit, multi-thread read/write/render architecture i SIMD parser. To projektowe deklaracje upstream, które należy weryfikować kodem i benchmarkami. Sprawdzone.
133. [Tern terminal benchmark study](https://web.stanford.edu/~kaicui/projects/tern/) — porównuje throughput, CJK/emoji, colored output i startup na kontrolowanym sprzęcie; przydatny wzór raportowania, ale wyniki dotyczą konkretnej maszyny. Sprawdzone.
134. [Terminal Lucidity: Envisioning the Future of the Terminal](https://www.inf.usi.ch/lanza/PUBS/P/MacI2025a.pdf) — badanie potrzeb użytkowników terminali oparte na analizie pytań Stack Exchange; źródło do backlogu UX, nie specyfikacja protokołu. Sprawdzone.

## L. Granice tego researchu
Ten pass zebrał 123 odrębne referencje i zweryfikował treści kluczowych stron/specyfikacji na poziomie dostępnych dokumentów i wyników. Nie jest to 1000 indywidualnie przeczytanych witryn. Nie należy dobijać do liczby przez duplikaty, mirror sites lub niepowiązane artykuły. Dalsze passes powinny rozbudowywać katalog per protokół Wayland, per rodzina sekwencji xterm, per moduł źródłowy konkurencyjnych terminali i per benchmark hot path.
