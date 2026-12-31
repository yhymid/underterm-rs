# Architecture Research: Wayland Backend, Event Loop, PTY Scheduling, and Text Rendering

> Research snapshot: 2026-12-31. This document records engineering recommendations for the Rust rewrite. It is a decision proposal, not a claim that the proposed components have already been implemented or benchmarked in this repository.

## Executive summary

The next milestone should be a **real, minimal Wayland terminal window with a working PTY**, not GPU rendering, video, or broad graphics-protocol support.

Recommended direction:

1. Use the Rust Wayland client ecosystem rather than writing protocol serialization or socket handling.
2. Evaluate `calloop-wayland-source` as the event-loop bridge. Its current 0.4.2 release is compatible with the workspace's declared Rust 1.85 MSRV; verify the exact dependency graph and lockfile before adoption.
3. Keep the Wayland connection, terminal model, and window state owned by one event-loop thread.
4. Keep potentially blocking PTY reads/writes and child waiting off the UI/event-loop thread. Communicate through bounded queues and explicit wakeups.
5. Start with `wl_shm` and a small buffer pool. Do not introduce DMA-BUF/GPU rendering until the CPU path is correct and measured.
6. Treat buffer release, frame callbacks, and presentation feedback as three distinct signals.
7. Keep terminal-cell layout authoritative in `underterm-core`. Use a shaping/rasterization library as a glyph provider, not as a paragraph layout engine that can silently reflow terminal rows.

## 1. Wayland client stack

### 1.1 Protocol client

The current Rust ecosystem provides a low-level client API in `wayland-client`:

- `Connection` owns the connection to the compositor.
- `EventQueue<State>` collects and dispatches protocol events.
- generated proxy types represent protocol objects.
- `Dispatch` implementations handle events for each object.
- `wayland-protocols` provides bindings for standard protocol extensions.

The low-level API is a good fit when strict control over dependencies and lifecycle is important. It also means the project must implement more protocol plumbing itself: registry discovery, global binding, window lifecycle, keyboard handling, output tracking, and data devices.

Sources:
- https://docs.rs/wayland-client/latest/wayland_client/
- https://docs.rs/wayland-client/latest/wayland_client/struct.Connection.html
- https://docs.rs/wayland-protocols/latest/wayland_protocols/

### 1.2 Toolkit alternative

Smithay Client Toolkit (SCT) provides higher-level utilities for common client tasks, including global discovery, compositor integration, xdg-shell windows, keyboard handling, output/DPI support, SHM, and data devices. Its current documentation describes SCT 0.21.1 and a Rust Wayland stack based on `wayland-client` 0.31.x. SCT can reduce protocol boilerplate and the chance of getting lifecycle details wrong.

Trade-off:
- **Low-level client:** smaller conceptual surface and direct control, but more code to maintain and test.
- **SCT:** faster route to a robust window/input MVP, but more dependencies and abstractions.

Recommendation: prototype both only if dependency weight or API fit is unclear. For the first working Wayland backend, prefer SCT if its feature set and dependency graph remain acceptable. Disable unused default features where practical, inspect `cargo tree -e features`, and do not accept a dependency merely because it is convenient. If SCT introduces unwanted native build requirements or feature weight, fall back to low-level `wayland-client` plus `wayland-protocols`.

Sources:
- https://docs.rs/crate/smithay-client-toolkit/latest
- https://docs.rs/crate/smithay-client-toolkit/latest/features
- https://docs.rs/crate/calloop-wayland-source/latest

### 1.3 Event-loop integration

A particularly relevant finding is that `wayland-client` deliberately separates protocol handling from a particular event loop. The standalone `calloop-wayland-source` crate adapts a Wayland `EventQueue` to calloop. Its documented example creates a connection and queue, inserts a `WaylandSource` into calloop, and lets the loop dispatch protocol events.

The current `calloop-wayland-source` 0.4.2 package metadata reports:
- `calloop` 0.14;
- `wayland-client` 0.31;
- `wayland-backend` 0.3;
- Rust 1.85 minimum.

