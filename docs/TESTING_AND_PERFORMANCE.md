# underterm-rs — Testing, Benchmarking, and Profiling

> Working handbook for the `rust-rewrite` branch. Run commands from the workspace root. This document describes the intended validation strategy; a listed test or benchmark is not considered implemented until it exists and is run in CI or a documented test environment.

## 1. Quick validation before a commit

```bash
cargo fmt --all -- --check
cargo test --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
```

When changing dependencies:

```bash
cargo check --workspace --all-targets
cargo test --workspace --all-targets
git diff -- Cargo.toml Cargo.lock
```

After intentionally regenerating the lockfile, repeat all checks with `--locked`. Do not commit a dependency change if CI cannot reproduce the build from Cargo.lock.

Additional checks:

```bash
cargo doc --workspace --no-deps
cargo tree -e features
cargo audit
```

`cargo audit` requires a separately installed tool. Project scripts must not silently install development dependencies.

## 2. Test strategy by subsystem

### Core / screen model

- Test dimensions 1×1, typical sizes, very large sizes, and values that would overflow.
- Test allocation failure and ensure invalid dimensions do not cause panics.
- Test cursor boundaries, wrapping, delayed wrap, save/restore, and scroll regions.
- Test wide glyphs when overwriting either half, erasing, inserting/deleting, scrolling, and resizing.
- Test colors and attributes: reset, inverse, faint, hidden, underline, and strikethrough.
- Test Unicode: ASCII, CJK, combining marks, emoji, variation selectors, and ZWJ sequences.
- Test resize behavior for cursor position, top-left intersection, scrollback, and reflow.
- Add property tests that generate random grid operations and verify invariants after every operation.

### Parser

- Feed each sequence as one complete input buffer.
- Feed the same sequence split at every possible byte boundary.
- Test randomized chunking of input.
- Test empty, incomplete, malformed, and excessively long sequences.
- Cover ESC/CSI/OSC/DCS, missing and zero parameters, negative values where representable, and integer overflow.
- Unknown sequences must not hang the parser or cause unbounded memory growth.
- Add a regression test for every fixed parser bug.
- Fuzz arbitrary byte streams with explicit input-size/time budgets; require no panic and bounded resource use.

### Terminal state and input encoding

- Test primary/alternate screen transitions.
- Test enabling, disabling, and resetting every implemented DEC mode.
- Test ED3 and RIS separately.
- Test key encoding for ordinary keys, modifiers, application cursor mode, and function keys.
- Test mouse press/release/motion/wheel, SGR and legacy encodings, and tracking filters.
- Test bracketed paste, including large payloads.
- Test focus-in/focus-out reporting.
- Run TUI integration scenarios with vim, tmux, htop, less, shells, and editors.
- Store input/output byte streams as fixtures. Compare bytes, not text after normalization.

### Scrollback

- Test limits of zero, one, small values, and large values.
- Test eviction of the oldest rows.
- Test soft-wrap metadata and logical-line reflow.
- Clearing scrollback must not accidentally clear the visible screen.
- Run long append/eviction tests and verify memory remains within the configured budget.
- Test viewport anchors when reflow changes row positions.

### Session / PTY

- Test process start and exit with status zero and nonzero.
- Test a child that exits on its own, receives a signal, or ignores a signal.
- Test large output bursts, partial writes, and broken pipes.
- Test resize and SIGWINCH propagation.
- Test shutdown and child reaping; verify no zombie remains.
- Test backpressure when the consumer is slower than the producer.
- Errors during partial session creation must release resources already acquired.
- Prefer a small helper process over depending on a particular user shell.

### Renderer

- Add golden images for fonts, colors, and text styles.
- Test frame dimensions, stride, clipping, and bounds.
- Compare cold-cache and warm-cache behavior.
- Compare full repaint with single-cell and dirty-row updates.
- Use pixel-diff tolerances only where rasterization is platform-dependent.
- Test cache eviction and maximum cache memory.
- Keep Unicode/fallback tests separate from core screen-model tests.

### Wayland

- Test state machines independently of a compositor.
- Test configure events: zero dimensions, resize, repeated configure, and serial ordering.
- Test buffer lifecycle: acquire, submit, release, cancel, and no reuse while in flight.
- Test SHM stride overflow, pool size, pixel format, alpha premultiplication, and region bounds.
- Integration-test a real window on multiple compositors, including input, resize, minimize/restore, and close.
- Protocol integration tests must not be replaced by tests of the state model alone.

## 3. Differential testing and compatibility

