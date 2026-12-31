# underterm-rs

A native, Rust-only rewrite of [underterm](https://github.com/tarilka0gg/underterm).

> **Status: early development.** This branch contains the Rust implementation, not a C/Rust hybrid. The workspace currently provides a terminal screen model, an incremental VT parser, bounded scrollback, a PTY session layer, terminal-state orchestration, a CPU text renderer, and Wayland-oriented buffer-management primitives. It does **not** yet provide a complete, runnable windowed terminal emulator.

## Project goals

The long-term goal is a lightweight, responsive Linux terminal emulator with native Wayland and X11 frontends, robust VT/xterm compatibility, correct Unicode handling, and support for modern terminal graphics protocols. The implementation is being developed incrementally: correctness, bounded resource usage, observability, and reproducible tests take priority over feature-count claims or unmeasured optimization.

The `rust-rewrite` branch is strictly Rust-only. The original C project remains a separate behavioral reference and is not a build-time or runtime dependency.

## Workspace

| Crate | Responsibility |
|---|---|
| `underterm-core` | Terminal cells, screen grid, cursor, scrolling, colors, and text attributes. |
| `underterm-parser` | Incremental VT/ANSI parsing, CSI/SGR, OSC 8 hyperlinks, and DEC mode events. |
| `underterm-scrollback` | Bounded scrollback storage and soft-wrap metadata. |
| `underterm-session` | PTY creation and child-process lifecycle primitives. |
| `underterm-terminal` | Primary/alternate screen orchestration, terminal modes, and keyboard/mouse/paste input encoding. |
| `underterm-renderer` | CPU glyph rasterization, glyph caching, and RGBA frame composition. |
| `underterm-wayland` | Wayland-oriented SHM frame preparation, damage tracking, buffer lifecycle, and protocol-independent window state. |

## Build and validate

The workspace uses the Rust 2024 edition and declares Rust 1.85 as its minimum supported Rust version (MSRV). Use a compatible toolchain.

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
```

These commands validate formatting, tests, and Clippy. They do not prove full terminal compatibility or the existence of a working graphical frontend.

## Documentation

- [Roadmap and implementation status](docs/ROADMAP.md) — crate-by-crate status, missing functionality, milestones, optimization work, and definition of done.
- [Testing and performance handbook](docs/TESTING_AND_PERFORMANCE.md) — test strategy, conformance, fuzzing, benchmark workloads, profiling, and measurement methodology.
- [Technical references](docs/REFERENCES.md) — standards, protocol specifications, APIs, libraries, and development tools.
- [Research index](docs/RESEARCH_INDEX.md) — 151 distinct technical references, research findings, and their engineering implications.
- [Rust rewrite notes](RUST_REWRITE.md) — architectural boundaries, migration rules, and current implementation summary.

## Current limitations

This is not yet a complete terminal emulator. Major missing components include:

- A real Wayland client, native window, compositor connection, and event loop.
- Keyboard, pointer, focus, clipboard, and selection integration with the window system.
- Robust nonblocking PTY I/O, child-process reaping, signal handling, and backpressure.
- Full VT/xterm behavior and broader DEC mode coverage.
- Grapheme-aware Unicode handling, system font discovery, font fallback, and text shaping.
- Cursor rendering, damage-aware presentation, and broader renderer validation.
- Kitty Graphics Protocol support and image lifecycle management.
- Configuration, CLI/application entry point, packaging, and user-facing documentation.
- An X11 frontend.

The Wayland crate currently contains safe buffer-preparation and lifecycle primitives. It does **not** connect to a Wayland compositor, create a window, or present frames to a display.

## Project structure policy

The `rust-rewrite` branch must remain 100% Rust:

- Do not add C or C++ source files or headers.
- Do not add the upstream Makefile, CMake, Meson, or other legacy C build infrastructure.
- Do not compile, link, or launch the upstream C implementation as part of this project.
- Do not claim feature parity until it has been demonstrated through documented tests.

The original project is available separately at [tarilka0gg/underterm](https://github.com/tarilka0gg/underterm) and may be consulted as a behavioral and compatibility reference.

## License

See [LICENSE](LICENSE).


## Engineering research

- [Wayland and event-loop architecture research](docs/ARCHITECTURE_RESEARCH_WAYLAND.md) — implementation choices for the native Wayland backend, PTY scheduling, SHM buffer lifecycle, fractional scaling, text shaping, Unicode, and future graphics support.
- [Final competitive architecture audit](docs/RESEARCH_FINAL_COMPETITIVE_AUDIT.md) — source-backed comparison of Alacritty, Foot, Ghostty, and WezTerm, plus benchmark policy and next-milestone acceptance criteria.