That matches the repository's declared Rust 1.85 MSRV, but compatibility must still be confirmed by resolving and building the exact workspace lockfile.

Recommendation: use **one calloop event loop** as the first integration point for Wayland events, timers, redraw scheduling, and wakeups from PTY worker threads. Avoid introducing Tokio solely to wait for a PTY if a small blocking worker plus calloop wakeup is sufficient.

Sources:
- https://docs.rs/calloop-wayland-source/latest/calloop_wayland_source/
- https://crates.io/crates/calloop-wayland-source
- https://docs.rs/wayland-client/latest/wayland_client/struct.EventQueue.html

## 2. PTY integration and thread ownership

### 2.1 Do not block the UI thread

The current `portable-pty` API exposes a cloned reader implementing `Read + Send` and a writer implementing `Write + Send`. That is a useful portable abstraction, but it does not by itself provide a readiness source that can be safely polled by the Wayland event loop.

A blocking read on the event-loop thread can freeze:
- keyboard and pointer input;
- compositor configure handling;
- frame callbacks and buffer release;
- redraw scheduling;
- window close handling.

Recommendation for the first robust MVP:

- The event-loop thread owns Wayland proxies, window state, terminal state, parser, and renderer.
- A PTY reader worker blocks on the PTY reader and sends byte chunks to the event loop.
- A PTY writer worker receives encoded user-input chunks and writes them to the PTY.
- A child supervisor waits for process exit and reports the exit status.
- Use bounded channels, not unbounded queues.
- Wake the event loop when new PTY output, child-exit state, or worker errors arrive.

This architecture keeps the UI responsive without requiring raw PTY file-descriptor ownership to leak through the portable abstraction.

### 2.2 Backpressure policy

A bounded channel is not sufficient unless the full policy is defined.

For PTY output:
1. Set a maximum chunk size and a bounded queue capacity.
2. If the event loop falls behind, the reader worker must stop reading when the queue is full; this lets kernel PTY buffering and terminal flow control provide natural backpressure.
3. Never silently discard terminal output bytes.
4. Process a bounded amount of queued output per event-loop iteration, then return to input and Wayland dispatch. This prevents a large `cat` output from starving keyboard events.
5. Record queue high-water marks and time spent saturated.

For PTY input:
1. Preserve byte order.
2. Bound queued input.
3. Handle partial writes and interrupted writes.
4. Treat a closed PTY or broken pipe as a session state transition, not an infinite retry.
5. Avoid blocking the UI while draining a large paste.

The queue capacity must be chosen from measurements and documented in bytes, not just message count. A queue of 64 messages has no meaningful memory bound unless each message's maximum size is also fixed.

### 2.3 Child lifecycle

A PTY session is not complete when the shell starts. Define explicit states such as Starting, Running, Terminating, Exited, and Failed. The supervisor must observe process exit and reap the child. Window closure must trigger a documented shutdown policy and must not detach a live child accidentally.

Required tests:
- child exits immediately;
- child exits with status zero and nonzero;
- child receives SIGHUP/SIGTERM;
- child ignores termination;
- escalation timeout followed by SIGKILL;
- large continuous output while typing;
- closed reader/writer and partial initialization failure;
- resize propagation and SIGWINCH;
- dropping the session does not leave a zombie or orphaned worker.

Sources:
- https://docs.rs/portable-pty/latest/portable_pty/trait.MasterPty.html
- https://docs.rs/crossbeam-channel/latest/crossbeam_channel/fn.bounded.html
- https://docs.rs/calloop/latest/calloop/

## 3. Wayland surface and buffer lifecycle

### 3.1 Minimal required protocol path

The first window should require only:
- `wl_display` / registry discovery;
- `wl_compositor`;
- `wl_shm`;
- `xdg_wm_base`;
- `wl_surface`;
- `xdg_surface`;
- `xdg_toplevel`;
- `wl_seat`, `wl_keyboard`, and `wl_pointer` for input.

