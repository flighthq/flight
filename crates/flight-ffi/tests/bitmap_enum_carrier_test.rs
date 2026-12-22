//! Exact function-parameter lowering for byte-sized Bitmap enums.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn bitmap_function_enums_use_validated_discriminants_and_reach_live_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for signature in [
        "fn flight_composite_bitmap_pixels(dest: *mut flight_sdk::BitmapRegion, pixels_ptr: *const u8, pixels_len: usize, mode: u32)",
        "fn flight_composite_bitmap_region(dest: *mut flight_sdk::BitmapRegion, source: *const flight_sdk::BitmapRegion, mode: u32)",
        "fn flight_copy_bitmap_channel(dest: *mut flight_sdk::BitmapRegion, dest_channel: u32, source: *const flight_sdk::BitmapRegion, source_channel: u32)",
        "fn flight_get_bitmap_pixel_channel(source: *const std::ffi::c_void, x: u32, y: u32, channel: u32)",
    ] {
        assert!(wrappers.contains(signature), "missing {signature}");
    }
    assert!(wrappers.contains("ffi_enum_from_u32!(mode, [flight_sdk::BitmapCompositeMode::Normal"));
    assert!(wrappers.contains("ffi_enum_from_u32!(channel, [flight_sdk::ImageChannel::Red"));
    let component_field_getter = wrappers
        .split_once("fn flight_get_bitmap_displacement_effect_component_x(")
        .unwrap()
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap();
    assert!(component_field_getter.contains("*out = present as u32"));
    assert!(!component_field_getter.contains("as *const u32"));

    for declaration in [
        "void flight_composite_bitmap_pixels(void * arg0, const uint8_t * arg1, size_t arg2, uint32_t arg3);",
        "void flight_composite_bitmap_region(void * arg0, void * arg1, uint32_t arg2);",
        "void flight_copy_bitmap_channel(void * arg0, uint32_t arg1, void * arg2, uint32_t arg3);",
        "uint8_t flight_get_bitmap_pixel_channel(void * arg0, uint32_t arg1, uint32_t arg2, uint32_t arg3);",
    ] {
        assert!(
            header.lines().any(|actual| actual == declaration),
            "missing {declaration}"
        );
    }
    for registration in [
        "DEFINE_PRIM(_VOID, flight_composite_bitmap_pixels, _BYTES _BYTES _I32 _I32);",
        "DEFINE_PRIM(_VOID, flight_composite_bitmap_region, _BYTES _BYTES _I32);",
        "DEFINE_PRIM(_VOID, flight_copy_bitmap_channel, _BYTES _I32 _BYTES _I32);",
        "DEFINE_PRIM(_I32, flight_get_bitmap_pixel_channel, _BYTES _I32 _I32 _I32);",
    ] {
        assert!(
            shim.lines().any(|actual| actual == registration),
            "missing {registration}"
        );
    }

    for function in [
        "flight_composite_bitmap_pixels",
        "flight_composite_bitmap_region",
        "flight_copy_bitmap_channel",
        "flight_get_bitmap_pixel_channel",
    ] {
        let row = format!("function|{function}|surface|reachable|-");
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    for root in [
        "compositeBitmapPixels",
        "compositeBitmapRegion",
        "copyBitmapChannel",
        "getBitmapPixelChannel",
    ] {
        let row = format!("bitmap\t{root}\tgenerated\t");
        assert!(
            census.lines().any(|actual| actual == row),
            "Bitmap root did not leave the residual: {root}"
        );
    }
}