- Maintain fixtures containing input bytes, expected screen state, and terminal responses.
- Compare behavior with external references such as upstream underterm, xterm, and popular terminal emulators.
- Classify each discrepancy as a rewrite bug, upstream difference, deliberate design decision, or unsupported feature.
- Do not make the application depend on a C runtime. Differential tests may use a separately built reference program in a test environment, but the Rust release must not require it.
- Prefer screen-state dumps over screenshots alone: pixel output can differ because of fonts and rasterization.
- Add fixtures captured from common TUI applications and real terminal sessions.

## 4. Fuzzing and robustness

- Fuzz parser byte streams.
- Fuzz screen operations using random sequences of resize, erase, insert, scroll, and write.
- Fuzz OSC/CSI parameter parsing and future image-protocol payloads.
- Assert invariants: no panic, no integer overflow, no unbounded growth, and no broken wide-cell invariants.
- Set maximum execution time and maximum input size for every fuzz target.
- When a bug is found, minimize the corpus case and add a normal regression test.
- Consider cargo-fuzz/libFuzzer and sanitizers where supported.

## 5. Benchmark baseline — what to measure

Do not invent FPS or MB/s targets before measuring. First collect a baseline on specified hardware, OS, compositor, fonts, window dimensions, and compiler version.

### Startup

- Process start to first visible frame.
- Cold start and warm start.
- Font discovery and configuration-load time.
- Peak RSS during startup.

### Input latency

Measure each stage separately:

- Key event → bytes written to PTY.
- PTY output → parser update.
- Parser update → frame ready.
- Frame ready → compositor presentation, where it can be measured reliably.

Report p50/p95/p99, not just averages.

### Throughput

- Plain ASCII text.
- UTF-8 and CJK.
- SGR-heavy output.
- OSC/CSI-heavy output.
- Large output from `cat` or a deterministic generator.
- Scroll-heavy output.
- Keep terminal dimensions and font identical across comparisons.

### Rendering

- Full repaint.
- Single-cell update.
- Dirty-row update.
- One-line scroll.
- Resize.
- Cold/warm glyph cache.
- CPU frame-to-SHM pixel conversion.

### Memory

- Idle RSS.
- RSS after starting a shell.
- RSS after 100k/1M scrollback rows.
- Peak memory during large image/video workloads.
- Heap allocation count and allocated bytes.
- Cache bytes and eviction count.
- Memory plateau after a long soak test.

### Responsiveness under load

- Typing during heavy terminal output.
- Typing during image/video decoding.
- Scrolling while output is arriving.
- Resizing while the PTY is active.
- Long-running workloads with many redraw requests.

## 6. Profiling tools

### Criterion

- Add benchmarks under `benches/` for parser, core, scrollback, and renderer.
- Use Criterion for statistical wall-clock measurements and regression tracking.
- Profile the benchmark with `--profile-time` or run its executable without statistical analysis.
- Preserve results as artifacts. Do not compare unrelated machines without normalization.

### Linux perf and flamegraphs

```bash
cargo install flamegraph
cargo flamegraph --release --bench parser
```

- Use `perf` for CPU cycles, instructions, cache misses, branch misses, and context switches.
- Determine whether a hotspot is parsing, memory copying, rasterization, font shaping, or synchronization.
- A flamegraph shows where CPU time is spent; it does not by itself prove that a change improves latency.

### Memory

- `heaptrack ./target/release/underterm` — inspect allocation call stacks, temporary allocations, and potential leaks.
- `dhat` — heap and ad-hoc allocation profiling; use a diagnostic build because allocator instrumentation slows execution.
- `/usr/bin/time -v` — peak RSS and basic process metrics.
- `/proc/<pid>/status` and `smaps_rollup` — inspect RSS/PSS and memory mappings.
- Do not choose a global allocator from one benchmark. Compare representative terminal, cache, and PTY workloads.

### System and graphics

- `perf stat` for hardware counters.
- `strace -c` for syscall cost, for diagnostics only; tracing overhead changes measurements.
- `WAYLAND_DEBUG=1` for protocol diagnosis, not performance benchmarking.
- Use a GPU profiler appropriate to the selected backend only after a GPU backend exists.

## 7. Performance experiment procedure

1. Record commit, Rust version, kernel, CPU, RAM, compositor, font, and resolution.
2. Use a release build with debug symbols if required by the profiler.
3. Run the benchmark several times and record medians/percentiles.
4. Capture CPU and/or heap profiles.
5. Select one hotspot and state one hypothesis.
6. Change only that area.
7. Run all correctness tests.
8. Repeat the benchmark under identical conditions.
9. Check memory, latency, and throughput; one metric must not hide a regression in another.
10. Record the result and decision. If the difference is within noise, avoid complicating the code.

## 8. CI — recommended extensions

The current workflow is intended to run the Rust-only guard, rustfmt, workspace tests, and Clippy. Recommended next steps:

