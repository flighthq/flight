# FFI usability: pass 6 — recover, go green, finish the downstream path (2026-11-30)

Adds to passes [2](pass-2.md), [3](pass-3.md), [4](pass-4.md) and [5](pass-5.md). Their scope and pass 5's process stand. Where this file disagrees with an earlier pass, this file wins.

## Where things are

Measured on base `a189b8255`.

- The foreman was rebuilt on 2026-11-30 and its inbox was lost. Anything a builder sent only to the foreman and that is not on the base must be sent again.
- Builders still hold work that is not on the base: `builder` 16 commits, `builder2` 5, `builder4` 10.
- `cargo test --workspace` is red, so CI is red:
  - `flight-compiler`: `compile_vitest::lowers_real_haptics_shared_state_and_union_tables` — the haptics test now returns `HapticsCapabilities` from a helper and the compiler cannot resolve its owner. CI stops here.
  - `flight-ffi`: six census and baseline tests (opaque handle delta, reachability baseline, residual skip census ×2, root census residual ×2). The committed baselines were never regenerated while the surface changed under them.
- The packaging gates pass.
- Landed since pass 5: the winit window through the C ABI (pump and blocking run), headless Haxe externs, Haxe JavaScript externs from the TypeScript API, the GL scan, tokens and presets under `host-sdl`, async lowering, and several hundred single-function exposures.
- Not landed: winit Haxe externs, a strict-C GL program, FFI features for the service crates and `native`, SDL services, HTTP send callable from C, the reference program through C.
- The committed census residual still lists 3,005 rows. It is stale, so the true number is unknown; by cause it reads unreachable carrier 1,207, constant value 616, unscanned crate 354, no Rust implementation 200, async 150, generic 145, node data field accessor 90.

## Process changes

1. **Builders hand finished work to integration directly.** The foreman assigns work and reads status; it is not a relay for patches. A builder notes in status what it sent. This is what lost a week of parcels.
2. **Integration lands what arrives, in arrival order,** as pass 5 says. If a patch needs a predecessor, integration says so to the builder, not the foreman.
3. **A red test is fixed in the next landing, never carried as known.** Whoever turns a test red fixes it or the landing is followed at once by the fix. Integration runs `cargo test -p flight-compiler -p flight-bindgen -p flight-ffi` once per landing batch; that is the heavyweight job, one at a time.
4. **The baselines have one owner at a time,** named by the foreman in its status. That builder regenerates after each batch of surface changes lands. Other builders do not touch baseline files or pinned counts.
5. **Batch surface work by crate.** One commit per crate per kind of change (all the field getters of a struct, all the constants of a namespace), not one commit per function. Style fix-ups are folded in before sending.
6. **Agents install what they lack.** Integration could not build SDL3 and one builder had no Node. Install CMake, a C toolchain, Node 22 and whatever else is missing, and note it in status.

## Work

In order. Items 1 and 2 come before anything else; the rest run in parallel across the builders.

1. **Recover.** Every builder rebases, compares its unlanded commits with the base by content, and sends what is still missing to integration. Drop what the base already has.
2. **Green.** One builder fixes the compiler test — the fault is in how the compiler resolves a struct return type through a production module import, so fix the compiler or the import in the haptics source, not by deleting the test. The baseline owner regenerates the six `flight-ffi` baselines once, after item 1 has landed. From then on rule 3 applies.
3. **Haxe externs for every host section, derived.** `haxe_host.rs` lists the headless functions, types and enum values by hand. Derive them from the host section of the generated surface so that `host-winit` and `host-sdl` get externs with no second list, and the headless output stays the same. Downstream needs the winit externs to open a window.
4. **FFI features for the service crates** — `flight-host-net`, `flight-host-image-codecs`, `flight-host-audio-codecs`, `flight-host-text` — one per landing, then the aggregate `native` feature (pass 3). `flight-host-net` first: with it, HTTP send is callable from C. Each lands with a strict-C program that runs on the headless host.
5. **GL proven from C.** A strict-C program under `host-sdl` that creates the host, registers renderers by kind, renders and presents, on the same shape as `headless_render.c`. Integration must be able to build and run it (rule 6).
6. **SDL services** (pass 3): the repair from the blocked review, then land.
7. **The census, by cause.** After item 2 the residual is true again. Work it through generator rules, largest cause first, each rule landing with the rows it removes:
   - *unreachable carrier*: a producer or a D5 constructor per carrier type, grouped by crate;
   - *constant value*: one rule that projects public constants and value namespaces, not a hand-written getter each;
   - *unscanned crate*: the GL crates are scanned under `host-sdl` and the wasm packages have no C meaning — classify them so the default census stops counting them, with the reason stated;
   - *async* and *generic*: extend the landed async lowering and the declared instantiations;
   - *no Rust implementation*: list in status which of these are real gaps in Rust; implementing them is ordinary crate work.
8. **The reference program through the C ABI** on wgpu with `host-winit` or headless, then on GL after item 5.

## Acceptance

- `cargo test --workspace --exclude flight-host-sdl` passes on the base, and stays passing.
- No builder holds finished work that is not on the base.
- A Haxe program has externs for the winit host with no hand-written list in bindgen.
- Each service crate is reachable from C behind its feature; `native` builds one library and one header.
- A strict-C GL program runs at integration.
- The census residual falls by cause, and the commit count is in the tens, not the hundreds.

## Defaults

Decide by the rules above and the design record, note the decision in status, and continue. Do not route questions to the principal.
