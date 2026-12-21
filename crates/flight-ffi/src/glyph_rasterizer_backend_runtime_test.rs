use std::ffi::c_void;
use std::sync::Arc;

use super::*;

// An outline source with no glyphs whose metrics carry `ascent` at 1000 units per em.
fn create_source(ascent: f32) -> Arc<flight_sdk::GlyphOutlineSource> {
    let metrics = Arc::new(flight_sdk::GlyphOutlineMetrics {
        ascent,
        descent: -200.0,
        line_gap: 0.0,
        units_per_em: 1000.0,
    });
    return Arc::new(flight_sdk::create_glyph_outline_source(
        Arc::new(|_, _| false),
        Arc::new(|_| 0.0),
        Arc::new(|_| -1),
        Arc::new(move || metrics.clone()),
    ));
}

#[test]
fn c_builds_and_rebinds_a_rasterizer_backend_from_a_shared_outline_source() {
    let first = create_source(800.0);
    let second = create_source(900.0);
    let first_ptr = std::ptr::from_ref(&first).cast::<c_void>();
    let second_ptr = std::ptr::from_ref(&second).cast::<c_void>();

    assert!(
        unsafe {
            flight_allocate_glyph_rasterizer_backend_from_glyph_outline_source(std::ptr::null())
        }
        .is_null()
    );
    let capability =
        unsafe { flight_allocate_glyph_rasterizer_backend_from_glyph_outline_source(first_ptr) };
    assert!(!capability.is_null());
    assert_eq!(measured_ascent(capability), 8.0);
    assert_eq!(
        Arc::strong_count(&first),
        4,
        "the backend shares the caller's source"
    );

    unsafe {
        flight_initialize_glyph_rasterizer_backend_from_glyph_outline_source(
            capability,
            std::ptr::null(),
        )
    };
    assert_eq!(
        measured_ascent(capability),
        8.0,
        "a NULL source leaves the backend bound"
    );
    unsafe {
        flight_initialize_glyph_rasterizer_backend_from_glyph_outline_source(capability, second_ptr)
    };
    assert_eq!(measured_ascent(capability), 9.0);
    assert_eq!(
        Arc::strong_count(&first),
        1,
        "rebinding drops the earlier source"
    );

    unsafe { flight_free_host_glyph_rasterizer_capability(capability) };
    assert_eq!(Arc::strong_count(&second), 1);
}

#[test]
fn glyph_atlas_options_take_a_rasterizer_and_refuse_other_kinds() {
    let source = create_source(800.0);
    let capability = unsafe {
        flight_allocate_glyph_rasterizer_backend_from_glyph_outline_source(
            std::ptr::from_ref(&source).cast::<c_void>(),
        )
    };
    assert!(!capability.is_null());

    // The right kind: the options own a copy of the caller's rasterizer, which outlives it.
    let options = unsafe { flight_create_glyph_atlas_options(capability) };
    assert!(!options.is_null());
    unsafe { flight_free_host_glyph_rasterizer_capability(capability) };
    let held = std::ptr::from_ref(&unsafe { &*options }.rasterizer_backend);
    assert_eq!(measured_ascent(held), 8.0);
    unsafe { flight_free_glyph_atlas_options(options) };

    // Wrong kinds: NULL, a registry token, and a live box of another type are refused, and the
    // other type's box is left intact for its own free.
    assert!(unsafe { flight_create_glyph_atlas_options(std::ptr::null()) }.is_null());
    let token = crate::ffi_mint_registry_token(1).expect("a registry token");
    let token = std::ptr::without_provenance::<flight_sdk::HostGlyphRasterizerCapability>(token);
    assert!(unsafe { flight_create_glyph_atlas_options(token) }.is_null());
    let pool = unsafe { flight_create_wgpu_render_texture_pool() };
    assert!(!pool.is_null());
    let pool_as_rasterizer = pool
        .cast_const()
        .cast::<flight_sdk::HostGlyphRasterizerCapability>();
    assert!(unsafe { flight_create_glyph_atlas_options(pool_as_rasterizer) }.is_null());
    assert!(unsafe { flight_set_wgpu_render_texture_pool_destroyed(pool, true) });
    unsafe { flight_free_wgpu_render_texture_pool(pool) };
}

fn measured_ascent(capability: *const flight_sdk::HostGlyphRasterizerCapability) -> f32 {
    let options = flight_sdk::GlyphRasterizeOptions {
        antialiasing: None,
        hinting: None,
        subpixel_offset_x: None,
        font_family: "outline".to_string(),
        font_size: 10.0,
        font_style: None,
        font_weight: None,
    };
    let measure = unsafe { &*capability }.measure_metrics.as_ref().unwrap();
    return measure(&options).unwrap().ascent;
}
