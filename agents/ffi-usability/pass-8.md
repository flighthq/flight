# FFI usability: pass 8 — good code lands without bookkeeping (2026-12-03)

Adds to passes [2](pass-2.md) through [7](pass-7.md). Where this file disagrees with an earlier pass, this file wins. It replaces pass 6 process rule 4 and narrows rule 3, and it corrects the premise of pass 7 Part 1.

## What the owner has said

Writing new good code should not require a bookkeeping update to pass CI.

## Where things are

Measured on base `eda432c86`.

- The committed baselines under `crates/flight-ffi/tests/` (census residual, reachability, skip census, opaque handles, dual-produced types, pinned counts, with their per-feature files and deltas) are compared for equality with what the generator derives. Every surface change turns those tests red, including one that only exposes more. Each landing batch therefore waits on one builder to regenerate them.
- Regeneration is slow because the generator is slow, not the compile. Builder's timings: a default `flight-ffi` build is 352 s, of which the generator run is 321 s and compiling the generated library 28 s; `host-sdl` 564 s with 444 s of generation; `native` 561 s with 398 s. The extracted command-line generator takes the same 320 s for one feature set and 4,012 s for all eleven. Pass 7 Part 1 assumed the compile was the cost. It is not.
- The generator extraction is committed in one builder's clone with byte-identical output and is not on the base. Another builder is blocked waiting for it.

## Part 1 — the checks become a ratchet

1. **An improvement never fails a test.** Each baseline test fails only on a regression: a residual, skip or unreachable row the committed file does not list; a generated function, handle or reachable function the committed file lists that is gone; a pinned count that moved the wrong way. A row that leaves the residual, a function that becomes reachable and a new function all pass with the committed files untouched. Delete the tests that assert the committed file equals the derived output.
2. **New code that adds a gap still fails.** A new public value with no generated counterpart and no by-design reason is a new residual row, which is a regression under item 1. That is the one case where the author acts: generate it or give the reason.
3. **Nobody owns the baselines.** Pass 6 rule 4 is withdrawn. No builder regenerates baselines as a step in landing, and no landing waits for a baseline commit.
4. **Tightening is periodic.** Integration regenerates the committed files when a pass closes, or about once a day while surface work is landing, as one `chore` commit. This only lowers the ceiling; it is never a precondition for anything.
5. **The same rule for every pinned number** in `flight-ffi`, `flight-bindgen` and the lint crate: a count is a bound in the direction that matters, not an exact value.
6. Pass 6 rule 3 stands for real failures: a red test is fixed in the next landing. After item 1 a red baseline test means a regression, so it is a real failure.

Do this first. It is test code only and unblocks every landing behind it.

## Part 2 — land the extraction, then make the generator fast

1. **Land the generator extraction now,** as it is, with its byte-parity proof. Hand it to integration directly; the builder waiting on it takes it from the base.
2. **Profile the generator** on the default set and record in status where the 320 s goes. Scanning source and writing text should take seconds; expect repeated parsing of the same crates, repeated whole-surface passes per function or per carrier, or reachability recomputed from scratch per query.
3. **Fix the hot spots,** output byte-identical throughout. Target: a default run under 30 s and all feature sets under 5 minutes, sharing the scan across sets in one run. If the target is out of reach, state in status what stands in the way.
4. Pass 7 Part 1 items 2 to 5 stand, behind items 1 to 3 here.

One builder owns Part 2. Surface work continues beside it; with Part 1 landed it no longer needs baseline commits.

## Order

Part 1, then everything else in parallel: Part 2, the staged signal stack, and the rest of pass 7 (release archive, census by use, the reference program through C).

## Acceptance

- A commit that only exposes more of the SDK through C passes `cargo test -p flight-ffi -p flight-bindgen` with no baseline or pin file in its diff.
- A commit that removes a generated function, or adds a public value with no counterpart and no reason, fails.
- No agent's status lists baseline regeneration as a step between a patch and its landing.
- The extraction is on the base; status records generator time before and after.

## Defaults

Decide by the rules above and the design record, note the decision in status, and continue. Do not route questions to the principal.
