# underterm-rs — Complete Roadmap and Project Status

> **Documentation snapshot: 2026-12-31.** Target branch: `rust-rewrite`. This document describes the repository's implementation status and the work required to reach a complete, efficient terminal emulator. Checkboxes describe code that exists in the repository, not merely planned work.

## 1. Project goal and engineering rules

- This project is a full Rust rewrite of [tarilka0gg/underterm](https://github.com/tarilka0gg/underterm).
- Long-term target: a lightweight, fast terminal emulator for Wayland and X11, with Kitty graphics support and image/video capabilities beneath terminal text.
- The `rust-rewrite` branch must remain **100% Rust**:
  - no C/C++ source files;
  - no C/C++ headers;
  - no Makefile/CMake/Meson or remnants of the old build system;
  - no linking or launching the upstream C program as a runtime dependency;
  - upstream may be used as an external behavioral reference.
- Preserve clear subsystem boundaries:
  - core does not know about the window system;
  - parser decodes byte streams and emits operations/events;
  - terminal applies those operations to screens and scrollback;
  - session manages PTY and child process;
  - renderer converts terminal state into pixels;
  - Wayland/X11 frontends manage windows, input, presentation, and platform events.
- Prefer safe Rust. The workspace currently forbids unsafe code globally. Do not relax this policy merely to make mmap easier. If unsafe code becomes unavoidable, isolate it in the smallest possible module/crate and document its justification, invariants, and tests.
- Do not claim upstream compatibility based on similar appearance or a small number of tests. Every important area needs tests and documented differences.

## 2. Repository status — implemented work

The research and documentation pass was updated on `rust-rewrite` on 2026-12-31. The runtime-code baseline described here is commit `b019e0fea7bd5dc8dca9d7a564f118f2929209fc`; later commits in that series update documentation rather than runtime implementation. Earlier CI run #181 passed the Rust-only guard, rustfmt, workspace tests, and Clippy for that implementation baseline. CI for later documentation commits must be checked separately.

### 2.1 Workspace and crates

- [x] `underterm-core` — independent screen model.
- [x] `underterm-parser` — VT/ANSI parser built on `vte`.
- [x] `underterm-scrollback` — bounded history of scrolled rows.
- [x] `underterm-session` — basic PTY and process-lifecycle layer using `portable-pty`.
- [x] `underterm-terminal` — screen orchestration and terminal input encoding.
- [x] `underterm-renderer` — CPU renderer built on `fontdue`.
- [x] `underterm-wayland` — SHM buffer, damage, buffer-pool, and window-state primitives; **not yet a Wayland client**.
- [x] Cargo workspace using the Rust 2024 edition and declaring Rust 1.85 as MSRV.
- [x] Global lint forbidding unsafe code.
- [x] CI for `rust-rewrite`: Rust-only guard, `cargo fmt`, `cargo test`, and `cargo clippy`.
- [x] Policy prohibiting legacy C code in the rewrite branch.

### 2.2 `underterm-core`

- [x] Terminal cell grid, cursor, attributes, and colors.
- [x] Default, indexed, and RGB colors.
- [x] Bold, faint, italic, underline, blink, inverse, hidden, and strikethrough attributes.
- [x] Cell-width handling and continuation cells for wide characters.
- [x] Unicode width through `unicode-width`.
- [x] Wraparound and delayed wrap.
- [x] Line feed, carriage return, backspace, and tab.
- [x] Scroll regions and scroll up/down.
- [x] Insert/delete characters and lines.
- [x] Erase characters, line, and display.
- [x] Hyperlink identifiers stored in cells.
- [x] Cleanup of orphaned wide-glyph cells after row edits and resize.
- [x] Fallible allocation and dimension-overflow checks.
- [x] Screen reset restores default wraparound, saved cursor, rendition, and hyperlink state.
- [ ] Logical-line reflow when terminal width changes.
- [ ] Complete grapheme-cluster, combining-mark, variation-selector, and emoji-ZWJ handling.
- [ ] Configurable tab-stop state, if not already complete.
- [ ] Differential tests against a reference terminal.

### 2.3 `underterm-parser`

- [x] Incremental byte-stream parser using `vte`.
- [x] CSI cursor movement, erase, insert/delete, and scroll-region operations.
- [x] SGR semicolon and colon forms, indexed colors, and true color.
- [x] OSC 8 hyperlinks with a limit on unique links.
- [x] DEC private-mode events and the ability to resume parsing after a mode change.
- [x] Scrollback rows for hard line feed, soft wrap, and explicit CSI scroll-up.
- [x] Origin mode `?6`.
- [x] ED3 (`CSI 3 J`) as a separate scrollback-clear signal.
- [x] ESC 7/8/D/E/M: save/restore cursor, IND, NEL, and RI.
- [x] RIS (`ESC c`) as a full-reset signal.
- [ ] Full CSI/ESC/OSC/DCS sequence coverage and terminal responses.
- [ ] Safe limits for every parameter buffer and payload.
- [ ] DCS passthrough and well-defined handling of unknown sequences.
- [ ] Synchronized output (`?2026`) and correct update batching.
- [ ] DECRQM/DECRQSS and responses to application queries.
- [ ] Complete tab-stop, character-set designation, and DEC-mode handling.
- [ ] Parser fuzzing and tests for every possible split point across input chunks.

### 2.4 `underterm-scrollback`

- [x] Bounded FIFO history.
- [x] Configurable retained-row limit.
- [x] Soft-wrap metadata.
- [x] Integration with rows emitted by parser/terminal.
- [ ] Logical-line reflow after resize.
- [ ] Memory-budget policy measured in bytes, not only row count.
- [ ] Optional compression of cold history.
- [ ] Scrollback viewport, scroll offset, and selection anchors.
- [ ] Long-running stress tests and memory-stability validation.

### 2.5 `underterm-session`

- [x] Basic PTY creation.
- [x] Child-process startup and input/output/resize APIs.
- [x] Terminal environment configuration.
- [ ] Nonblocking asynchronous reads and writes.
- [ ] Integration with frontend event loops.
- [ ] SIGCHLD handling, child reaping, and exit status.
- [ ] Correct shutdown: SIGHUP/SIGTERM, timeout, then SIGKILL as a last resort.
- [ ] Error handling for spawn/partial initialization and complete resource cleanup.
- [ ] PTY resize propagation through TIOCSWINSZ and SIGWINCH.
- [ ] Backpressure: bounded input/output queues and no unbounded buffering.
- [ ] Tests for self-exiting child, ignored signals, heavy output, closed stdin, and nonzero exit.
- [ ] Tests on Linux and any other supported platforms.

### 2.6 `underterm-terminal`

- [x] Primary and alternate screens.
- [x] Application cursor, origin, wraparound, and cursor-visibility modes.
- [x] Alternate-screen modes `?47`, `?1047`, and `?1049`.
- [x] Basic, button-motion, and any-motion mouse tracking.
- [x] SGR mouse and legacy X10 encoding.
- [x] Focus reporting.
- [x] Bracketed paste.
- [x] Key and modifier encoding.
- [x] ED3 clears scrollback without clearing the visible screen.
- [x] RIS resets both screens, scrollback, and modes.
- [ ] Full DEC/xterm mode matrix.
- [ ] Extended keyboard protocol (for example Kitty keyboard protocol), if aligned with product direction.
- [ ] OSC 52 clipboard with security policy and user consent.
- [ ] Selection model: selecting, copying, and link detection.
- [ ] Synchronized output and update batching.
- [ ] TUI behavior tests (vim, tmux, htop, less, shells, and editors).

### 2.7 `underterm-renderer`

- [x] CPU RGBA frame.
- [x] Glyph rasterization through `fontdue`.
- [x] Bounded glyph cache.
- [x] Reusable `render_into` path.
- [x] Colors, inverse, faint, bold, synthetic italic, underline, and strikethrough.
- [x] Fallible allocation and frame-size validation.
- [ ] Cursor drawing and cursor shapes.
- [ ] System font discovery and fallback.
- [ ] Text shaping and ligatures (for example HarfBuzz), while preserving terminal-cell semantics.
- [ ] Combining marks, emoji, and grapheme-cluster composition.
- [ ] Blink timing and reduced redraw work during blink.
- [ ] Optional GPU renderer, only after CPU benchmarks.
- [ ] Damage-aware rendering so a single-cell change does not require a full-screen repaint.
- [ ] Line/row or tile cache if measurements demonstrate a benefit.
- [ ] Golden-image tests and pixel-diff comparisons.

### 2.8 `underterm-wayland`

- [x] SHM ARGB8888/XRGB8888 formats.
- [x] Dimension, stride, and pool-size validation.
- [x] Channel conversion and ARGB premultiplication.
- [x] Full-frame and rectangular-region updates.
- [x] Buffer pool states: Available/Rendering/InFlight.
- [x] Damage tracker: clipping, merging, rectangle limit, and full-surface fallback.
- [x] Window state: logical/physical size, integer scale, configure staging, and serial handoff.
- [x] Redraw coalescing and frame-callback pacing.
- [ ] Connect to `wl_display` and handle connection errors.
- [ ] Registry discovery and binding of required globals.
- [ ] Bind `wl_compositor`, `wl_shm`, and `xdg_wm_base`.
- [ ] Create `wl_surface`, `xdg_surface`, and `xdg_toplevel`.
- [ ] Real mmap-backed SHM pool and buffers.
- [ ] Acknowledge configure serials at the correct point in the lifecycle.
- [ ] Commit surfaces, process buffer release, and resize without reusing in-flight buffers.
- [ ] Event queue/event loop and frame callbacks.
- [ ] Keyboard through `wl_seat`/`wl_keyboard` and XKB keymaps.
- [ ] Pointer, wheel, buttons, and focus.
- [ ] HiDPI, fractional scaling (when protocol is available), and output changes.
- [ ] Clipboard/primary selection through the relevant protocols.
- [ ] Test on multiple compositors, such as Sway, KWin, and GNOME/Mutter.

### 2.9 Missing product components

- [ ] Application binary and entry point.
- [ ] CLI for command/shell, working directory, environment, and title.
- [ ] Configuration and reload without restarting.
- [ ] Font configuration, size, spacing, colors, and opacity.
- [ ] Diagnostic logging with levels and without flooding stderr.
- [ ] X11 frontend.
- [ ] Kitty Graphics Protocol.
- [ ] Images in scrollback and correct resource cleanup.
- [ ] Video: frame transport/update, synchronization, throttling, and lifecycle.
- [ ] Packaging, installation, desktop entry, icons, and man page.
- [ ] User documentation and troubleshooting.
- [ ] Release workflow, versioning, changelog, and artifacts.

## 3. Delivery roadmap — from foundational work to product

The order is deliberate: correctness and observability first, then a real backend, then expensive features and optimization. Do not jump to GPU rendering or codecs before the basic pipeline has measurements.

### Phase 0 — secure the foundation

1. [ ] Add `docs/ARCHITECTURE.md` with a data-flow diagram and crate boundaries.
2. [x] Add an evidence-based Wayland/event-loop research note: `docs/ARCHITECTURE_RESEARCH_WAYLAND.md`.
3. [x] Add a final source-backed competitor audit and benchmark policy: `docs/RESEARCH_FINAL_COMPETITIVE_AUDIT.md`.
4. [ ] Convert the research recommendations into reviewed ADRs before selecting final runtime dependencies.
5. [ ] Add architecture decision records (ADRs) for the event loop, font stack, GPU, images, and configuration.
6. [ ] Define MSRV policy and test exactly Rust 1.85 plus stable.
7. [ ] Require `cargo test --workspace --all-targets --locked`.
8. [ ] Keep a test that rejects C/C++ files and legacy build files (the CI guard already exists).
9. [ ] Add `cargo doc --workspace --no-deps` to validation.
10. [ ] Add a minimal startup smoke test once the application binary exists.
11. [ ] Record the current performance baseline before major changes.
12. [ ] Reproduce every bug with a test before changing implementation.

**Exit criteria:** stable CI, documented architecture, reproducible tests, and an initial performance baseline.

### Phase 1 — terminal correctness

1. [ ] Build a supported-sequence matrix: name, bytes, effect, test, and status.
2. [ ] Test every parser sequence as one buffer, one-byte chunks, and randomized chunks.
3. [ ] Add boundary tests for CSI/OSC/DCS parameters and malformed input.
4. [ ] Verify DECSC/DECRC save/restore the required state according to the reference; do not assume saving only the cursor position is sufficient.
5. [ ] Verify tab stops, character sets, scroll regions, origin mode, and wrap semantics.
6. [ ] Add grapheme clusters and combining marks; distinguish scalar values, grapheme clusters, and terminal cells.
7. [ ] Add resize tests for wide characters, soft wrap, and cursor behavior.
8. [ ] Implement scrollback reflow with viewport anchors.
9. [ ] Implement synchronized output and memory limits.
10. [ ] Add application-level TUI tests and fixtures captured from real sessions.

**Exit criteria:** parser and screen model pass the conformance suite and do not break common TUI applications.

### Phase 2 — PTY and process management

1. [ ] Define the session API: start, read-ready, write, resize, signal, shutdown, and exit status.
2. [ ] Implement nonblocking I/O and bounded queues.
3. [ ] Implement child watching and reaping.
4. [ ] Define shutdown policy and timeouts.
5. [ ] Propagate resize events to the PTY.
6. [ ] Test backpressure, output bursts, child exit, broken pipes, EINTR, and partial writes.
7. [ ] Add telemetry: bytes in/out, queue depth, child state, and I/O latency.
8. [ ] Integrate session with an event-loop abstraction that does not depend on a particular frontend.

**Exit criteria:** a long-running shell/TUI works without blocking the UI, leaking resources, or allowing unbounded memory growth.

### Phase 3 — working Wayland MVP

1. [ ] Select `wayland-client` and `wayland-protocols`; verify versions and MSRV in Cargo.lock.
2. [ ] Build connection and registry modules; detect missing required globals.
3. [ ] Bind compositor, SHM, and xdg_wm_base.
4. [ ] Create surface, xdg_surface, and xdg_toplevel.
5. [ ] Handle initial configure, acknowledge its serial, and only then commit.
6. [ ] Add real SHM pools/buffers with correct size, stride, mmap, and ownership.
7. [ ] Keep at least two buffers; never modify a buffer that is in flight.
8. [ ] Handle wl_buffer.release and safe buffer reuse.
9. [ ] Connect damage tracking to surface commits.
10. [ ] Connect frame callbacks and render only as often as needed.
11. [ ] Add keyboard/keymap and pointer input.
12. [ ] Integrate the event loop with PTY I/O.
13. [ ] Start a shell in the window and display text.
14. [ ] Test resize, minimize, close, compositor restart, and HiDPI.
15. [ ] Test Sway, KWin, and Mutter; document protocol-version limitations.

**Exit criteria:** the terminal opens a Wayland window, renders text, accepts keyboard input, handles resize, and shuts down the PTY correctly.

### Phase 4 — renderer and typography

1. [ ] Add cached font discovery.
2. [ ] Add font fallback per grapheme cluster.
3. [ ] Integrate shaping (HarfBuzz) and rasterization (for example FreeType) after deciding the font architecture.
4. [ ] Preserve monospace cell metrics and provide explicit ligature control.
5. [ ] Handle combining marks, variation selectors, and emoji ZWJ sequences.
6. [ ] Add block/beam/underline cursors and blink behavior.
7. [ ] Add golden tests for colors, glyph metrics, and clipping.
8. [ ] Implement dirty rows/cells and partial redraw.
9. [ ] Benchmark the CPU renderer before evaluating GPU rendering.
10. [ ] Keep a CPU fallback for weaker hardware and diagnostics.

**Exit criteria:** correct Unicode rendering, low input-to-photon latency, and no full repaint for every small update.

### Phase 5 — X11 frontend

1. [ ] Separate the frontend from terminal core through a shared window-backend interface.
2. [ ] Select a library/protocol (for example `x11rb`) after API review.
3. [ ] Implement window lifecycle, expose, resize, DPI, clipboard, keyboard, and pointer.
4. [ ] Reuse the same renderer and session layer.
5. [ ] Test on Xorg and XWayland.
6. [ ] Ensure X11 does not force Wayland dependencies into builds, and vice versa.

**Exit criteria:** the same terminal core runs on X11 without duplicated terminal logic.

### Phase 6 — Kitty Graphics Protocol and multimedia

1. [ ] Review the current Kitty Graphics Protocol specification.
2. [ ] Implement transport parsing: APC, chunking, base64, size limits, and validation.
3. [ ] Support image IDs, placements, deletion, and lifecycle.
4. [ ] Decode formats through maintained, safe libraries.
5. [ ] Add an image cache with memory budget and eviction policy.
6. [ ] Composite images below/above text with alpha blending and clipping.
7. [ ] Ensure images scroll with the correct lines and disappear when their history is evicted.
8. [ ] Add protocol fixtures and golden-image tests.
9. [ ] Add video only after still images: frame scheduling, decode queue, overload frame dropping, and refresh synchronization.
10. [ ] Enforce CPU/GPU/memory limits for untrusted payloads.

**Exit criteria:** graphics behavior matches the selected protocol, memory remains bounded, and decoding does not block typing.

### Phase 7 — configuration, UX, and releases

1. [ ] Define configuration format, schema, and versioning.
2. [ ] Implement defaults, validation, migration, and reload.
3. [ ] Add CLI options for shell/command, cwd, environment, title, font, dimensions, and logging.
4. [ ] Add clipboard/selection, URL handling, and accessibility.
5. [ ] Package for Linux distributions with desktop file, icons, and man page.
6. [ ] Add release CI: tests, artifacts, SBOM, checksums, and signatures if required.
7. [ ] Write user documentation, FAQ, and troubleshooting guide.
8. [ ] Test upgrades/config migration and installation on a clean system.

**Exit criteria:** users can install, configure, and run the application without manually starting development components.

### Phase 8 — hardening and stabilization

1. [ ] Fuzz parser, configuration parser, image protocol, and PTY input.
2. [ ] Run 8–24 hour soak tests with heavy output.
3. [ ] Test memory plateau and resource leaks.
4. [ ] Test compositor crash/restart and display disconnection.
5. [ ] Run terminal compatibility suites.
6. [ ] Test multiple fonts, DPI settings, resolutions, and compositors.
7. [ ] Audit dependencies, licenses, and vulnerabilities.
8. [ ] Prepare a release candidate and freeze new features.

## 4. Optimization backlog

Optimization must be profile-driven: baseline first, identify a hotspot, change it, then benchmark again. Do not optimize based on intuition alone.

### 4.1 Parser and input stream

- [ ] Process bytes without unnecessarily converting the entire stream to String.
- [ ] Reduce hot-path allocations; use small buffers/stack storage where sizes are bounded.
- [ ] Reuse CSI/OSC parameter buffers and vectors.
- [ ] Avoid allocating a String for every sequence or cell.
- [ ] Minimize dispatch and branching on common text paths.
- [ ] Batch ordinary text between control sequences where parser semantics permit it.
- [ ] Set hard limits for OSC/DCS/CSI lengths and define behavior on overflow.
- [ ] Avoid quadratic behavior on long sequences and malformed input.
- [ ] Benchmark ASCII throughput, UTF-8, SGR-heavy, OSC-heavy, random bytes, and split sequences.
- [ ] Profile the parser separately from renderer and PTY.

### 4.2 Screen/grid

- [ ] Measure Cell layout and padding; consider compact representation only after measurement.
- [ ] Separate hot fields (glyph, width, colors/attributes) from rare metadata (hyperlink).
- [ ] Consider palette/index-color storage instead of duplicating full RGB values in every cell.
- [ ] Avoid cloning whole rows; prefer moves and buffer rotation.
- [ ] Use row-level dirty flags and change generations.
- [ ] Avoid normalizing every row after a one-cell edit; limit work to affected ranges.
- [ ] Maintain wide-glyph invariants locally.
- [ ] Preallocate grid/scrollback when dimensions are known.
- [ ] Use fallible reserve for large dimensions and enforce a maximum surface area.
- [ ] Evaluate a row ring buffer for scrolling instead of copying the whole grid.
- [ ] Benchmark one-line scroll, insert/delete, resize, random edits, and large grids.

### 4.3 Scrollback

- [ ] Measure bytes per row and total memory, not just row count.
- [ ] Reuse slots/ring-buffer storage instead of frequent allocation.
- [ ] Store logical lines/soft-wrap metadata so reflow does not needlessly copy all history.
- [ ] Consider interning repeated attributes/colors.
- [ ] Compress only cold blocks; keep the active viewport immediately accessible.
- [ ] Use lazy decode/reflow for distant history.
- [ ] Limit hyperlink count and length.
- [ ] Make eviction policy and memory budget configurable.
- [ ] Benchmark 100k/1M synthetic lines, scrolling, resize/reflow, and search.

### 4.4 Renderer

- [ ] Use a glyph atlas/cache with a byte budget, not only an entry-count limit.
- [ ] Include font face, glyph ID, size, hinting, and style in cache keys.
- [ ] Separate metrics cache from bitmap cache.
- [ ] Pre-rasterize frequently used ASCII glyphs.
- [ ] Reuse frame and scratch buffers.
- [ ] Use dirty rectangles/rows; redraw only changed regions.
- [ ] Batch glyph blits and reduce per-cell function calls.
- [ ] Avoid color conversions and allocations inside the render loop.
- [ ] Use SIMD only for measured hotspots such as blending, filling, or pixel conversion.
- [ ] Preserve row-major access and cache locality.
- [ ] Avoid unnecessary copies of the entire frame.
- [ ] Cull areas outside the viewport.
- [ ] Animate blink/cursor separately rather than repainting the entire scene.
- [ ] Evaluate a GPU backend only after measuring CPU cost, transfer cost, and synchronization.
- [ ] Benchmark cold/warm glyph cache, ASCII, Unicode, full repaint, one-cell update, and scroll.

### 4.5 Wayland and presentation

- [ ] Reuse SHM buffers; do not mmap a new buffer for every frame.
- [ ] Never write to an in-flight buffer.
- [ ] Use frame callbacks for pacing instead of an unbounded render loop.
- [ ] Coalesce multiple changes into one frame.
- [ ] Send damage rectangles rather than the full surface when the backend/compositor benefits.
- [ ] Start with two or three buffers; choose the final count by benchmarking latency and throughput.
- [ ] Avoid unnecessary Frame → SHM memcpy; evaluate rendering directly into the destination buffer.
- [ ] Verify pixel format and endianness.
- [ ] Monitor dropped frames, frame-callback latency, and render time.
- [ ] Ensure fractional scaling does not cause uncontrolled memory multiplication.

### 4.6 PTY and event loop

- [ ] Separate PTY reads/writes from the render thread if profiling shows blocking.
- [ ] Use bounded channels and backpressure.
- [ ] Batch reads/writes with time/size limits so the UI is not starved.
- [ ] Do not wake the UI for every byte; group input into batches.
- [ ] Prioritize user interaction over long decode operations.
- [ ] Do not perform font discovery, image decoding, or configuration I/O on the UI thread.
- [ ] Use a monotonic clock for latency measurements.
- [ ] Avoid busy-waiting and excessively frequent polling.
- [ ] Measure p50/p95/p99 input-to-render and PTY-to-screen latency.

### 4.7 Multimedia and GPU

- [ ] Decode away from the main thread.
- [ ] Use a bounded decode queue and drop video frames under overload.
- [ ] Claim zero-copy only when the API guarantees compatible format and ownership.
- [ ] Use image-cache limits, TTL/LRU, and cleanup of unused placements.
- [ ] Batch GPU uploads and use texture atlases where beneficial.
- [ ] Minimize CPU↔GPU synchronization.
- [ ] Reduce preview resolution when an image is displayed small.
- [ ] Do not decode the same image again for every placement.
- [ ] Define limits for image dimensions, image count, payload size, and frame rate.
- [ ] Test GPU reset/device loss and CPU fallback.

### 4.8 Memory and allocator

- [ ] Measure RSS, peak RSS, heap allocations, allocation count, and bytes per terminal cell.
- [ ] Identify short-lived allocation sources.
- [ ] Reuse Vec/String/buffers.
- [ ] Reserve capacity with sensible limits.
- [ ] Do not preallocate huge buffers without justification.
- [ ] Consider an alternative allocator only after testing on target systems.
- [ ] Bound global caches and add eviction.
- [ ] Test stable memory plateau during long scrollback and video workloads.
- [ ] Avoid Arc/Mutex in hot loops without a demonstrated need; prefer ownership and message passing.
- [ ] Watch for fragmentation and excessive retained capacity after temporary spikes.

### 4.9 Build and runtime

- [ ] Test release settings: opt-level=3, thin/fat LTO, codegen-units, and panic strategy on target builds.
- [ ] Do not assume `panic=abort` is always best; consider diagnostics and FFI boundaries.
- [ ] Strip symbols in release while retaining separate debug symbols for profiling.
- [ ] Use feature flags to control optional backends and protocols.
- [ ] Track binary size and link time.
- [ ] Do not enable `target-cpu=native` for universal binaries without an explicit build variant.
- [ ] Measure cold start and time to first frame.
- [ ] Cache font discovery and configuration.
- [ ] Test on weaker hardware and under memory pressure.

## 5. Additional ideas outside the critical path

These are useful directions, but they should not block the first working terminal:

- [ ] Accessibility: screen readers, focus semantics, and selection APIs.
- [ ] IME/input methods, dead keys, and compose sequences.
- [ ] Touch input and gestures if target environments require them.
- [ ] Multiple windows, tabs, splits, and session restore.
- [ ] Scrollback search and regular expressions.
- [ ] URL/link detection and safe opening.
- [ ] Shell integration: prompt markers, current directory, and command status.
- [ ] OSC 8 hyperlinks: hover, click, and security policy.
- [ ] OSC 52 clipboard: allowlist/confirmation.
- [ ] Sixel and other graphics protocols, after demand analysis.
- [ ] Terminfo entry and terminal identification.
- [ ] Compatibility modes for popular emulators.
- [ ] Optional remote sessions/SSH integration, outside core.
- [ ] Session logging/recording and replay.
- [ ] Scrollback export.
- [ ] Local telemetry/debug overlay: FPS, latency, memory, and dropped frames.
- [ ] Opt-in crash reporting with terminal-data redaction.
- [ ] Security model for escape sequences, clipboard, hyperlinks, images, and child processes.
- [ ] Sandboxing or resource limits for image decoders.
- [ ] Flatpak/AppImage/distribution packages depending on release channel.
- [ ] A benchmark suite comparing foot, kitty, alacritty, wezterm, and upstream underterm on identical hardware.
- [ ] Documented differences and intentionally unsupported sequences.

## 6. Definition of done

Every task should include:

1. A problem statement and expected behavior.
2. A regression test reproducing the bug or a test for the new feature.
3. An implementation with explicit invariants.
4. Positive, negative, boundary, and regression tests.
5. A benchmark when the task affects a hot path, memory, I/O, or rendering.
6. An update to implementation-status documentation.
7. CI passing on the current HEAD.
8. No unintended changes outside the task's scope.

**Definition of Done:** the feature works, has tests, preserves the Rust-only policy, does not cause unexplained benchmark regressions, and is documented without overstating its implementation status.

## 7. Findings from the extended research pass (2026-12-31)

See [RESEARCH_INDEX.md](RESEARCH_INDEX.md) for the source catalog and [RESEARCH_FINAL_COMPETITIVE_AUDIT.md](RESEARCH_FINAL_COMPETITIVE_AUDIT.md) for the final competitor comparison and benchmark policy.

### Wayland — architecture corrections

- [ ] Keep configure/ack/commit separate from buffer release and frame callback. These are three distinct mechanisms.
- [ ] Test ordering of multiple configure events and acknowledgement serials.
- [ ] Represent fractional scale in units of 1/120; do not approximate it with integer scale.
- [ ] Implement fractional scaling together with wp_viewporter; surface-local size and buffer pixel size must remain consistent.
- [ ] Use wp_presentation to measure actual presentation time when the compositor exposes it.
- [ ] Keep SHM as the MVP. Adopt DMA-BUF only after format/modifier negotiation, feedback, and synchronization are implemented.
- [ ] Treat IME/text-input as a separate phase; the checked text-input-v3 documentation labels it experimental.
- [ ] Test Sway/wlroots, KWin, and Mutter; document protocol-version differences.

### Terminal and Unicode

- [ ] Do not treat the width of one Rust `char` as a complete text model. Test strings/graphemes, emoji ZWJ, variation selectors, combining marks, and ambiguous width.
- [ ] Pin the Unicode table version and update it explicitly; never fetch the latest UCD during a build.
- [ ] Add official GraphemeBreakTest, emoji-test, and East Asian Width cases.
- [ ] Decide whether bidi (UAX #9) is supported; do not introduce accidental partial support.
- [ ] Separate terminal autowrap from Unicode line breaking (UAX #14).
- [ ] Remember that vte provides parsing and callbacks, not terminal semantics, responses, or resource limits.
- [ ] Use esctest for automation and vttest for manual/visual validation.

### Session and event loop

- [ ] Explicitly reap child processes; do not assume dropping a handle is sufficient.
- [ ] Test session drop, self-exit, child ignoring TERM, output bursts, broken pipes, partial writes, EINTR, and display disconnect.
- [ ] Make an ADR decision: mio + Wayland socket readiness versus calloop versus an async runtime. Do not add Tokio without a measured or architectural reason.
- [ ] Use fair scheduling: cap time/bytes per PTY batch so the UI cannot be starved.
- [ ] Bounded queues and backpressure are required before image/video workloads.

### Renderer and performance

- [ ] Compare fontdue and cosmic-text for ASCII, CJK, emoji, fallback, and cold start.
- [ ] Keep long-lived shaping contexts and scratch buffers.
- [ ] Prioritize input latency, smooth scrolling, CPU use, glyph cache, parse-on-arrival, and redraw-on-change.
- [ ] Measure p50/p95/p99 for key-to-PTY, PTY-to-model, model-to-frame, and frame-to-present.
- [ ] FPS alone is not a substitute for presentation-time measurement.

### Security

- [ ] Set limits for OSC/DCS/APC, image count, decoded dimensions, and total cache size.
- [ ] Detect integer overflow before allocation, stride, and pixel-count calculations; decode away from the UI thread.
- [ ] Restrict OSC 52 clipboard access by default or require consent.
- [ ] Validate OSC 8 schemes and never open links without user interaction.
- [ ] Treat escape sequences and multimedia sent by child processes as untrusted input.
