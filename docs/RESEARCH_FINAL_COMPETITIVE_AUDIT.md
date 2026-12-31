# Competitive Terminal Architecture Audit — Final Research Pass

> Research snapshot: 2026-12-31. Scope: source-backed comparison of Alacritty, Foot, Ghostty, and WezTerm, with direct implications for the Rust-only underterm rewrite. This is an engineering synthesis, not a claim that every source file in each project was audited.

## Executive conclusions

1. **Do not copy one terminal's entire architecture.** Underterm's product target is unusual: a lightweight terminal with native Wayland/X11 and image/video content beneath text. Borrow proven subsystem boundaries and lifecycle rules, not unrelated UI or multiplexer scope.
2. **Make the real Wayland MVP the next delivery gate.** The current `underterm-wayland` crate contains protocol-independent SHM/buffer/window primitives, not a compositor client. A visible, interactive window is the highest-risk missing vertical slice.
3. **Keep terminal state independent from the renderer and window system.** WezTerm's terminal crate explicitly accepts bytes through `advance_bytes`, exposes a screen model, and does not own a GUI or PTY. Alacritty likewise separates terminal state from its window context. This validates the current crate-boundary direction.
4. **Separate PTY I/O from UI work, but keep the initial concurrency model simple.** Alacritty runs PTY I/O on another thread; Ghostty describes dedicated read, write, and render threads per terminal. Underterm should start with a bounded PTY worker and a single owner for Wayland objects and terminal state; add a render thread only if profiling proves it useful.
5. **Never report one benchmark number as “terminal speed.”** PTY throughput, input latency, frame pacing, presentation latency, startup, memory, and idle CPU are different metrics.

## Comparative implementation notes

### Alacritty — Rust reference for a focused terminal

- The project describes itself as a fast, cross-platform OpenGL terminal and deliberately integrates with other applications rather than implementing every window-management feature itself.
- Its window context constructs terminal state, creates the PTY, then starts a separate PTY event loop. The source comments explicitly state that PTY I/O runs on another thread so it does not occupy cycles used by rendering and input processing.
- The terminal is shared between the I/O loop and display using synchronization. This is a useful reference, but it does not mean Underterm should copy the same locking model blindly.
- Alacritty's own FAQ warns that throughput is not the whole performance story: latency and frame consistency are harder to measure, and some terminals intentionally trade speed for lower resource use.
- Its `vtebench` project explicitly says it measures PTY-read throughput only and omits critical factors such as frame rate and latency.
- Its contributor guide asks for throughput/latency benchmarking when changes can affect them, and uses reference tests to reproduce and prevent regressions.

**Underterm takeaway:** preserve the existing independent terminal model; use a dedicated PTY worker; build a reference-test harness; and report throughput separately from interactive latency and presentation metrics. Do not copy Alacritty's OpenGL/winit stack into the native Wayland backend.