Optional protocols must be discovered and bound only when advertised. The application must degrade gracefully when optional globals are absent.

### 3.2 Configure, acknowledge, render, commit

The xdg-shell configure handshake is not merely a resize notification. A client must acknowledge the configure serial before the surface commit that responds to that configure. If multiple configure events arrive before the client responds, acknowledging the latest one is sufficient.

Implementation rule:
1. Collect pending toplevel state and dimensions.
2. Wait for the associated xdg_surface configure serial.
3. Apply the staged logical size and state.
4. Allocate or select a correctly sized buffer.
5. Acknowledge the configure serial before the responding commit.
6. Attach, damage, and commit the surface.

Do not commit a new-size buffer against stale logical dimensions. Keep configure staging separate from the actual committed window size.

Source: https://wayland.app/protocols/xdg-shell

### 3.3 Buffer release is not a frame callback

These events have different meanings:

- **`wl_buffer.release`:** the compositor no longer needs the submitted buffer; the client may reuse its backing storage.
- **`wl_callback.done` (frame callback):** pacing signal indicating the compositor is ready for another frame opportunity.
- **presentation-time feedback:** reports whether a particular committed update was actually presented and, if so, its presentation timestamp.

A buffer can be released before a frame callback. Therefore, a buffer pool must not assume that the frame callback is the buffer-reuse signal. Conversely, a frame callback does not prove that the exact update was displayed at a particular timestamp.

Recommendation:
- Keep buffer ownership state keyed by the actual `wl_buffer` object.
- Mark a buffer reusable only on its release event.
- Track frame-pacing state separately.
- Use presentation feedback for latency/benchmark instrumentation when supported.
- Handle discarded presentation feedback and destroyed surfaces.

Sources:
- https://wayland.freedesktop.org/docs/html/apa.html
- https://wayland.app/protocols/presentation-time

### 3.4 SHM and memory safety

The initial backend should use `wl_shm` with ARGB8888 or XRGB8888 when advertised. The compositor maps the shared-memory file descriptor; the client must keep the backing storage valid for the lifetime of buffers that reference it.

The repository currently forbids unsafe code. Do not remove that rule just to call `mmap` directly. Evaluate a safe mapping abstraction such as `memmap2` or the mapping facilities provided by the selected toolkit, and document the backing-file invariants. In particular:
- do not truncate or resize a mapped pool while buffers refer to it;
- validate width, height, stride, offset, and total byte size with checked arithmetic;
- ensure the pool size fits protocol integer limits;
- do not mutate a buffer while it is in flight;
- do not free the mapping until all associated buffers are destroyed/released.

The first version should use a small bounded pool (two buffers is a reasonable starting experiment, not a universal optimum). Increase it only if compositor behavior and measurements show a benefit.

Source: https://wayland.freedesktop.org/docs/html/apa.html

## 4. HiDPI and fractional scaling

Integer buffer scale is not enough for modern Wayland desktops. The fractional-scale protocol sends a preferred scale as an integer numerator with denominator 120. With a scale of 1.5, for example, a 100×50 logical surface uses a 150×75 pixel buffer and a viewporter destination size of 100×50. The surface buffer scale remains 1 when using this fractional-scale path.

Implementation requirements:
- Keep logical surface dimensions separate from physical buffer dimensions.
- Represent scale as an exact rational/integer numerator over 120, not a floating-point value in protocol state.
- Use checked rounding for physical dimensions.
- Recreate or resize buffers when preferred scale changes.
- Use `wp_viewporter` when available with fractional scaling.
- Fall back to integer `wl_surface.set_buffer_scale` when the fractional protocols are unavailable.
- Test 1.0, 1.25, 1.5, 1.75, and 2.0, including monitor moves and scale changes during active output.

Sources:
- https://wayland.app/protocols/fractional-scale-v1
- https://wayland.app/protocols/viewporter

## 5. Rendering and font stack

### 5.1 Keep terminal cells authoritative

