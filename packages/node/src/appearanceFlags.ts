import { AppearanceFlags } from './contract.node-types.ts';

// Appearance flags are bit masks: these combine and test them with the signed 32-bit TypeScript
// bitwise operators, as the Rust `i32` flags do.

/**
 * Returns `flags` with every bit of `mask` set.
 */
export function addAppearanceFlags(flags: AppearanceFlags, mask: AppearanceFlags): AppearanceFlags {
  return flags | mask;
}

/**
 * Returns true if any bit of `mask` is set in `flags`.
 */
export function anyAppearanceFlags(flags: AppearanceFlags, mask: AppearanceFlags): boolean {
  return (flags & mask) !== 0;
}

/**
 * Returns the empty flag set.
 */
export function clearAppearanceFlags(): AppearanceFlags {
  return AppearanceFlags.None;
}

/**
 * Returns true if every bit of `mask` is set in `flags`.
 */
export function hasAppearanceFlags(flags: AppearanceFlags, mask: AppearanceFlags): boolean {
  return (flags & mask) === mask;
}

/**
 * Returns `flags` with every bit of `mask` cleared.
 */
export function removeAppearanceFlags(flags: AppearanceFlags, mask: AppearanceFlags): AppearanceFlags {
  return flags & ~mask;
}
