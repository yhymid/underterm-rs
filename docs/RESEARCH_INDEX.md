# underterm-rs — Technical Research Catalog

> **Research snapshot: 2026-12-31.** This catalog contains 151 distinct references collected for the project. **Verified** means that the page or its indexed content was checked during this research pass; it does not mean that every page was read in full. This is not a claim that 1,000 websites were individually read. Normative specifications take precedence over blogs, mirrors, and secondary commentary.

## How to use this catalog

- **Normative/specification:** defines a protocol, format, or algorithm.
- **API/reference:** documents a library or platform API. Before adoption, check MSRV, license, feature flags, and native build dependencies.
- **Reference implementation:** demonstrates a real implementation, but is not automatically a normative specification.
- **Test/benchmark:** identify its oracle, workload, environment, and limitations before relying on its results.

## A. Upstream and competing terminal implementations

1. [Upstream underterm](https://github.com/tarilka0gg/underterm) — original C project; behavioral reference, not a runtime dependency.
2. [underterm-rs](https://github.com/yhymid/underterm-rs/tree/rust-rewrite) — target Rust branch.
3. [Alacritty](https://github.com/alacritty/alacritty) — Rust terminal; useful for event-loop, terminal-state, and renderer design comparisons.
4. [Kitty source](https://github.com/kovidgoyal/kitty) — glyph caching, parser, keyboard protocol, graphics protocol, and rendering architecture.
5. [Kitty performance notes](https://github.com/kovidgoyal/kitty/blob/master/docs/performance.rst) — latency, smooth scrolling, CPU use, glyph cache, child I/O, and redraw pacing. **Verified.**
6. [Foot](https://codeberg.org/dnkl/foot) — lightweight native Wayland terminal; useful for benchmarks, font fallback, IME, synchronized updates, and Sixel.
7. [Foot documentation mirror](https://github.com/yonasBSD/foot) — secondary documentation mirror; prefer the upstream Codeberg project.
8. [WezTerm](https://github.com/wez/wezterm) — terminal/multiplexer, renderer, and platform backends.
9. [Ghostty](https://github.com/ghostty-org/ghostty) — modern terminal implementation and architecture reference.
10. [Contour internals](https://contour-terminal.org/internals/) — threading and input/output flow.
11. [Contour VT conformance](https://github.com/contour-terminal/contour/blob/master/docs/internals/vt-conformance.md) — esctest/vttest harnesses and golden screen dumps.
12. [GNOME VTE](https://gitlab.gnome.org/GNOME/vte) — terminal emulation library.
13. [libvterm](https://www.leonerd.org.uk/code/libvterm/) — independent terminal parser and screen model.
14. [xterm](https://invisible-island.net/xterm/) — compatibility reference.

## B. Terminal standards and VT protocols

15. [XTerm Control Sequences — HTML](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) — CSI, ESC, OSC, DCS, DEC modes, and terminal responses. **Verified.**
16. [XTerm Control Sequences — PDF](https://invisible-island.net/xterm/ctlseqs/ctlseqs.pdf) — archival copy; the indexed result identified xterm patch #411 dated 2026-08-23.
17. [ECMA-48](https://www.ecma-international.org/publications-and-standards/standards/ecma-48/) — standard control functions.
18. [vte Rust crate](https://docs.rs/vte/latest/vte/) — ANSI/VT parser, Paul Williams state machine, and Perform callbacks; documentation version 0.15.0. **Verified.**
19. [vte source](https://github.com/alacritty/vte) — parser implementation.
20. [VTTEST](https://www.invisible-island.net/vttest/vttest.html) — interactive VT100/220/420/xterm test suite; it is not a complete automated oracle. **Verified.**
21. [esctest](https://github.com/contour-terminal/esctest) — automated escape-sequence tests.
22. [terminfo(5)](https://man7.org/linux/man-pages/man5/terminfo.5.html) — terminal capabilities.
23. [ncurses terminfo](https://invisible-island.net/ncurses/man/terminfo.5.html) — detailed terminfo documentation.
24. [Kitty keyboard protocol](https://github.com/kovidgoyal/kitty/blob/master/docs/keyboard-protocol.rst) — modifiers, press/release/repeat events, and unambiguous key encoding. **Verified.**
25. [Kitty graphics protocol](https://github.com/kovidgoyal/kitty/blob/master/docs/graphics-protocol.rst) — transport, placement, alpha, text layering, and scrolling. **Verified.**
26. [OSC 52 / OSC 8](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) — clipboard and hyperlinks; both require an explicit security policy.

## C. Unicode and typography

27. [UAX #11 — East Asian Width](https://www.unicode.org/reports/tr11/) — width properties and ambiguous width; not a complete terminal-cell-width algorithm. Unicode 18.0, revision 46. **Verified.**
28. [UAX #29 — Text Segmentation](https://www.unicode.org/reports/tr29/) — extended grapheme clusters. Unicode 18.0, revision 49. **Verified.**
29. [UAX #14 — Line Breaking](https://www.unicode.org/reports/tr14/) — line-break opportunities, distinct from terminal autowrap.
30. [UTS #51 — Emoji](https://www.unicode.org/reports/tr51/) — emoji sequences, presentation selectors, and modifiers. Unicode 18.0, revision 31. **Verified.**
31. [UAX #9 — Bidirectional Algorithm](https://www.unicode.org/reports/tr9/) — right-to-left text; requires an explicit product decision.
32. [UAX #15 — Normalization](https://www.unicode.org/reports/tr15/) — NFC/NFD; do not normalize program output indiscriminately.
33. [UAX #44 — Unicode Character Database](https://www.unicode.org/reports/tr44/) — format and semantics of the Unicode Character Database.
34. [Unicode UCD](https://www.unicode.org/ucd/) — versioned data and test files. **Verified.**
35. [EastAsianWidth.txt](https://www.unicode.org/Public/UCD/latest/ucd/EastAsianWidth.txt) — East Asian Width data.
36. [GraphemeBreakProperty.txt](https://www.unicode.org/Public/UCD/latest/ucd/auxiliary/GraphemeBreakProperty.txt) — grapheme-break classes.
37. [GraphemeBreakTest.txt](https://www.unicode.org/Public/UCD/latest/ucd/auxiliary/GraphemeBreakTest.txt) — official grapheme segmentation tests.
38. [LineBreak.txt](https://www.unicode.org/Public/UCD/latest/ucd/LineBreak.txt) — line-break classes.
39. [emoji-test.txt](https://www.unicode.org/Public/UCD/latest/ucd/emoji/emoji-test.txt) — test emoji sequences.
40. [unicode-width](https://docs.rs/unicode-width/latest/unicode_width/) — width for chars/strings, emoji sequences, and CJK feature. **Verified.**
41. [unicode-segmentation](https://docs.rs/unicode-segmentation/latest/unicode_segmentation/) — UAX #29 implementation. **Verified.**
42. [unicode-linebreak](https://docs.rs/unicode-linebreak/latest/unicode_linebreak/) — UAX #14 implementation.
43. [HarfBuzz manual](https://harfbuzz.github.io/) — text shaping and glyph positioning. **Verified.**
44. [FreeType](https://freetype.org/freetype2/docs/) — font loading and rasterization.
45. [fontdue](https://docs.rs/fontdue/latest/fontdue/) — current CPU rasterizer.
46. [cosmic-text](https://docs.rs/cosmic-text/latest/cosmic_text/) — font discovery/fallback, shaping, layout, and optional swash rasterization. **Verified.**
47. [swash shaping](https://docs.rs/swash/latest/swash/shape/) — shaping contexts and caches; retaining contexts can amortize allocations. **Verified.**
48. [fontconfig](https://www.freedesktop.org/wiki/Software/fontconfig/) — font discovery, matching, and cache.
49. [libxkbcommon](https://xkbcommon.org/) — keymaps, keyboard state, compose, and layouts.

## D. Wayland and Linux graphics

50. [Wayland protocol specification](https://wayland.freedesktop.org/docs/html/) — display, registry, compositor, SHM, buffers, and data devices. **Verified.**
51. [Wayland protocol model](https://wayland.freedesktop.org/docs/book/Protocol.html) — asynchronous request/event model. **Verified.**
52. [Wayland Explorer](https://wayland.app/protocols/) — protocol catalog and status information.
53. [wayland-rs](https://github.com/Smithay/wayland-rs) — Rust Wayland ecosystem.
54. [wayland-client docs](https://docs.rs/wayland-client/latest/wayland_client/) — Connection, EventQueue, and Dispatch; version 0.31.15 at the time checked. **Verified.**
55. [Connection API](https://docs.rs/wayland-client/latest/wayland_client/struct.Connection.html) — connect_to_env, flush, prepare_read, and roundtrip. **Verified.**
56. [EventQueue API](https://docs.rs/wayland-client/latest/wayland_client/struct.EventQueue.html) — dispatch_pending and blocking_dispatch.
57. [wayland-protocols](https://docs.rs/wayland-protocols/latest/wayland_protocols/) — extension bindings.
58. [xdg-shell](https://wayland.app/protocols/xdg-shell) — toplevel configure, geometry, and lifecycle. **Verified.**
59. [Wayland core protocol](https://wayland.app/protocols/wayland) — wl_shm, wl_buffer, and data devices.
60. [fractional-scale-v1](https://wayland.app/protocols/fractional-scale-v1) — preferred fractional scale in units of 1/120; used with viewporter. **Verified.**
61. [viewporter](https://wayland.app/protocols/viewporter) — buffer crop/scale independent of surface size. **Verified.**
62. [presentation-time](https://wayland.app/protocols/presentation-time) — feedback about actual presentation time. **Verified.**
63. [linux-dmabuf-v1](https://wayland.app/protocols/linux-dmabuf-v1) — GPU buffer sharing, format/modifier negotiation, and coherency. **Verified.**
64. [primary-selection](https://wayland.app/protocols/primary-selection-unstable-v1) — primary selection protocol. **Verified.**
65. [text-input-v3](https://wayland.app/protocols/xx-text-input-v3) — IME composition; the checked page labels this protocol experimental. **Verified.**
66. [xdg-activation-v1](https://wayland.app/protocols/xdg-activation-v1) — activation tokens and staging. **Verified.**
67. [keyboard-shortcuts-inhibit](https://wayland.app/protocols/keyboard-shortcuts-inhibit-unstable-v1) — optional inhibition of compositor shortcuts.
68. [Linux DMA-BUF documentation](https://docs.kernel.org/driver-api/dma-buf.html) — kernel sharing and synchronization.
69. [memfd_create(2)](https://man7.org/linux/man-pages/man2/memfd_create.2.html) — anonymous file-backed memory.
70. [mmap(2)](https://man7.org/linux/man-pages/man2/mmap.2.html) — memory mapping semantics.
71. [Sway](https://github.com/swaywm/sway) — wlroots compositor for integration testing.
72. [Weston](https://gitlab.freedesktop.org/wayland/weston) — reference compositor.
73. [KWin](https://github.com/KDE/kwin) — KDE compositor.
74. [Mutter](https://gitlab.gnome.org/GNOME/mutter) — GNOME compositor.

## E. X11

75. [x11rb](https://docs.rs/x11rb/latest/x11rb/) — Rust X11 protocol client and feature flags; version 0.14.0 at the time checked. **Verified.**
76. [x11rb-protocol](https://docs.rs/x11rb-protocol/latest/x11rb_protocol/) — protocol data without I/O. **Verified.**
77. [X.Org protocol documentation](https://www.x.org/releases/current/doc/) — core protocol and extensions.
78. [ICCCM](https://www.x.org/releases/current/doc/xorg-docs/icccm/icccm.html) — inter-client communication conventions.
79. [EWMH](https://specifications.freedesktop.org/wm-spec/latest/) — window-manager hints.
80. [XKB protocol](https://www.x.org/releases/current/doc/xorg-docs/input/XKB-Protocol.html) — keyboard extension.
81. [XInput2](https://www.x.org/releases/current/doc/inputproto/XI2proto.txt) — input devices and events.
82. [MIT-SHM](https://www.x.org/releases/current/doc/xextproto/shm.html) — X shared-memory extension.

## F. PTY, processes, and event loops

83. [pty(7)](https://man7.org/linux/man-pages/man7/pty.7.html) — PTY master/slave and UNIX 98 lifecycle. **Verified.**
84. [pts(4)](https://man7.org/linux/man-pages/man4/pts.4.html) — slave devices.
85. [openpty(3)](https://man7.org/linux/man-pages/man3/openpty.3.html) — allocate a PTY pair.
86. [TIOCSWINSZ](https://man7.org/linux/man-pages/man2/TIOCSWINSZ.2const.html) — terminal resize and SIGWINCH.
87. [termios(3)](https://man7.org/linux/man-pages/man3/termios.3.html) — terminal line discipline.
88. [portable-pty](https://docs.rs/portable-pty/latest/portable_pty/) — current workspace PTY abstraction.
89. [mio](https://docs.rs/mio/latest/mio/) — low-level nonblocking readiness. **Verified.**
90. [mio Waker](https://docs.rs/mio/latest/mio/struct.Waker.html) — cross-thread wakeup. **Verified.**
91. [calloop](https://docs.rs/calloop/latest/calloop/) — callback-based event loop and lightweight event-source dispatch. **Verified.**
92. [Tokio process](https://docs.rs/tokio/latest/tokio/process/) — asynchronous child lifecycle; dropping a Child handle does not necessarily terminate the process, and reaping matters. **Verified.**
93. [epoll(7)](https://man7.org/linux/man-pages/man7/epoll.7.html) — Linux readiness API.
94. [io_uring](https://docs.kernel.org/io_uring/) — alternative asynchronous I/O interface; adoption requires benchmarks.
95. [crossbeam-channel](https://docs.rs/crossbeam-channel/latest/crossbeam_channel/) — bounded channels and select.
96. [flume](https://docs.rs/flume/latest/flume/) — channels with async integration.

## G. Testing, fuzzing, and profiling

97. [Rust Performance Book](https://nnethercote.github.io/perf-book/) — profiling-first optimization.
98. [Performance Book profiling](https://nnethercote.github.io/perf-book/profiling.html) — perf, Instruments, VTune, samply, flamegraph, Callgrind, and DHAT. **Verified.**
99. [Criterion](https://criterion-rs.github.io/book/) — statistical microbenchmarks.
100. [iai-callgrind](https://github.com/iai-callgrind/iai-callgrind) — instruction and Callgrind benchmarking.
101. [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph) — flamegraphs. **Verified.**
102. [Linux perf](https://perf.wiki.kernel.org/) — sampling and hardware counters.
103. [heaptrack](https://github.com/KDE/heaptrack) — heap allocation call stacks.
104. [dhat](https://docs.rs/dhat/latest/dhat/) — heap profiling.
105. [samply](https://github.com/mstange/samply) — sampling profiler.
106. [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) — libFuzzer harnesses.
107. [Miri](https://github.com/rust-lang/miri) — selected memory and undefined-behavior checks.
108. [proptest](https://docs.rs/proptest/latest/proptest/) — property testing and shrinking.
109. [quickcheck](https://docs.rs/quickcheck/latest/quickcheck/) — property testing.
110. [insta](https://insta.rs/) — snapshot testing.
111. [cargo-nextest](https://nexte.st/) — test runner, retries, and partitioning.
112. [cargo-audit](https://rustsec.org/) — RustSec dependency audit.
113. [cargo-deny](https://embarkstudios.github.io/cargo-deny/) — license, advisory, ban, and source checks.
114. [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) — opt-level, LTO, codegen-units, strip, and panic settings.
115. [perf stat](https://man7.org/linux/man-pages/man1/perf-stat.1.html) — cycles, instructions, cache events, and context switches.
116. [strace](https://strace.io/) — syscall tracing; do not use tracing-enabled runs as normal performance measurements.

## H. Multimedia and security

117. [Rust image crate](https://docs.rs/image/latest/image/) — image decoding; enforce dimension and allocation limits.
118. [FFmpeg documentation](https://ffmpeg.org/documentation.html) — codec, decoding, and hardware-acceleration reference.
119. [FFmpeg codecs](https://ffmpeg.org/ffmpeg-codecs.html) — codec behavior.
120. [RustSec advisory database](https://github.com/RustSec/advisory-db) — Rust crate security advisories.
121. [OWASP Denial of Service Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Denial_of_Service_Cheat_Sheet.html) — resource-exhaustion principles.
122. [XDG Desktop Portal](https://flatpak.github.io/xdg-desktop-portal/) — desktop-mediated permissions and integrations.
123. [AT-SPI](https://gnome.pages.gitlab.gnome.org/at-spi2-core/) — Linux accessibility.

## I. Research findings — engineering implications

1. **Wayland lifecycle mechanisms are separate.** Configure/ack/commit, buffer release, and frame callback are distinct. Acknowledging a serial confirms a configure; release permits buffer reuse; a frame callback controls redraw pacing.
2. **Fractional scaling needs explicit representation.** Use a scale type in 1/120 units and integrate viewporter. Do not approximate it with integer scaling.
3. **Measure actual presentation.** wp_presentation can report presentation timing; use it for frame-latency measurement rather than relying on FPS alone.
4. **DMA-BUF is not automatically zero-copy.** Correct format/modifier feedback, synchronization, coherency, and ownership are required. SHM is a reasonable MVP.
5. **IME is a separate input path.** The checked text-input-v3 documentation labels it experimental. Model preedit/commit and protocol negotiation explicitly.
6. **Child processes must be reaped.** Tokio documentation warns that dropping a handle does not necessarily kill a process and that unreaped children become zombies.
7. **vte is a parser, not a terminal emulator.** It supplies a parser state machine and Perform callbacks, not terminal semantics, screen state, resource limits, or query responses.
8. **Unicode width is not a per-char problem.** Test grapheme clusters, emoji ZWJ sequences, variation selectors, combining marks, ambiguous width, and font fallback.
9. **UAX #11 is not a complete terminal-width algorithm.** Define deliberate terminal rules and test compatibility with popular emulators.
10. **Benchmark font stacks before replacing one.** Compare fontdue and cosmic-text for discovery, fallback, shaping, rasterization, cold start, RSS, and dependency costs.
11. **Retain shaping contexts.** Long-lived shaping contexts and caches can amortize allocations; do not create them for every frame.
12. **Performance work must target user-visible behavior.** Kitty's notes emphasize typing latency, smooth scrolling, CPU use, glyph caching, separating child I/O from rendering, parse-on-arrival, and redraw-on-change.
13. **Use different conformance tools for different oracles.** esctest is automated; vttest is interactive. A headless harness is still needed.
14. **Every task needs traceability.** Link each task to a specification, fixture, test, and implementation module.

## J. Additional comparison and environment sources

124. [xterm.js](https://github.com/xtermjs/xterm.js) — comparative web-terminal implementation; Unicode, IME, accessibility, and GPU renderer. It is not a native Linux backend.
125. [WezTerm documentation](https://wezterm.org/index.html) — Rust terminal/multiplexer, tabs/panes, ligatures, emoji, fallback, and hyperlinks. **Verified.**
126. [WezTerm source build guide](https://wezterm.org/install/source.html) — feature-gated Unix X11/Wayland build options and native build considerations. **Verified.**
127. [ArchWiki xterm](https://wiki.archlinux.org/title/xterm) — practical TERM, locale, UTF-8, and keyboard compatibility configuration. **Verified.**
128. [tinf Rust crate](https://docs.rs/tinf/latest/tinf/) — Rust terminfo parser/capability access; a candidate for diagnostics or tests, not a mandatory runtime dependency.
129. [xterm.js package and add-ons](https://www.npmjs.com/package/@xterm/xterm) — useful comparison for addon boundaries: clipboard, fit, image, search, serialize, Unicode, and WebGL. **Verified.**

## K. Comparative benchmarks and research

130. [Warp terminal performance benchmarks](https://docs.warp.dev/terminal/comparisons/performance/) — comparisons with Alacritty/WezTerm and descriptions of VTE benchmark/Termbench; the source itself notes comparison limitations and does not provide complete input-latency coverage. Do not treat historical figures as a current ranking. **Verified.**
131. [Terminfo.dev](https://terminfo.dev/) — modern feature-compatibility matrix based on automated tests; useful for a feature baseline, not a normative specification. **Verified.**
132. [Ghostty architecture and compatibility notes](https://github.com/ghostty-org/ghostty/blob/main/README.md) — upstream notes about xterm auditing, multi-threaded read/write/render architecture, and SIMD parsing. Treat these as project claims to verify against source and benchmarks. **Verified.**
133. [Tern terminal benchmark study](https://web.stanford.edu/~kaicui/projects/tern/) — compares throughput, CJK/emoji, colored output, and startup on controlled hardware; useful as a reporting template, but results are machine-specific. **Verified.**
134. [Terminal Lucidity: Envisioning the Future of the Terminal](https://www.inf.usi.ch/lanza/PUBS/P/MacI2025a.pdf) — research into terminal-user needs based on Stack Exchange question analysis; useful for UX backlog, not a protocol specification. **Verified.**

## L. Research scope and limitations

This research pass assembled 134 distinct references and checked key pages/specifications using the available documentation and indexed results. It did not involve individually reading 1,000 websites. The catalog must not be inflated with duplicate links, mirrors, or unrelated articles merely to reach a numerical target.

Future research passes should deepen coverage by Wayland protocol, xterm sequence family, source module in competing terminals, and measured performance hot path. The most useful next step is not adding arbitrary links: it is converting each relevant specification into conformance fixtures, tests, and explicit implementation decisions.


## J. Additional Wayland, scheduling, and rendering research

135. [calloop-wayland-source](https://docs.rs/calloop-wayland-source/latest/calloop_wayland_source/) — adapter that integrates a `wayland-client` EventQueue with calloop; useful for a unified event loop. **Verified.**
136. [calloop-wayland-source crate metadata](https://crates.io/crates/calloop-wayland-source) — current 0.4.2 metadata reports Rust 1.85 minimum and calloop 0.14; verify the resolved dependency graph before adoption. **Verified.**
137. [Smithay Client Toolkit](https://docs.rs/crate/smithay-client-toolkit/latest) — higher-level Wayland client utilities for globals, windows, keyboard, output, SHM, and data devices; evaluate dependency/features against a low-level client. **Verified.**
138. [Smithay Client Toolkit feature list](https://docs.rs/crate/smithay-client-toolkit/latest/features) — default features include calloop and xkbcommon; inspect before enabling defaults. **Verified.**
139. [crossbeam-channel bounded](https://docs.rs/crossbeam-channel/latest/crossbeam_channel/fn.bounded.html) — bounded queue primitive; message count must be paired with a maximum message size to establish a byte budget. **Verified.**
140. [fontdue API](https://docs.rs/fontdue/latest/fontdue/) — focused glyph rasterization and metrics; compare against a shaping/fallback stack using identical terminal workloads. **Verified.**
141. [cosmic-text 0.19](https://docs.rs/crate/cosmic-text/latest) — integrated font discovery, shaping, layout, and optional rasterization; terminal cell geometry must remain authoritative. **Verified.**
142. [Terminal Unicode Core specification](https://github.com/contour-terminal/terminal-unicode-core) — proposal for grapheme/cell semantics; useful design input, not a normative Unicode standard. **Verified.**
143. [Fractional scale protocol](https://wayland.app/protocols/fractional-scale-v1) — preferred scale uses numerator/120 and should be paired with viewporter for fractional buffer scaling. **Verified.**
144. [Presentation-time protocol](https://wayland.app/protocols/presentation-time) — feedback is associated with a surface commit and reports presented or discarded updates. **Verified.**

## K. Additional research findings

1. **A calloop bridge exists.** The project does not need to hand-roll polling of the Wayland socket merely to combine Wayland events with timers and other event sources. Evaluate `calloop-wayland-source` before implementing custom readiness integration.
2. **PTY abstractions and UI readiness are different concerns.** `portable-pty` exposes reader/writer traits; do not assume that the reader can be registered directly with the UI event loop. A bounded worker-thread design is a viable first integration path.
3. **Backpressure needs byte limits.** A bounded channel with unbounded message sizes is not a real memory budget. Bound both queue capacity and each chunk size.
4. **SHM memory must outlive compositor use.** A buffer's mapped backing storage must remain valid while the compositor may access it; do not resize/truncate a live pool or overwrite an in-flight buffer.
5. **Fractional scale is rational protocol state.** Keep scale numerator/120 and logical/physical sizes separate; do not make floating-point scale the authoritative state.
6. **Frame pacing is not presentation measurement.** Frame callbacks regulate redraw scheduling; presentation feedback measures the outcome of a specific commit. Use each for its intended purpose.
7. **Terminal text layout must remain grid-based.** A shaping library can provide glyph shaping and rasterization, but it must not take ownership of terminal wrapping, cursor placement, or cell occupancy.
8. **Kitty graphics needs a scene/resource model.** Image transmission and image placement are separate operations; future support needs resource IDs, multiple placements, z-order, scrolling semantics, and strict memory limits.


## M. Final competitive implementation audit

145. [Alacritty window context](https://github.com/alacritty/alacritty/blob/master/alacritty/src/window_context.rs) — source-level example of separating PTY I/O onto a dedicated event-loop thread from display/input processing. **Verified.**
146. [Alacritty vtebench](https://github.com/alacritty/vtebench) — PTY-read throughput benchmark; its README explicitly excludes frame rate and latency, so it must not be used as a general terminal-performance score. **Verified.**
147. [Alacritty termbenchbot](https://github.com/alacritty/termbenchbot) — automated, configured terminal benchmark runner; useful for repeatable collection, but comparisons still require identical environments. **Verified.**
148. [Ghostty VT C API](https://github.com/ghostty-org/ghostty/blob/main/include/ghostty/vt.h) — evidence of a separable VT library API for parsing, terminal state, screen, and render-state consumers. **Verified.**
149. [WezTerm terminal crate](https://github.com/wez/wezterm/blob/main/term/README.md) — standalone terminal model accepting bytes and a caller-provided writer, without owning GUI or PTY. **Verified.**
150. [WezTerm screen model](https://github.com/wez/wezterm/blob/main/term/src/screen.rs) — primary/alternate screen separation, bounded scrollback representation, and explicit reflow logic. **Verified.**
151. [WezTerm multiplexer core](https://github.com/wez/wezterm/blob/main/mux/src/lib.rs) — distinct domain/window/tab/pane and PTY management layer; useful evidence for keeping mux out of terminal core. **Verified.**

## N. Final competitive research findings

1. **Keep the terminal model frontend-agnostic.** WezTerm's terminal crate accepts bytes and exposes a screen model without owning a GUI or PTY; this supports Underterm's existing crate separation.
2. **PTY work must not occupy the UI loop.** Alacritty starts a dedicated PTY I/O thread; Underterm should use a bounded worker and explicit fairness before considering a more complex thread topology.
3. **Thread count is not a performance feature by itself.** Ghostty documents dedicated read/write/render threads, but Underterm should add threads only when measurements justify synchronization and memory costs.
4. **Define compatibility oracles explicitly.** Use normative specifications first, xterm behavior where standards are incomplete, then popular terminal behavior; document deliberate deviations.
5. **Treat throughput and interactivity as different metrics.** vtebench explicitly measures PTY-read throughput only and omits frame rate and latency.
6. **Keep graphics and multiplexing as separate subsystems.** WezTerm's terminal and mux boundaries provide a useful model; image resources should not be encoded as ordinary text cells.
7. **Foot is the most relevant Wayland behavior reference.** Its native Wayland focus, fallback, IME, fractional scaling, and low-overhead goals align with Underterm's Linux target, but upstream implementation details must be checked against Codeberg rather than mirrors.
8. **Benchmark the actual target use case.** Include typing under output load, sparse redraws, scrollback, CJK/emoji, fractional scaling, image decode, idle CPU, and memory—not only bulk text output.