Sources: [Alacritty README](https://github.com/alacritty/alacritty), [window_context.rs](https://github.com/alacritty/alacritty/blob/master/alacritty/src/window_context.rs), [vtebench](https://github.com/alacritty/vtebench), [termbenchbot](https://github.com/alacritty/termbenchbot), [contributor guide](https://github.com/alacritty/alacritty/blob/master/CONTRIBUTING.md).

### Foot — lightweight native Wayland reference

- Foot's documented design is Wayland-native and intentionally minimal, with a small dependency footprint, configurable font fallback, DPI/fractional scaling support, IME, multi-seat, synchronized updates, and graphics protocols such as Sixel.
- Its optional server mode shares font and glyph-cache resources between windows, reducing repeated initialization and memory use. The trade-off is that multiplexing input/output in one server thread can let a busy terminal affect other windows.
- The project documentation explains fractional scaling: the compositor's preferred scale and a viewport-based buffer size avoid the blur caused by rendering at an integer scale and letting the compositor downscale.
- Public mirrors and forks are not authoritative for upstream implementation details. Use them as feature/documentation pointers and verify behavior against upstream Foot before copying code or making compatibility claims.

**Underterm takeaway:** use Foot as the strongest practical reference for Wayland-specific lifecycle, font fallback, IME, fractional scaling, and low-overhead operation. Keep server/multi-window mode out of the first MVP. Compare CPU rendering seriously before assuming a GPU renderer is necessary.

Sources: [Foot documentation mirror](https://github.com/yonasBSD/foot), [Foot ArchWiki overview](https://wiki.archlinux.org/title/Foot). Upstream project: [dnkl/foot on Codeberg](https://codeberg.org/dnkl/foot).

### Ghostty — high-feature architecture and concurrency reference

- Ghostty describes a shared terminal core with native platform frontends rather than a least-common-denominator UI.
- Its published architecture describes separate read, write, and render threads per terminal, with OpenGL on Linux and Metal on macOS; its read thread uses SIMD-oriented parser optimizations.
- Ghostty documents its compatibility policy as standards first, xterm when a standard is absent, then other popular terminals. It also describes an extensive xterm audit and explicit conformance cases.
- Its VT library direction separates parsing and terminal state from the GUI, enabling non-GUI consumers and embedding.
- These are project-level architecture claims and should be treated as design evidence, not proof that the same thread count or GPU strategy is optimal for Underterm.

**Underterm takeaway:** formalize a compatibility oracle hierarchy (normative spec → xterm → popular terminal behavior → documented project choice); build a parser/terminal test harness independent of Wayland; defer SIMD until profiling identifies parser cost; do not introduce three threads per terminal as a default.

Sources: [Ghostty README and compatibility notes](https://github.com/ghostty-org/ghostty), [libghostty VT API](https://github.com/ghostty-org/ghostty/blob/main/include/ghostty/vt.h), [Ghostty architecture overview](https://deepwiki.com/ghostty-org/ghostty/2-core-architecture).

### WezTerm — terminal model, image resources, and mux separation

- WezTerm's `wezterm-term` crate is explicitly a terminal-emulation core: it parses escape sequences, models cells and scrollback, supports hyperlinks and image protocols, and accepts a writer supplied by its caller. It does not own a GUI or PTY.
- Its `Screen` model distinguishes primary and alternate screens and uses a bounded line collection for scrollback; resize reflow is an explicit operation, not an accidental side effect.
- Its multiplexer is a separate subsystem with domains, windows, tabs, panes, and PTY-backed processes. The documentation treats remote/local domains as distinct concepts.
- This is a useful example of not coupling terminal emulation to window management or session multiplexing.

**Underterm takeaway:** retain separate terminal, session, renderer, and frontend crates. Kitty graphics should become a separately bounded resource/placement subsystem; do not put image bytes directly into terminal cell strings. A multiplexer is a future product layer, not a prerequisite for the terminal MVP.

Sources: [wezterm-term crate](https://github.com/wez/wezterm/blob/main/term/README.md), [terminal screen model](https://github.com/wez/wezterm/blob/main/term/src/screen.rs), [mux architecture](https://github.com/wez/wezterm/blob/main/mux/src/lib.rs), [multiplexing docs](https://wezterm.org/multiplexing.html).

## Benchmark policy for Underterm

A valid comparison must pin terminal version/commit, OS/kernel, compositor, GPU/driver, CPU governor, font, fontconfig cache state, resolution, scale factor, terminal dimensions, scrollback limit, renderer backend, and workload. Run warm-up plus repeated samples; publish median and p95/p99 where meaningful. Do not compare results collected under different display stacks as if they were controlled.

| Dimension | Example workload | Metric | What it does not prove |
|---|---|---|---|
| PTY throughput | sustained plain text / escape-heavy output | bytes/s, parse rows/s | typing latency or smoothness |
| Input latency | key-to-PTY echo with a controlled echo child | p50/p95/p99 | maximum output throughput |
| Render throughput | full-screen and sparse-cell updates | frame time, CPU/GPU time | actual display presentation |
| Presentation | compositor feedback when available | commit-to-present latency, discarded frames | parser throughput |
| Scroll performance | large scrollback + continuous output | frame pacing, dropped frames | startup speed |
| Memory | idle, active, large scrollback, image-heavy | RSS/PSS and cache bytes | CPU efficiency |
| Startup | cold and warm launch | process-to-first-frame | steady-state behavior |
| Idle cost | no output, cursor blink, hidden/occluded | CPU wakeups and CPU% | peak performance |

Required workloads:
- plain ASCII output, colored output, escape-heavy output, and mixed output;
- small and large terminal dimensions;
- sparse updates versus full-screen repaint;
- CJK, combining marks, emoji modifiers and ZWJ sequences;
- heavy scrollback and repeated resize;
- large image decode and Kitty transfer/placement (once implemented);
- long-running PTY output while typing and resizing.

**Benchmark gate:** no renderer or parser optimization is accepted solely on a microbenchmark. It must improve a representative workload without regressing input latency, memory, or correctness.

## Decisions and action items

### Adopt now
- [ ] Keep terminal state independent from PTY, GUI, and renderer.
- [ ] Add a reference terminal harness with golden screen state and escape-sequence fixtures.
- [ ] Add benchmark reporting that separates throughput, latency, frame time, presentation, startup, and memory.
- [ ] Implement a minimal real Wayland client: connect, discover globals, create xdg-shell toplevel, allocate SHM buffers, draw a test frame, process configure/release/frame callbacks, and close cleanly.
- [ ] Connect one PTY to that window only after the standalone Wayland frame path is stable.
- [ ] Keep CPU SHM as the first backend; profile before adding GPU/DMA-BUF.
- [ ] Preserve byte-bounded queues and fair per-iteration PTY processing.

### Defer deliberately
- [ ] Multi-window server/daemon mode.
- [ ] Multiplexer, tabs, splits, remote domains.
- [ ] Dedicated render thread.
- [ ] SIMD parser optimization.
- [ ] GPU renderer and DMA-BUF.
- [ ] Full IME, multi-seat, and clipboard feature matrix.
- [ ] Kitty graphics and video pipeline until the text-only window is stable.

### Acceptance criteria for the next milestone
1. A real Wayland compositor connection works on at least one wlroots compositor and one of KWin/Mutter.
2. A toplevel window is created and renders a deterministic test pattern using SHM.
3. Configure serials are acknowledged correctly; no in-flight buffer is overwritten or freed.
4. Resize, close, compositor disconnect, and buffer release are handled without panic or resource leak.
5. PTY output does not starve keyboard/window events once PTY integration is added.
6. CI includes protocol-independent tests; compositor integration tests are clearly separated and reproducible.

## Source and evidence limitations

- Repository READMEs and selected source files were checked; this is not a full line-by-line audit of four large codebases.
- Performance statements made by project maintainers are attributed as project claims. The benchmark tool's documented scope is treated as the authority for what it measures.
- Foot mirrors/forks can drift from upstream. Confirm upstream behavior before implementation.
- No terminal performance ranking is asserted here. Underterm needs its own reproducible measurements on its target hardware and compositor.
