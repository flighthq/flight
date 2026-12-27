# C# and Go bindings

**Approved work, 2026-12-27.** The binding generator gains two more outputs, C# and Go, generated from the same description of the C surface that produces the Haxe bindings. A second and third consumer are the proof that the C surface is language-neutral: C# stresses struct layout, callbacks and a foreign application owning the loop; Go stresses call cost, callbacks through handles and thread ownership.

Rust is the API and the C surface is its lowering. A binding is generated from that lowering and its description, never from Rust source directly and never from a list of names.

## What is in scope

1. **A language-neutral binding model.** Today the classification of the C surface lives inside the Haxe generator: which parameter is a typed handle, a borrowed or owned string, a pointer-and-length slice, an optional-field quartet, an enum, a callback with its context and release, an owned return and the function that frees it, a record list. Lift that into one model every target reads. A third target must not re-derive it, and the Haxe output must not change when it moves (byte-identical generated Haxe is the proof).
2. **`--target csharp`** and **`--target go`** on `flight-bindgen`, each producing two layers:
   - **Raw layer:** every function, struct, enum and callback type of the C surface, whole, with every host section behind the same guards the header uses.
   - **Typed layer:** what a person calls. One distinct type per Flight handle type, enums as enums, strings and slices as the language's own, owned returns freed by the layer, optional fields as the language's optional, callbacks as the language's function values with their context kept alive and released exactly once, sentinel results kept as sentinels (no exceptions or panics for expected failures).
3. **Scenario proofs** in each language, run against the built library (below).
4. **Release validation jobs** for both. A binding is something built on the library, so it belongs in the third tier beside Haxe, never in CI.

## What is not in scope

- A class-style or otherwise idiomatic facade beyond the typed layer. Facades are per language and designed by hand for quality; that is separate work the owner will ask for.
- Packaging and publishing (a NuGet package, a Go module in its own repository). Output is generated on demand into a directory, as Haxe's is. Namespace and module path are generator options, defaulting to `Flight` and a placeholder module path.
- A Go variant that avoids cgo.
- Changes to Flight's API made for one language's convenience. When a shape of the C surface cannot be bound cleanly, that is a finding about the surface or its description: report it in status, fix it there for every language, and do not special-case it in a target.

## Rules for both targets

- **By structure, not by name.** Every decision a target makes comes from the model. No list of function names, no prefix matching, in either target.
- **The raw layer is complete or the build says what is missing.** The check is the one Haxe has: every symbol in the header is bound on the target or named with the reason, and the count of unbound symbols may only go down.
- **Batch calls are first class.** The flat command buffers, bulk pixel and vertex writes and list results cross without a per-element call and without copying where the language can lend memory for the call's duration. This is what makes Go usable, and it is cheap to get right in the model once.
- **Struct layout comes from the generated offsets,** not from re-deriving C layout rules in the target.
- **No hidden threads, no hidden global state** in generated code. Loading the library is an explicit call or the language's standard static link, stated in the output's readme.

## C#

- Current long-term-support .NET. No reflection-based marshalling: source-generated or function-pointer calls only, so the output works ahead-of-time compiled and trimmed. Structs that cross are blittable with explicit layout.
- Handles are small value types, one per Flight handle type, not interchangeable with each other or with a bare pointer. Ownership follows the C surface: a type whose C functions include a free or destroy gets the standard disposal pattern in the typed layer; a borrowed handle does not.
- Callbacks are static unmanaged entry points with the delegate held through a handle the layer frees when the C side releases the context.
- Names follow .NET conventions, derived mechanically from the C names.

## Go

- cgo. The first task is a measurement: generate the raw layer for the whole surface (about 29,000 functions today) and report compile time, binary size and `go vet` time. If one package is impractical, split by the header's sections, mechanically, and report the numbers for the split. Decide from the measurement, and record it in status.
- Handles are distinct named types. No Go pointer is ever stored on the C side: callback contexts go through the runtime's handle table, and the layer deletes the handle when the C side releases the context.
- Thread ownership is explicit: the readme says which calls must stay on the thread that created the window or context, and the scenarios lock the OS thread themselves. The binding never locks a thread on the caller's behalf.
- Slices lend their memory for the duration of a call and are never retained by the C side unless the C function's description says it copies.
- Names follow Go conventions, derived mechanically.

## Scenarios

The same scenarios that accepted the C surface and Haxe, in each language, against the built library:

1. **Scene graph:** create container, sprite, shape, bitmap and text nodes; add, reorder, remove; set and read transform, alpha, visibility, blend mode and name; free everything.
2. **Headless render:** render that scene offscreen and compare read-back pixels with the C consumer's result for the same scene.
3. **Events:** connect a listener from the language to a node signal, dispatch synthetic pointer input, observe the callback, disconnect, and confirm the context was released exactly once.
4. **Data round trips:** a 16-number matrix, a string in and an owned string out, a pixel buffer written in bulk and read back, an optional field set, read and cleared.
5. **Expected failure:** a call that returns its sentinel, observed as the sentinel.
6. **Window and loop:** open a window with a native host, pump a fixed number of frames from the language's own loop on its own thread, close. Under a virtual display locally; optional in hosted runs. For C# this is the foreign-application case the event loop seams were designed for; say in status whether anything about those seams made it awkward.
7. **Call cost, reported not gated:** time for one million calls of a trivial getter, and for setting a transform on ten thousand nodes per frame both one call at a time and through the batch path.

## Verification

- Generated Haxe is byte-identical before and after the model is lifted.
- Each target: the whole raw layer compiles; the typed layer compiles; scenarios 1 to 5 pass; 6 passes locally; 7 is in status.
- Release validation gains one job per language that generates, compiles and runs scenarios 1 to 5 on Linux. Its wall time is in status before it is added; if either exceeds fifteen minutes, say so and propose what to trim.
- Toolchains (a .NET SDK, Go) are installed for build and test only.

## Order

1. Lift the model, with Haxe unchanged. One builder.
2. C# and Go in parallel, one builder each, raw layer first, then the typed layer, then scenarios.
3. Release validation jobs.

Findings about the C surface that either language exposes are the most valuable output of this work. Keep a running list in status: what, which language found it, and whether it was fixed in the surface or its description.
