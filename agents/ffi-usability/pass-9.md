# FFI usability: pass 9 — the census goes to zero (2026-12-03)

Adds to passes [2](pass-2.md) through [8](pass-8.md). Where this file disagrees with an earlier pass, this file wins. It withdraws pass 7 Part 2 item 4: no downstream consumer sets the order or the scope.

## What the owner has said

Flight is three things: a Rust SDK, a TypeScript SDK at parity with it, and an FFI layer through which a consumer binds the whole SDK natively from C, as the web is bound from JavaScript. The FFI layer is not to be left incomplete or tuned to one consumer. Haxe, HashLink and openfl-flight are users of it, not its definition.

## Where things are

Measured on base `853835339` with the default feature set: 7,258 root-lane values, 1,186 with no C counterpart.

| Cause | Rows | What it is |
| --- | --- | --- |
| unscanned crate | 306 | the four GL crates, counted in the default set though they are scanned under `host-sdl` |
| unreachable carrier | 224 | a function exists and no C call produces a value it needs |
| constant value | 172 | public constants and value namespaces with no projection |
| no Rust implementation | 149 | the value exists in TypeScript only: a parity gap, not an FFI gap |
| generic function | 84 | no declared instantiation |
| named policy skips | 218 | each needs re-examining against the pass 4 rule |
| type value, node data accessor | 33 | |

## The target

**The residual is zero in the `native` set.** Every public root-lane value is generated and reachable from C, or is listed by design because it has no meaning across a C ABI (pass 4 Part 4). There is no third state. A policy skip is not a reason: each one ends generated or by design.

## Work

Four lanes, one builder each, in parallel. Each lands in batches by crate under pass 5 and pass 8 rules.

1. **Count what is true.** The headline census is the `native` set, so GL values scanned under `host-sdl` stop appearing as unscanned. Whatever remains unscanned gets scanned or a by-design reason. Then **constants**: one generator rule that projects every public constant and value namespace; no hand-written getter each. Then type values.
2. **Carriers and generics.** Rank unreachable carriers by functions unblocked, a producer or constructor per carrier, grouped by crate. Declared instantiations for the generic functions, including GL effects registration by kind.
3. **Policy skips.** All 218, by policy name. For each policy either lower the family or move it to by design with a reason that meets the rule. Report in status the count each way per policy.
4. **Parity.** The 149 values with no Rust implementation are implemented in Rust, in their owning crates, as ordinary SDK work with tests. Largest first: `skeleton2d-formats`, `texture`, `scene2d`, `particles`. If one exists in Rust under another name or lane, fix the name or the lane.

Beside the lanes, at integration:

5. **The reference program through C** (pass 4 Part 3), on wgpu and on GL, as the standing end-to-end check.
6. **Bindings follow the surface.** Haxe native externs are generated for everything the C surface has; a generated function with no extern is a bindgen residual under the same zero target. Install HashLink and run the native Haxe checks on both HashLink and hxcpp. Run the Ubuntu container check of the archive. Both installs are approved.

## Reporting

After each landing batch integration records one line in status: native residual total and by cause. No report files.

## Acceptance

- The `native` census residual is zero, with every by-design row carrying a reason that meets the pass 4 rule.
- No value is public in TypeScript and absent in Rust.
- The reference program runs through C on wgpu and GL.
- Haxe native externs cover the generated surface and run on HashLink and hxcpp.

## Defaults

Decide by the rules above and the design record, note the decision in status, and continue. Do not route questions to the principal.
