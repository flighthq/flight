use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};

use super::*;

const MAP: &std::ffi::CStr = c"{\"type\":\"map\",\"version\":\"1.10\",\"orientation\":\"orthogonal\",\"renderorder\":\"right-down\",\"width\":2,\"height\":1,\"tilewidth\":16,\"tileheight\":16,\"infinite\":false,\"layers\":[{\"type\":\"tilelayer\",\"id\":1,\"name\":\"ground\",\"width\":2,\"height\":1,\"x\":0,\"y\":0,\"opacity\":1,\"visible\":true,\"data\":[1,2]}],\"tilesets\":[{\"firstgid\":1,\"source\":\"ground.tsj\"}]}";

// Records the first gid it was asked about and answers with an 8x12 layout and no atlas.
extern "C" fn resolve_layout(
    ctx: *mut c_void,
    tileset: *const flight_sdk::TiledTilesetRef,
) -> *mut flight_sdk::TiledTilesetLayout {
    let first_gid = unsafe { &*(ctx.cast::<AtomicI32>()) };
    first_gid.store(
        unsafe { flight_get_tiled_tileset_ref_first_gid(tileset) },
        Ordering::SeqCst,
    );
    return unsafe { flight_create_tiled_tileset_layout(8.0, 12.0, std::ptr::null()) };
}

extern "C" fn refuse(
    _ctx: *mut c_void,
    _tileset: *const flight_sdk::TiledTilesetRef,
) -> *mut flight_sdk::TiledTilesetLayout {
    return std::ptr::null_mut();
}

#[test]
fn c_resolver_layouts_build_tilemap_layers() {
    let map =
        unsafe { flight_parse_tiled_tmj(MAP.as_ptr(), std::ptr::null(), std::ptr::null_mut()) };
    assert!(!map.is_null());
    let first_gid = AtomicI32::new(0);
    let ctx = std::ptr::from_ref(&first_gid).cast_mut().cast::<c_void>();

    let layers = unsafe {
        flight_build_tilemap_layers_from_tiled(
            map,
            0,
            Some(resolve_layout),
            ctx,
            std::ptr::null_mut(),
        )
    };
    assert!(!layers.is_null());
    assert_eq!(first_gid.load(Ordering::SeqCst), 1);
    assert_eq!(
        unsafe { flight_build_tilemap_layers_from_tiled_result_len(layers) },
        1
    );
    let layer = unsafe { &*flight_build_tilemap_layers_from_tiled_result_get(layers, 0) };
    assert_eq!((layer.tile_width, layer.tile_height), (8.0, 12.0));
    assert_eq!(layer.tiles, vec![0, 1]);
    assert!(layer.atlas.is_none());
    unsafe { flight_build_tilemap_layers_from_tiled_result_free(layers.cast()) };

    let diagnostics = unsafe { flight_create_import_diagnostic_list() };
    let refused =
        unsafe { flight_build_tilemap_layers_from_tiled(map, 0, Some(refuse), ctx, diagnostics) };
    assert!(refused.is_null(), "no resolved tileset builds no layer");
    assert_eq!(
        unsafe { flight_get_import_diagnostic_list_length(diagnostics) },
        1
    );
    unsafe { flight_destroy_import_diagnostic_list(diagnostics) };

    let unused = unsafe { flight_create_tiled_tileset_layout(4.0, 4.0, std::ptr::null()) };
    unsafe { flight_free_tiled_tileset_layout(unused) };
    unsafe { flight_free_tiled_map(map) };
}
