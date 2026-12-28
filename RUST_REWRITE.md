# Rust rewrite

This branch is the standalone Rust implementation of [underterm](https://github.com/tarilka0gg/underterm). It is intentionally **Rust-only**: no upstream C source, C headers, C build system, or runtime dependency on the original implementation belongs in this branch.

The original upstream repository remains available separately and may be consulted as a behavioural reference. Do not copy its C implementation into this branch.

## Goals

- Reimplement underterm in Rust while preserving its defining behaviour.
- Keep the terminal core independent of window systems and rendering backends.
- Preserve the original MIT licensing and copyright notices.
- Port behaviour in small, reviewable milestones and validate it with Rust tests.
- Prefer safe Rust. Any required unsafe code must be isolated, documented and tested.

## Workspace

- `underterm-core`: screen grid, cells, cursor, scrolling regions and rendition state.
- `underterm-parser`: incremental VT/ANSI parser, CSI/SGR dispatch, OSC 8 links and resumable DEC private-mode events.
- `underterm-terminal`: primary/alternate screen orchestration, DEC mode application, bounded scrollback integration and xterm keyboard/paste/focus/mouse input encoding.
- `underterm-scrollback`: bounded history storage and soft-wrap metadata.
- `underterm-session`: PTY creation and child-process lifecycle.
- `underterm-renderer`: CPU glyph rasterization and frame composition.
- `underterm-wayland`: Wayland shared-memory frame preparation, damage tracking, buffer ownership and protocol-independent `xdg_surface` configure/frame scheduling state.

Future Rust crates may include graphics, configuration, a native Wayland frontend, an X11 frontend and the application entry point. They must be implemented in Rust and added with their own tests.

## Migration rules

1. The target implementation is Rust-only.
2. Do not add `.c`, `.h`, C-generated sources, C build scripts, or Makefile-based upstream build infrastructure.
3. Do not add build steps that compile or link the upstream C implementation.
4. Consult the upstream repository remotely or through separate local reference material; keep that reference outside this branch.
5. Add Rust unit and integration tests for each subsystem. Differential testing may use captured fixtures, not a C runtime dependency.
6. Keep performance baselines for startup, input-to-frame latency, output throughput, scrollback memory and image/video paths.
7. Do not claim feature parity until it is demonstrated by tests.

## Local validation

Run the same checks as CI from the workspace root:

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
```

## Current status

Implemented so far:

- `underterm-core`: bounded-dimension screen grid with fallible allocation, cell rendition, cursor operations, erase/insert/delete operations, Unicode cell-width handling and wide-glyph integrity checks after row edits and resize.
- `underterm-parser`: incremental byte-stream VT parser using `vte`, cursor movement, erase/insert/delete operations, scrolling regions, semicolon/colon SGR colours, OSC 8 hyperlinks and resumable DEC private-mode events.
- `underterm-scrollback`: bounded FIFO row history with soft-wrap metadata and configurable retention.
- `underterm-session`: PTY creation, child process lifecycle, terminal environment and resize/input/output APIs.
- `underterm-terminal`: primary/alternate screen orchestration, DEC modes, xterm key/paste/focus/mouse encoding, bounded scrollback capture, ED3 scrollback clearing, and RIS (`ESC c`) full reset of both screens, scrollback and terminal modes.
- `underterm-renderer`: fontdue-backed CPU RGBA renderer with fallible frame allocation, indexed/true-colour palette, bounded glyph cache and common text rendition attributes.
- `underterm-wayland`: checked shared-memory frame preparation, ARGB8888/XRGB8888 conversion, rectangular updates, bounded damage tracking, buffer ownership, xdg-surface configure/ack serial tracking, integer HiDPI scaling and frame-callback redraw pacing. This is still not a Wayland protocol client or window backend.

Still missing before this can be called a complete terminal emulator:

- PTY signal handling, robust child shutdown/reaping and asynchronous I/O integration.
- Broader VT/DEC private-mode coverage and synchronized output.
- Logical-line scrollback reflow and compression.
- System font discovery, shaping/ligatures, grapheme clusters and renderer integration/performance tuning.
- Wayland connection/global binding, actual mmap-backed `wl_shm` pool/buffer lifecycle, `xdg-shell` window management, keyboard/pointer dispatch and native event loop.
- X11 frontend.
- Kitty Graphics Protocol and image lifecycle.
- Clipboard, selection and live configuration.

The Rust workspace is a development foundation, not a runnable terminal yet. Do not claim feature parity until each subsystem has been implemented and validated.
