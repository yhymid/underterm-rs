# Rust rewrite

This branch is the standalone Rust implementation of [underterm](https://github.com/tarilka0gg/underterm). It is intentionally **Rust-only**: no upstream C source, C headers, C build system, or runtime dependency on the original implementation belongs in this branch.

The original upstream repository remains available separately and may be consulted as a behavioral reference. Do not copy its C implementation into this branch or make the Rust application depend on it.

## Goals

- Reimplement underterm in Rust while preserving its defining behavior where that behavior is intentional and compatible with the target platform.
- Keep the terminal core independent of window systems and rendering backends.
- Preserve the original MIT licensing and copyright notices where required.
- Port behavior in small, reviewable milestones and validate each milestone with Rust tests.
- Prefer safe Rust. Any future unsafe code must be narrowly isolated, justified, documented, and tested.
- Make resource limits explicit for untrusted terminal output, image payloads, scrollback, and caches.
- Measure performance using repeatable workloads before adopting complex optimizations.
- Document intentional compatibility differences rather than silently presenting them as bugs or parity.

## Workspace responsibilities

- `underterm-core`: screen grid, cells, cursor, scrolling regions, rendition state, colors, and cell-level Unicode width.
- `underterm-parser`: incremental VT/ANSI parsing, CSI/SGR dispatch, OSC 8 links, and resumable DEC private-mode events.
- `underterm-terminal`: primary/alternate screen orchestration, DEC mode application, bounded scrollback integration, and xterm keyboard/paste/focus/mouse input encoding.
- `underterm-scrollback`: bounded history storage and soft-wrap metadata.
- `underterm-session`: PTY creation and child-process lifecycle primitives.
- `underterm-renderer`: CPU glyph rasterization, glyph caching, and frame composition.
- `underterm-wayland`: Wayland shared-memory frame preparation, damage tracking, buffer ownership, and protocol-independent `xdg_surface` configure/frame scheduling state.

Future Rust crates may include a graphics subsystem, configuration, a native Wayland frontend, an X11 frontend, and the application entry point. They must be implemented in Rust and introduced with tests and explicit dependency review.

## Architectural boundaries

The intended data flow is:

1. The session layer receives bytes from the PTY and forwards them to the parser.
2. The parser converts the byte stream into terminal operations and protocol events. It does not own the screen model.
3. The terminal layer applies operations to the active screen, modes, and scrollback.
4. The renderer reads terminal state and produces pixels without owning PTY or window-system policy.
5. A platform frontend handles the native window, input devices, presentation, and event dispatch.
6. User input is encoded by the terminal layer and written to the PTY through the session layer.

Keep these boundaries explicit. A Wayland-specific type should not leak into the terminal core, and parser callbacks should not directly manipulate a compositor surface.

## Migration rules

1. The target implementation is Rust-only.
2. Do not add `.c`, `.h`, C-generated sources, C build scripts, or Makefile-based upstream build infrastructure.
3. Do not add build steps that compile or link the upstream C implementation.
4. Consult the upstream repository remotely or through separate local reference material; keep that reference outside this branch.
5. Add Rust unit and integration tests for each subsystem. Differential testing may use captured fixtures, not a C runtime dependency in the application.
6. Keep performance baselines for startup, input-to-frame latency, output throughput, scrollback memory, and graphics paths.
7. Do not claim feature parity until it is demonstrated by tests.
8. Bound allocations and payload sizes wherever terminal output can control resource consumption.
9. Keep dependencies minimal, review MSRV/licensing/native build requirements, and commit Cargo.lock.
10. Update documentation whenever implementation status or architectural decisions change.

## Local validation

Run the same checks as CI from the workspace root:

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
```

For documentation and dependency review, also consider:

```sh
cargo doc --workspace --no-deps
cargo tree -e features
cargo audit
```

## Current implementation status

Implemented so far:

- `underterm-core`: bounded-dimension screen grid with fallible allocation, cell rendition, cursor operations, erase/insert/delete operations, Unicode cell-width handling, and wide-glyph integrity checks after row edits and resize.
- `underterm-parser`: incremental byte-stream VT parser using `vte`, cursor movement, erase/insert/delete operations, scrolling regions, semicolon/colon SGR colors, OSC 8 hyperlinks, and resumable DEC private-mode events.
- `underterm-scrollback`: bounded FIFO row history with soft-wrap metadata and configurable retention.
- `underterm-session`: PTY creation, child-process lifecycle primitives, terminal environment setup, and resize/input/output APIs. This is not yet a complete nonblocking event-loop integration.
- `underterm-terminal`: primary/alternate screen orchestration, DEC modes, xterm key/paste/focus/mouse encoding, bounded scrollback capture, ED3 scrollback clearing, and RIS (`ESC c`) full reset of both screens, scrollback, and terminal modes.
- `underterm-renderer`: fontdue-backed CPU RGBA renderer with fallible frame allocation, indexed/true-color palette, bounded glyph cache, reusable render target, and common text rendition attributes.
- `underterm-wayland`: checked shared-memory frame preparation, ARGB8888/XRGB8888 conversion, rectangular updates, bounded damage tracking, buffer ownership, xdg-surface configure/ack serial tracking, integer HiDPI scaling, and frame-callback redraw pacing. This is still not a Wayland protocol client or window backend.

## Missing before this can be called a complete terminal emulator

- PTY signal handling, robust child shutdown/reaping, nonblocking I/O, and event-loop integration.
- Broader VT/DEC private-mode coverage, query responses, and synchronized output.
- Logical-line scrollback reflow, viewport anchoring, and memory-budget policy.
- Full grapheme-cluster handling, system font discovery, font fallback, shaping/ligatures, and renderer integration/performance tuning.
- A real Wayland connection, registry/global binding, mmap-backed `wl_shm` pool/buffer lifecycle, `xdg-shell` window management, keyboard/pointer dispatch, and native event loop.
- X11 frontend.
- Kitty Graphics Protocol, image decoding, image placement, and resource lifecycle.
- Clipboard, selection, configuration, CLI, application entry point, packaging, and release process.
- Automated conformance, fuzzing, and reproducible performance baselines across supported environments.

The Rust workspace is a development foundation, not a runnable terminal yet. Do not claim feature parity until each subsystem has been implemented and validated.
