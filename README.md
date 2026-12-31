# underterm-rs

A native Rust rewrite of [underterm](https://github.com/tarilka0gg/underterm).

> **Status: early development.** This branch is the Rust implementation, not a C/Rust hybrid. The workspace currently provides a terminal screen model, incremental VT parser, bounded scrollback, PTY session layer, terminal state orchestration, a CPU text renderer, and Wayland buffer-management primitives. It does not yet provide a complete runnable windowed terminal.

## Workspace

- `underterm-core` — cells, screen grid, cursor, scrolling and text attributes.
- `underterm-parser` — incremental VT/ANSI parsing, CSI/SGR, OSC 8 hyperlinks and DEC mode events.
- `underterm-scrollback` — bounded scrollback storage.
- `underterm-session` — PTY creation and child-process lifecycle.
- `underterm-terminal` — primary/alternate screen orchestration and terminal input encoding.
- `underterm-renderer` — CPU glyph rasterization and RGBA frame composition.
- `underterm-wayland` — Wayland-oriented shared-memory frame preparation, damage tracking and buffer lifecycle primitives.

## Build and validate

Requires a Rust toolchain compatible with the workspace MSRV (Rust 1.85 or newer).

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
```

## Project documentation

- [Full roadmap and implementation status](docs/ROADMAP.md) — completed work, remaining work, phased milestones, optimization backlog and out-of-roadmap ideas.
- [Testing and performance handbook](docs/TESTING_AND_PERFORMANCE.md) — test matrix, fuzzing, benchmarks, profiling, memory and latency measurements.
- [Technical references](docs/REFERENCES.md) — curated standards, APIs and technical references.
- [Research catalog](docs/RESEARCH_INDEX.md) — 123 distinct sources, research findings and implementation consequences.
- [Rust rewrite notes](RUST_REWRITE.md) — architecture rules and current implementation summary.

## Current limitations

This is not yet a complete terminal emulator. In particular, the project still needs a native Wayland client/window, an event loop, keyboard and pointer dispatch, robust asynchronous PTY integration, font discovery/shaping, Kitty Graphics Protocol support, configuration handling, and broader terminal compatibility.

The Wayland crate currently contains safe buffer preparation and lifecycle primitives; it does **not** connect to a Wayland compositor or create a window.

## Project structure policy

The `rust-rewrite` branch is Rust-only. Do not add C source files, C headers, C build scripts, or dependencies on the upstream C build. The original project remains available separately at [tarilka0gg/underterm](https://github.com/tarilka0gg/underterm) as a behavioural and compatibility reference.

## License

See [LICENSE](LICENSE).
