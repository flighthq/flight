//! flight-compiler: target-native

use flight_entity::allocate_entity;

use crate::types::VoxelGrid;

/// Allocates an empty voxel grid with the default pixel format.
// flight-lint: allow(conform-extra) native callers allocate the voxel grid that TypeScript supplies as an object
pub fn create_voxel_grid() -> VoxelGrid {
    return allocate_entity();
}

pub fn invalidate_voxel_grid(voxel_grid: &mut VoxelGrid) {
    voxel_grid.version = voxel_grid.version.wrapping_add(1);
}

/// Returns the built-in voxel grid texture source kind, `VoxelGridTextureSourceKind`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn voxel_grid_texture_source_kind() -> &'static str {
    return crate::types::VOXEL_GRID_TEXTURE_SOURCE_KIND;
}
