# Rust rewrite

Development takes place on the [`rust-rewrite`](https://github.com/yhymid/underterm-rs/tree/rust-rewrite) branch. The `master` branch tracks the original C implementation.

This repository is a full Rust rewrite of [underterm](https://github.com/tarilka0gg/underterm), not a long-term C/Rust hybrid.

## Goals

- Reimplement the terminal in Rust while preserving the original project's defining behaviour.
- Keep the terminal core independent of window systems and rendering backends.
- Preserve the original MIT licensing and copyright notices.
- Use the C implementation as a behavioural reference and benchmark baseline during migration.
- Do not claim feature parity until it is demonstrated by tests.

## Planned workspace

- `underterm-core`: screen grid, cells, cursor, scrolling regions and rendition state.
- `underterm-parser`: incremental VT/ANSI parser, CSI/SGR dispatch, OSC 8 links and resumable DEC private-mode events.
- `underterm-terminal`: primary/alternate screen orchestration, DEC mode application, bounded scrollback integration and xterm keyboard/paste/focus/mouse input encoding.
- `underterm-scrollback`: bounded history storage and logical-line reflow.
- `underterm-session`: PTY creation and child-process lifecycle.
- `underterm-renderer`: CPU glyph rasterization and frame composition.
- `underterm-graphics`: Kitty Graphics Protocol and image lifecycle.
- `underterm-wayland`: native Wayland frontend and shared-memory buffers.
- `underterm-x11`: X11 frontend.
- `underterm-config`: configuration parsing and live reload.
- `underterm`: application entry point and event-loop integration.

Android is a later target, after the platform-independent core and Linux frontends are stable.

## Migration rules

1. The target implementation is Rust. C is reference material, not a runtime dependency.
2. Keep the existing upstream source and history intact while the Rust implementation is built alongside it.
3. Port behaviour in small, reviewable milestones.
4. For each subsystem, add Rust unit tests and differential tests against the original implementation where practical.
5. Keep performance baselines for startup, input-to-frame latency, output throughput, scrollback memory and image/video paths.
6. Prefer safe Rust. Any required unsafe code must be isolated, documented and covered by tests.
7. Do not remove the original C implementation until the Rust replacement has demonstrated equivalent behaviour for the relevant subsystem.

## Local validation

Run the same checks as CI from the workspace root:

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
```

## Current status

Implemented so far:
- `underterm-core`: bounded-dimension screen grid, cell rendition, cursor operations, erase operations, Unicode cell-width handling.
- `underterm-parser`: incremental byte-stream VT parser using `vte`, cursor movement, erase/insert/delete operations, scrolling regions, semicolon/colon SGR colours, OSC 8 hyperlinks and resumable DEC private-mode events.
- `underterm-scrollback`: bounded FIFO row history with soft-wrap metadata and configurable retention.
- `underterm-session`: PTY creation, child process lifecycle, terminal environment and resize/input/output APIs.
- `underterm-terminal`: primary/alternate screen orchestration, automatic DEC 47/1047/1049 switching, origin/cursor/wrap modes, application cursor, bracketed paste, focus/mouse mode state, xterm key/paste/focus/mouse encoding and bounded scrollback capture with soft-wrap metadata.
- `underterm-renderer`: fontdue-backed CPU RGBA renderer, indexed/true-colour palette, bounded glyph cache and common text rendition attributes. Exposes reusable RGBA frame storage for platform backends.
- `underterm-wayland`: safe shared-memory frame preparation, checked stride and `wl_shm` pool-size bounds, native-endian ARGB8888/XRGB8888 conversion with required alpha premultiplication, rectangular frame updates, a bounded damage-region accumulator (clipping, coalescing, full-surface fallback), and a protocol-independent buffer ownership state machine (`Available` → `Rendering` → `InFlight` → `Available`) with cancellation and invalid-transition checks. This is not yet a Wayland protocol client or window backend.
- GitHub Actions checks formatting, tests and Clippy on `rust-rewrite`.

Still missing before this can be called a terminal emulator:
- PTY signal handling, robust child shutdown/reaping and asynchronous I/O integration.
- Full VT/DEC private-mode coverage (synchronized output and additional mode interactions remain incomplete).
- Logical-line scrollback reflow and compression. Basic primary-screen scrollback capture is now integrated; alternate-screen output is excluded.
- System font discovery, shaping/ligatures, grapheme clusters and renderer integration/performance tuning.
- Wayland connection/global binding, actual mmap-backed `wl_shm` pool/buffer lifecycle, `xdg-shell` window management, keyboard/pointer dispatch, and native event loop.
- X11 frontend.
- Kitty Graphics Protocol and image lifecycle.
- Clipboard, selection, mouse, keyboard protocol and live configuration.

The Rust workspace is a development foundation, not a runnable terminal yet. Do not claim feature parity until each subsystem has been implemented and validated.
