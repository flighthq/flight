//! flight-compiler: target-native

use crate::types::VoxelGrid;

pub fn invalidate_voxel_grid(voxel_grid: &mut VoxelGrid) {
    voxel_grid.version = voxel_grid.version.wrapping_add(1);
}

/// Returns the built-in voxel grid texture source kind, `VoxelGridTextureSourceKind`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn voxel_grid_texture_source_kind() -> &'static str {
    return crate::types::VOXEL_GRID_TEXTURE_SOURCE_KIND;
}
