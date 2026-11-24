//! flight-compiler: target-native

//! Requirement-key namespace for the tilemap format family (TS `tilemapFormatRequirements.ts`).

pub const TILEMAP_REQUIREMENT_KEY_NAMESPACE: &str = "tilemap";

/// Returns the `TILEMAP_REQUIREMENT_KEY_NAMESPACE` value, the requirement-key namespace of the tilemap
/// format family.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn tilemap_requirement_key_namespace() -> &'static str {
    return TILEMAP_REQUIREMENT_KEY_NAMESPACE;
}
