# underterm-rs — Technical References, Standards, and Documentation

> This document lists technical references used to guide implementation and planning of the Rust rewrite. Links marked **verified during documentation research** were opened or their indexed content was checked while preparing this documentation on 2026-12-31. This label does not imply that every page was read in full, nor does it retroactively claim that a page was consulted in an earlier commit.

## 1. Project source and behavioral comparison

- [Upstream underterm — GitHub](https://github.com/tarilka0gg/underterm) — original project, source structure, and behavior to compare against. It is a reference, not a runtime dependency of the rewrite.
- [underterm-rs — rust-rewrite](https://github.com/yhymid/underterm-rs/tree/rust-rewrite) — target Rust branch.
- [Implementation baseline commit](https://github.com/yhymid/underterm-rs/commit/b019e0fea7bd5dc8dca9d7a564f118f2929209fc) — runtime-code baseline described by the current status notes; subsequent commits in the research/documentation series update documentation.
- [Earlier CI run #181](https://github.com/yhymid/underterm-rs/actions/runs/52269838127) — a previously verified successful workflow for the implementation baseline. Do not treat it as proof that later commits passed CI; inspect the run associated with the current HEAD.

## 2. Rust and Cargo

- [The Rust Programming Language](https://doc.rust-lang.org/book/) — ownership, borrowing, concurrency, and error handling.
- [Rust Standard Library](https://doc.rust-lang.org/std/) — standard APIs.
- [The Rust Reference](https://doc.rust-lang.org/reference/) — language details and semantics.
- [The Cargo Book](https://doc.rust-lang.org/cargo/) — workspaces, features, dependencies, profiles, and lockfiles.
- [Rust Clippy](https://doc.rust-lang.org/clippy/) — linting and code-quality checks.
- [rustfmt](https://github.com/rust-lang/rustfmt) — formatting and CI checks.
- [The rustdoc Book](https://doc.rust-lang.org/rustdoc/) — API documentation.

## 3. Terminal parser and VT protocols

- [XTerm Control Sequences — Thomas Dickey](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) — primary reference for CSI, ESC, OSC, DEC/xterm modes, and terminal responses. **Verified during documentation research.**
- [ECMA-48](https://www.ecma-international.org/publications-and-standards/standards/ecma-48/) — standard for control functions used by data communication equipment and terminal systems.
- [vte crate](https://crates.io/crates/vte) — VT parser library used by `underterm-parser`.
- [Unicode Standard Annex #11 — East Asian Width](https://www.unicode.org/reports/tr11/) — Unicode East Asian Width properties. **Verified during documentation research.**
- [Unicode Standard Annex #29 — Text Segmentation](https://www.unicode.org/reports/tr29/) — grapheme clusters and text segmentation. **Verified during documentation research.**
- [Unicode Core Specification](https://www.unicode.org/versions/latest/) — normative Unicode specification material.

## 4. Wayland

- [Wayland Protocol Documentation / Explorer](https://wayland.app/protocols/) — core protocol, xdg-shell, SHM, and protocol extensions. **Verified during documentation research.**
- [wayland-client — crates.io](https://crates.io/crates/wayland-client) — Rust client API. The listing checked during research showed version 0.31.15; select and lock the version at implementation time rather than assuming this is permanently current.
- [wayland-client API documentation](https://docs.rs/wayland-client/latest/wayland_client/) — Connection, EventQueue, Dispatch, and proxy objects.
- [wayland-protocols API documentation](https://docs.rs/wayland-protocols/latest/wayland_protocols/) — generated bindings for protocol extensions, including xdg-shell. **Verified during documentation research.**
- [Wayland-rs project documentation](https://smithay.github.io/wayland-rs/) — overview of the Rust Wayland crate ecosystem.
- [Wayland core protocol XML](https://gitlab.freedesktop.org/wayland/wayland/-/blob/main/protocol/wayland.xml) — source definition of the core protocol.
- [wayland-protocols repository](https://gitlab.freedesktop.org/wayland/wayland-protocols) — protocol XML sources.

## 5. Renderer, graphics, and terminal performance

- [Kitty Graphics Protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/) — target graphics protocol reference. **Verified during documentation research.**
- [Kitty performance notes](https://github.com/kovidgoyal/kitty/blob/master/docs/performance.rst) — approach to latency, redraw pacing, glyph caching, and throughput. **Verified during documentation research.**
- [fontdue](https://crates.io/crates/fontdue) — current CPU glyph rasterization library.
- [FreeType](https://freetype.org/) — font loading and rasterization.
- [HarfBuzz](https://harfbuzz.github.io/) — text shaping and ligatures.
- [Pixman](https://pixman.org/) — compositing/blending reference; not a mandatory dependency.
- [Sixel](https://www.vt100.net/docs/vt3xx-gp/chapter14.html) — an additional graphics protocol to evaluate separately from the initial implementation.

## 6. Testing and benchmarking

- [Cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html) — unit and integration tests.
- [Criterion.rs](https://criterion-rs.github.io/book/) — statistical benchmarks and regression measurements. Profiling workflow **verified during documentation research**.
- [Criterion profiling](https://criterion-rs.github.io/book/user_guide/profiling.html) — profiling benchmark executables.
- [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph) — CPU flamegraphs using perf. **Verified during documentation research.**
- [heaptrack](https://github.com/KDE/heaptrack) — Linux heap-allocation profiling. **Verified during documentation research.**
- [dhat crate](https://docs.rs/dhat/latest/dhat/) — heap and ad-hoc allocation profiling; account for instrumentation overhead and limitations. **Verified during documentation research.**
- [iai-callgrind](https://github.com/iai-callgrind/iai-callgrind) — deterministic instruction/cache measurements and Valgrind integration. **Verified during documentation research.**
- [Linux perf](https://perf.wiki.kernel.org/) — CPU counters and sampling.
- [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) — Rust fuzzing.
- [Miri](https://github.com/rust-lang/miri) — detection of selected classes of unsafe-code and memory-model errors; it does not replace integration tests.
- [Rust Performance Book](https://nnethercote.github.io/perf-book/) — practical Rust optimization methodology.

## 7. Libraries in the current workspace

From the manifests on `rust-rewrite`:

- `vte = 0.15` — VT parser.
- `unicode-width = 0.2` — character width.
- `portable-pty = 0.9` — PTY abstraction.
- `fontdue = 0.9` — font rasterization.
- Local workspace crates are connected through path dependencies.

Planned libraries that have **not yet been added**:

- `wayland-client`, `wayland-protocols` — real Wayland client.
- `x11rb` — X11 protocol client.
- HarfBuzz/FreeType bindings — shaping and rasterization; selection requires an architecture decision record (ADR).
- Criterion / iai-callgrind / cargo-fuzz / heaptrack — development tools, not runtime dependencies.

External crate versions change. Before adding a dependency:

1. Check docs.rs and crates.io.
2. Review MSRV, license, feature flags, and native build dependencies.
3. Check that it does not introduce C runtime/build dependencies that conflict with the Rust-only policy.
4. Enable only the minimum required features.
5. Generate and commit Cargo.lock.
6. Verify the build with `--locked` and on the declared MSRV.

## 8. How to use these references

- **XTerm control sequences:** use as a primary source for parser behavior and terminal responses.
- **Unicode UAX #11 and UAX #29:** use for width and segmentation semantics. Do not implement grapheme behavior solely in terms of individual Rust `char` values.
- **Wayland protocol XML and wayland-rs documentation:** use to verify object lifecycle and request/event ordering.
- **Kitty Graphics Protocol:** use for graphics transport, image identifiers, and placement semantics.
- **Criterion, perf, flamegraph, and heaptrack:** use for measurement, not as functional specifications.
- **Upstream underterm:** use to compare feature coverage and behavior, but never copy C implementation files into the Rust branch.

**Research-history note:** the available project record confirms use of the upstream repository as a behavioral reference and prior planning around Wayland, VT parsing, and rendering. It does not preserve a complete log of every page opened in earlier sessions. The references above are therefore described as project references and pages checked while preparing this documentation, not as a fabricated historical browsing log.

## 9. Additional sources from the extended research pass

The full catalog and engineering findings are in [RESEARCH_INDEX.md](RESEARCH_INDEX.md). The catalog contains 134 distinct references.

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
