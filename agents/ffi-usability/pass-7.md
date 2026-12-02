# FFI usability: pass 7 — a faster loop and what openfl-flight needs (2026-12-02)

Adds to passes [2](pass-2.md) through [6](pass-6.md). Their scope and process stand. Where this file disagrees with an earlier pass, this file wins.

## Where things are

Measured on base `34487b4de`. The census residual is 1,307 rows, down from 3,005: unreachable carrier 341, unscanned crate 306, constant value 172, no Rust implementation 149, generic 84, the rest named policy skips. The service crates, `native`, SDL services, the strict-C GL program and derived Haxe host externs have landed.

Two things now limit progress. Builders spend most of their time waiting on builds, and the downstream consumer still lacks three things no amount of census work has reached.

## Part 1 — a faster loop

`flight-ffi/build.rs` is about 16,000 lines and writes one 120,000-line Rust file. Every question a builder asks — did this row leave the census, is this function reachable, what does the header say — costs a full compile and link, once per feature set, in each builder's own target directory.

1. **The generator becomes a library with a command-line entry.** Move the scanning and emission out of `build.rs` into a library the build script calls. Add a binary over the same library that writes the header, the census, the residual and the reachability lists for a named feature set, or for all of them in one run, without compiling any generated code. Generated output must stay byte-identical; the existing baselines are the check. One builder owns this, and owns `build.rs` until it lands; the others do crate-side work meanwhile.
2. **Census and reachability tests read from the generator library,** not from the build output of a compiled `flight-ffi`, so they run without building the generated code.
3. **Builders check, integration builds.** A builder's routine check for surface work is the generator run plus `cargo check -p flight-ffi` for the feature it touched. Full builds, strict-C programs and sanitizer runs happen once per landing batch at integration, as pass 5 already says.
4. **Development build settings.** Add a workspace profile that turns debug info off for `flight-ffi` and its generated code in dev and test builds, and use a faster linker where one is installed. Record the before and after times in status.
5. **Plan before compiling.** Use the reachability data to rank missing carriers by how many functions each one blocks. Write the producers for a whole ranked group, then generate, check and land once.

Not in this pass: splitting the generated file by crate, and a compiler cache shared across builders. Note in status whether either still looks worth doing after item 1.

## Part 2 — what openfl-flight needs

The downstream port routes display-list events, pointer input and focus through the SDK. Checked on the base:

1. **Signals through the C ABI.** `connectSignal`, `emitSignal`, `disconnectSignal` and the rest of the `signals` root lane are skipped as generic. Provide connect, disconnect, emit and slot queries from C for every signal the SDK exposes, using the existing callback contract: declared instantiations per payload type, or one erased form with a typed payload accessor — whichever keeps a signal's emit cell shared with its owner, as the ref-connect wrappers already require. A C test connects to a node signal, emits, observes the callback, disconnects.
2. **Focus mutation through the C ABI.** `set_focused_node`, `clear_focus`, `focus_next_node`, `focus_previous_node` and `focus_node_in_direction` exist in Rust and have no C counterpart; nothing in C produces a `FocusManager`. Add the producer and the functions. A C test sets, moves and clears focus and reads it back.
3. **The SDL host is a complete host from C.** In Rust `flight-host-sdl` supplies wgpu, input ingress, lifecycle, the app loop and the window capabilities; the C section exposes only create, destroy, pump, GL make-current, present and read-back. Lower the rest: the wgpu device, capability and surface carriers, input ingress and source, lifecycle, the app-loop capability and blocking run, and the window capabilities. With this, `native` alone opens a window on either renderer and receives input. A strict-C program renders through wgpu on the SDL host and receives one injected pointer event.
4. **Order the census by use.** When the downstream gap list arrives it sets the order of the remaining census work. Until then, signals, interaction and focus rows come first.

## Part 3 — distribution

The owner has decided: crates.io for Rust users, npm for TypeScript, release archives for C and Haxe. `flight-ffi` stays off crates.io; all `flight-host-*` crates are publishable.

1. **A release archive for the C library.** A CI job that builds `flight-ffi` with `native` and `host-winit`, and packages the static and shared libraries, the header, a `pkg-config` file and the licence into one archive per platform. Linux x86-64 first; it must link and run `headless_render.c` from the unpacked archive with no Rust toolchain. Do not attach it to a release or publish anything yet; the job runs and uploads a workflow artifact.
2. **Other platforms.** Attempt macOS and Windows builds of the same job and report in status what fails. Fixing those is later work.

## Order

Part 1 item 1 and Part 2 start together, on different builders. Part 1 items 2 to 5 follow item 1. Part 3 is behind both. Remaining census work continues beside them under the batch rules of pass 6.

## Acceptance

- The generator binary produces the census and reachability lists for every feature set without compiling generated code, and the generated output is unchanged.
- Signals and focus are driven from C by a test; the SDL host renders on wgpu and delivers input from C.
- The Linux archive links and runs a C program with no Rust installed.
- Status records build times before and after Part 1.

## Defaults

Decide by the rules above and the design record, note the decision in status, and continue. Do not route questions to the principal.
