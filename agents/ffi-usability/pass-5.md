# FFI usability: pass 5 — keep it flowing (2026-11-23)

Adds to passes [2](pass-2.md), [3](pass-3.md) and [4](pass-4.md). Their scope stands. Where this file and an earlier pass disagree on process or review weight, this file wins.

## What the owner has said

Work flows in one direction. Code is written and committed: merge it. There are improvements to make: commit those and merge those. Keep it moving.

The builders share one host machine. They saturate it if everyone compiles the world at once, and they stall if everyone waits on one broad check or on one large candidate.

## Process

1. **Land first, improve after.** A candidate that builds, passes the narrow checks below and does what it says is merged. Defects found afterwards are ordinary follow-up commits. Nothing is held back to be perfected, and nothing is held to land together with something else.
2. **Builders run narrow checks only.** Format, plus the tests of the crates and packages the change touches (`cargo test -p <crate>`, `npm run test --workspace=packages/<name>`), plus the one gate the change obviously affects. No workspace builds, feature matrices, mutation runs, baseline regeneration or evidence archives as routine.
3. **Integration runs the broad gate once per landing.** CI is the full check. A failure there comes back as a fix commit, not a new review cycle.
4. **Review is one read of the diff against the acceptance list,** by whoever is free. It does not block the author from starting the next piece. One round; remaining findings become follow-up commits after landing.
5. **Heavier review is reserved** for code that hands pointers, lifetimes or thread ownership across the C boundary: handle registries, borrowed carriers, pass brackets, host teardown. There, an independent reviewer and targeted adversarial tests are still expected — once, not per rebase and not per repair.
6. **No builder waits.** Nobody is parked as a reserved reviewer or behind another builder's candidate. A builder with nothing assigned takes the next backlog item below.
7. **Candidates stay small.** One crate or one feature per landing. Split a large candidate along whatever line lets part of it land today.
8. **Rebases are mechanical.** Resolve conflicts, run the conflict-local check, continue. Baselines change only when the measured surface changed on purpose.
9. **One heavyweight job on the machine at a time,** sequenced by the foreman, as the owner already directed. Everything else stays at two workers and a reused target directory.
10. **Generated baselines and `crates/flight-ffi/build.rs` are shared files.** One builder at a time owns changes to the generator; others land crate-side changes and let the owner regenerate.

## CI

CI on every push runs `cargo test --workspace` (stopping at the first failing crate), `cargo package --workspace`, `npm ci`, the unit tests, and `npm run check` with the packaging gates including `export-lanes:check`. Four things broke it this week; each is a one-line habit:

- A new path dependency between workspace crates carries a `version`.
- A change to `flight-ffi`'s `SCAN_CRATES` changes `flight-bindgen`'s list in the same commit.
- A change to a package's `index.ts` lane changes its `exports.yml` in the same commit.
- A guard test that pins another task's leftovers is deleted when that task finishes.

## Backlog

In rough priority order. Items are chosen so builders rarely touch the same files; take the first unowned one.

1. **A window through the C ABI on wgpu.** Expose `flight-host-winit` (or `flight-host-sdl`'s wgpu path, whichever is nearer) as a `flight-ffi` host feature on the same terms as `host-headless`: host handle, lent device and surface carriers, the app loop, input ingress, present. Does not wait for GL. Downstream needs this before anything can appear on screen.
2. **Haxe externs for host feature sections.** `flight-bindgen` scans the SDK crates only; the functions in a host section (`flight_create_headless_host` and its neighbours) get no externs. Generate them, per feature, in the same style as the rest.
3. **GL through the C ABI** — continues with its current owner. Land it in pieces: scan and tokens, then registration and presets, then the strict-C program.
4. **FFI features for the landed service crates** — `flight-host-image-codecs`, `flight-host-audio-codecs`, `flight-host-text`, `flight-host-net` — and the aggregate `native` feature (pass 3). One crate per landing.
5. **SDL services repair** from the blocked review, then land.
6. **HTTP send, the remaining carrier work and the Haxe JS extern repair** — continue with their current owner, landing each separately.
7. **The surface census residual.** The census now sees the TypeScript root lane and found several hundred public values with no generated counterpart. This is the completeness queue. Divide it by crate group, one builder per group, crate-side changes only (rule 10); each group lands on its own.
8. **The reference program through the C ABI** on wgpu, then on GL when item 3 has landed.

## Acceptance

Unchanged from the earlier passes for each piece of scope. What changes is when it is checked: at landing by the narrow checks and one review, then by CI, then by follow-up commits.

## Defaults

Decide by the rules above and the design record, note the decision in status, and continue. Do not route questions to the principal.