A terminal is not a conventional text editor. It has a fixed cell grid, explicit cursor motion, erase/insert operations, scroll regions, delayed autowrap, and application-controlled positioning. A paragraph-layout engine must not be allowed to introduce its own line wrapping or alter cursor-to-cell mapping.

The terminal core must remain responsible for:
- mapping input text to grapheme/cell occupancy;
- deciding cell width and continuation cells;
- cursor advancement and wrap behavior;
- clipping and row boundaries;
- mapping terminal attributes to glyph runs.

A shaping engine may shape a run within a known row/cell range, but its output must be mapped back to the terminal's cell geometry. Ligatures must not change the logical cell positions expected by terminal applications.

### 5.2 fontdue versus cosmic-text

The current renderer uses `fontdue`. It is a relatively focused rasterizer that returns glyph metrics and coverage bitmaps. It does not provide the same integrated font discovery, fallback, shaping, and layout facilities as `cosmic-text`.

`cosmic-text` provides:
- font discovery through fontdb;
- shaping through harfrust;
- optional rasterization through swash;
- persistent `FontSystem`, `Buffer`, and `SwashCache` abstractions.

Recommendation: do not replace `fontdue` based on feature count alone. Build a benchmark and correctness spike comparing:
- ASCII monospace;
- bold/italic faces;
- CJK fallback;
- combining marks;
- emoji presentation and ZWJ sequences;
- missing glyph behavior;
- cold start and warm cache;
- allocations per frame;
- cache memory;
- rasterization throughput.

A likely direction is a persistent font system and glyph cache with terminal-controlled cell placement. If cosmic-text's paragraph layout interferes with terminal geometry, use its font/shaping/rasterization components selectively or evaluate a lower-level shaping path.

Sources:
- https://docs.rs/fontdue/latest/fontdue/
- https://docs.rs/cosmic-text/latest/cosmic_text/
- https://docs.rs/crate/cosmic-text/latest

## 6. Unicode model: code points, graphemes, and cells

These are three different concepts and must not be conflated:

- A Unicode scalar value is a code point.
- An extended grapheme cluster is a user-perceived text unit under UAX #29.
- A terminal cell is a position in the terminal's grid.

One grapheme may contain multiple scalar values. Its rendered glyph may occupy one or two terminal cells according to the terminal's width policy. East Asian Width is an input to that policy, not a complete terminal specification. Emoji ZWJ sequences, variation selectors, combining marks, and ambiguous-width characters require explicit tests.

Recommendation:
- pin the Unicode data version used by each release;
- use official GraphemeBreakTest and emoji-test data;
- define a documented width policy, including ambiguous-width behavior;
- store enough cluster information to redraw a grapheme after a cell update;
- ensure overwriting either half of a wide grapheme removes the entire old grapheme;
- do not normalize program output unless a specific protocol requires it.

The Terminal Unicode Core proposal is a useful implementation reference, but it is an evolving proposal rather than a normative Unicode standard. Treat it as design input and document any adopted behavior.

Sources:
- https://www.unicode.org/reports/tr29/
- https://www.unicode.org/reports/tr11/
- https://www.unicode.org/reports/tr51/
- https://github.com/contour-terminal/terminal-unicode-core

## 7. Kitty Graphics Protocol and media sequencing

Kitty Graphics Protocol supports transmitting raster data separately from placing it on screen. An image may have multiple placements; placements can specify layering relative to text, and image content can scroll with terminal text. This means the future graphics subsystem must not be implemented as a single image pasted into the current framebuffer.

Recommended future model:
- image resource store keyed by protocol image identifiers;
- explicit transmission/decode lifecycle;
- placement objects with z-order, source crop, destination geometry, and cell/pixel anchoring;
- resource and decoded-byte budgets;
- placement cleanup on delete, reset, scrollback eviction, and terminal destruction;
- bounded chunk assembly with strict payload limits;
- decoder work off the UI thread;
- no untrusted automatic external URL fetches.