- [ ] `cargo doc --workspace --no-deps`.
- [ ] Test MSRV 1.85 and stable Rust.
- [ ] Linux test matrix; add other supported platforms later.
- [ ] Time-bounded fuzz smoke job.
- [ ] Dependency audit.
- [ ] Benchmark smoke tests (avoid noisy wall-clock thresholds in ordinary CI).
- [ ] Nightly Miri/sanitizer job where selected components are compatible.
- [ ] Benchmark artifacts and baseline comparisons.
- [ ] Release-build smoke test.

## 9. How to interpret results

- Parser throughput in MB/s does not equal low typing latency.
- Low idle RSS does not imply low peak RSS with images.
- FPS without input-to-photon latency can hide delays.
- Dirty rendering will not help if the parser or PTY blocks the event loop.
- A GPU can make small updates slower because of upload and synchronization costs.
- Caches can improve throughput while increasing RSS; enforce a budget.
- SIMD and unsafe code are not automatically faster.
- Debug-build results do not represent release performance.
- Every benchmark must document its workload and environment.

## 10. Additional requirements from research

### Conformance harness

- [ ] Build a headless terminal-core harness independent of the GUI.
- [ ] Evaluate esctest as an automated sequence suite after reviewing its license and CI integration.
- [ ] Use vttest for manual validation; record its version and results.
- [ ] Define an oracle for every test: byte response, terminal state, screenshot/golden image, or manual inspection.
- [ ] Do not treat every vttest scenario as an automatically gateable test.

### Unicode fixtures

- [ ] Pin the UCD/Unicode version used by each release.
- [ ] Use GraphemeBreakTest, EastAsianWidth, LineBreak, and emoji-test data.
- [ ] Test ambiguous width with CJK mode both enabled and disabled.
- [ ] Test emoji ZWJ sequences and variation selectors at whole-string/grapheme level.
- [ ] Separate segmentation, cell-width, shaping, and raster-output tests.

### Wayland integration

- [ ] Test buffer release independently from frame callbacks; simulate delayed release.
- [ ] Test fractional scaling at 1.0, 1.25, 1.5, 1.75, and 2.0 with rounding and viewporter behavior.
- [ ] Test presentation feedback and fallback when the global is unavailable.
- [ ] Bind the highest global version that does not exceed the server-supported version.
- [ ] Test IME preedit, commit, cancel, focus enter/leave, and multi-seat behavior where applicable.

### PTY and scheduler

- [ ] Drop a session and verify shutdown/reaping against the documented policy.
- [ ] Test HUP/TERM escalation, timeout, KILL, wait, and reap.
- [ ] Test output flooding while typing; measure p99 input latency.
- [ ] Test queue saturation, backpressure, and fairness.

### Renderer/font experiments

- [ ] Benchmark fontdue against cosmic-text for ASCII, CJK, emoji, fallback, and cold start.
- [ ] Measure allocations per frame and cache bytes.
- [ ] Test persistent shaping contexts/caches and eviction.
- [ ] Add frame-to-present measurement using Wayland presentation-time where available.

## 11. Comparative benchmark workloads and findings

- [ ] Add workloads inspired by VTE benchmark/Termbench: dense cells, long lines, full/partial/top/bottom-region scrolling, Unicode/CJK/emoji, per-cell color, CSI-heavy output, and image payloads.
- [ ] Measure parser throughput and presentation latency separately. A cat + DSR-style benchmark can show that a parser processed a stream before responding; it does not prove that the final frame has already been displayed.
- [ ] Every result table must record exact commit, terminal version, OS/kernel, CPU/GPU, compositor, font, window size, scrollback limit, build profile, cache warm-up, and repetition count.
- [ ] Report median, p90/p95/p99, and spread, not only the average.
- [ ] Do not rank results collected with different window sizes, fonts, or machines.
- [ ] Include power/idle CPU and memory footprint; an interactive terminal must also behave well when no output is arriving.
- [ ] Treat feature matrices such as terminfo.dev as test snapshots, not normative specifications.
- [ ] Do not redesign architecture based on marketing performance claims. Use reference source code to form hypotheses and validate decisions with local profiles.
- [ ] Add a compatibility baseline inspired by popular terminals: core VT, modern TUI, rich protocols, Unicode, graphics, and IME. Report each category separately.

Benchmark and architecture sources: [Warp performance benchmarks](https://docs.warp.dev/terminal/comparisons/performance/), [Terminfo.dev](https://terminfo.dev/), [Ghostty architecture notes](https://github.com/ghostty-org/ghostty/blob/main/README.md), and [Tern benchmark study](https://web.stanford.edu/~kaicui/projects/tern/).
