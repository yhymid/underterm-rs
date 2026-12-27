# Rust rewrite

This repository is a full Rust rewrite of [underterm](https://github.com/tarilka0gg/underterm), not a long-term C/Rust hybrid.

## Goals

- Reimplement the terminal in Rust while preserving the original project's defining behaviour.
- Keep the terminal core independent of window systems and rendering backends.
- Preserve the original MIT licensing and copyright notices.
- Use the C implementation as a behavioural reference and benchmark baseline during migration.
- Do not claim feature parity until it is demonstrated by tests.

## Planned workspace

- `underterm-core`: screen model, cells, cursor, terminal modes and scrollback.
- `underterm-parser`: incremental VT/ANSI parser and dispatch.
- `underterm-renderer`: CPU text and image composition.
- `underterm-graphics`: Kitty Graphics Protocol and image lifecycle.
- `underterm-wayland`: native Wayland frontend and shared-memory buffers.
- `underterm-x11`: X11 frontend.
- `underterm-config`: configuration parsing and live reload.
- `underterm`: application entry point and process/PTY management.

Android is a later target, after the platform-independent core and Linux frontends are stable.

## Migration rules

1. The target implementation is Rust. C is reference material, not a runtime dependency.
2. Keep the existing upstream source and history intact while the Rust implementation is built alongside it.
3. Port behaviour in small, reviewable milestones.
4. For each subsystem, add Rust unit tests and differential tests against the original implementation where practical.
5. Keep performance baselines for startup, input-to-frame latency, output throughput, scrollback memory and image/video paths.
6. Prefer safe Rust. Any required unsafe code must be isolated, documented and covered by tests.
7. Do not remove the original C implementation until the Rust replacement has demonstrated equivalent behaviour for the relevant subsystem.

## Current status

The first milestone adds a Cargo workspace and a platform-independent screen-grid model. It is not yet a usable terminal emulator and does not yet parse VT/ANSI sequences, manage a PTY, render fonts, create windows, or implement Kitty Graphics Protocol.
