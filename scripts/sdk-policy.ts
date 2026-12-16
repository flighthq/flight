// Centralized inclusion/exclusion policy for the @flighthq/sdk barrel.
//
// Rule: every @flighthq/* workspace package is app-facing and must appear in the barrel,
// EXCEPT for the categories listed below.
//
// Consumed by:
//   - scripts/packages.ts (barrel sync check in packages:check)
//   - packages/sdk/src/completeness.test.ts (local completeness guard)

/**
 * Returns true for packages that must NOT appear in the @flighthq/sdk barrel.
 *
 * Excluded categories:
 *   - @flighthq/sdk itself (cannot re-export itself)
 *   - @flighthq/host-* adapter packages (not app-facing; installed in the host process)
 *   - @flighthq/tool-* harness/CI tooling packages (not app-facing; consumed by a build/test
 *     harness, may depend on Node/Playwright, never in a browser bundle — the dev/CI sibling
 *     of host-*: opt-in tooling primitives that a harness composes)
 *   - @flighthq/vite-plugin-* bundler plugins (not app-facing; they RUN in the build, configured
 *     from vite.config.ts, and depend on Node — the bundler-side sibling of tool-*)
 *   - @flighthq/*-rs Rust wasm drop-ins (not TS API packages; mixable leaf crates)
 *   - @flighthq/*-wasm wasm bridge packages (not app-facing; consumed via their TS counterpart)
 *   - @flighthq/oop, the generated class layer: a second barrel over the SDK that nothing imports
 */
export function isSdkBarrelExcludedPackage(name: string): boolean {
  return (
    name === '@flighthq/sdk' ||
    // The class layer is a second barrel over the whole SDK, never part of the first.
    name === '@flighthq/oop' ||
    name.startsWith('@flighthq/host-') ||
    name.startsWith('@flighthq/tool-') ||
    name.startsWith('@flighthq/vite-plugin-') ||
    name.endsWith('-rs') ||
    name.endsWith('-wasm')
  );
}