For the first terminal MVP, implement no image protocol. Stabilize text, scrolling, PTY, and the Wayland surface first.

Source: https://github.com/kovidgoyal/kitty/blob/master/docs/graphics-protocol.rst

## 8. Proposed implementation sequence

### Milestone A — dependency and API spike
- Resolve candidate versions for SCT, wayland-client, wayland-protocols, calloop, and calloop-wayland-source.
- Confirm Rust 1.85 compatibility and inspect the feature tree.
- Build the smallest example that connects, discovers globals, creates an xdg toplevel, and exits cleanly.
- Record native/system dependencies and license information.

### Milestone B — real window
- Add registry/global discovery.
- Create compositor, SHM, xdg-shell surface, and toplevel.
- Handle configure/ack/commit correctly.
- Draw a static test pattern into a real SHM buffer.
- Handle close and compositor disconnect.

### Milestone C — real input and resize
- Add keyboard/keymap and pointer.
- Add logical/physical dimensions and fractional scaling.
- Verify resize, maximize, minimize, monitor movement, and scale transitions.

### Milestone D — PTY integration
- Start a shell with a controlled environment.
- Add bounded PTY worker queues and event-loop wakeups.
- Parse output incrementally and render it.
- Encode keyboard input and write it to the PTY.
- Add child exit/reaping and graceful shutdown.

### Milestone E — terminal usability
- Cursor and cursor shapes.
- Selection and clipboard.
- Scrollback viewport and reflow.
- Common TUI compatibility.
- Robust parser limits and fuzzing.

### Milestone F — performance and graphics
- Damage-aware rendering and dirty rows.
- Font fallback/shaping benchmark.
- Presentation-time latency instrumentation.
- Kitty graphics only after a stable text terminal.
- GPU and video only after measured CPU bottlenecks justify them.

## 9. Acceptance criteria for a Wayland MVP

A milestone is not complete because a window appears once. Require all of the following:

- Starts on at least two compositors (initially Sway and KWin or Mutter).
- Reports a useful error when Wayland is unavailable or required globals are missing.
- Handles initial configure and repeated configure events without protocol errors.
- Correctly handles close and compositor disconnect.
- Does not reuse an in-flight buffer.
- Does not block input while the PTY is producing heavy output.
- Supports keyboard input, terminal resize, and shell exit.
- Uses bounded queues and bounded frame memory.
- Has tests for buffer lifecycle, configure serial handling, queue saturation, and PTY shutdown.
- Has a reproducible manual test procedure and captured logs for protocol failures.

## 10. Research references

1. wayland-client API — https://docs.rs/wayland-client/latest/wayland_client/
2. wayland-protocols — https://docs.rs/wayland-protocols/latest/wayland_protocols/
3. calloop-wayland-source — https://docs.rs/calloop-wayland-source/latest/calloop_wayland_source/
4. calloop-wayland-source crate metadata — https://crates.io/crates/calloop-wayland-source
5. Smithay Client Toolkit — https://docs.rs/crate/smithay-client-toolkit/latest
6. xdg-shell protocol — https://wayland.app/protocols/xdg-shell
7. Wayland core protocol — https://wayland.freedesktop.org/docs/html/
8. Fractional scale — https://wayland.app/protocols/fractional-scale-v1
9. Viewporter — https://wayland.app/protocols/viewporter
10. Presentation time — https://wayland.app/protocols/presentation-time
11. portable-pty — https://docs.rs/portable-pty/latest/portable_pty/
12. crossbeam-channel bounded queues — https://docs.rs/crossbeam-channel/latest/crossbeam_channel/fn.bounded.html
13. cosmic-text — https://docs.rs/cosmic-text/latest/cosmic_text/
14. fontdue — https://docs.rs/fontdue/latest/fontdue/
15. Terminal Unicode Core — https://github.com/contour-terminal/terminal-unicode-core
16. Kitty Graphics Protocol — https://github.com/kovidgoyal/kitty/blob/master/docs/graphics-protocol.rst
