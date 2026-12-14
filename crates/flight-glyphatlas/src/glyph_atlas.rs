//! flight-compiler: target-native

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use flight_bitmap::{Bitmap, create_bitmap};
use flight_entity::Ref;
use flight_font::{GlyphMetrics, HostGlyphRasterizerCapability};

use crate::types::*;

pub fn create_glyph_atlas(options: &GlyphAtlasOptions) -> Ref<GlyphAtlas> {
    let mut out = allocate_glyph_atlas_entity();
    initialize_glyph_atlas(&mut out, options);
    return Arc::new(RwLock::new(out));
}

// flight-lint: allow(conform-extra) D5: native callers need an owned options value that retains the required host rasterizer capability
/// Creates empty glyph-atlas options that share ownership of the supplied rasterizer capability.
// flight-ffi: root-state-seam
pub fn create_glyph_atlas_options(
    rasterizer_backend: &HostGlyphRasterizerCapability,
) -> GlyphAtlasOptions {
    return GlyphAtlasOptions {
        antialiasing: None,
        hinting: None,
        font_family: String::new(),
        font_size: 0.0,
        font_style: None,
        font_weight: None,
        height: 0,
        max_area: None,
        max_bytes: None,
        max_glyphs: None,
        padding: None,
        rasterizer_backend: rasterizer_backend.clone(),
        width: 0,
    };
}

pub fn initialize_glyph_atlas(out: &mut GlyphAtlas, options: &GlyphAtlasOptions) {
    let padding = options.padding.unwrap_or(1);
    let rasterize_options = create_glyph_rasterize_options(options);
    let metrics = resolve_glyph_atlas_metrics(&options.rasterizer_backend, &rasterize_options);
    out.atlas_runtime = Arc::new(RwLock::new(GlyphAtlasRuntime {
        bitmap: Arc::new(RwLock::new(create_bitmap(
            options.width,
            options.height,
            None,
        ))),
        bitmaps: HashMap::new(),
        dirty: false,
        dirty_max_x: 0,
        dirty_max_y: 0,
        dirty_min_x: 0,
        dirty_min_y: 0,
        entries: HashMap::new(),
        entry_order: Vec::new(),
        layout_version: 0,
        lru: Vec::new(),
        max_area: options.max_area.unwrap_or(0),
        max_bytes: options.max_bytes.unwrap_or(0),
        max_glyphs: options.max_glyphs.unwrap_or(0),
        metrics: Arc::new(metrics),
        occupied_area: 0,
        pack_bottom: padding,
        padding,
        rasterizer_backend: options.rasterizer_backend.clone(),
        rasterize_options,
        retained_bytes: 0,
        shelves: Vec::new(),
        entry_guard: None,
        guard_repack_count: 0,
    }));
}

pub fn derive_glyph_metrics_from_font_size(font_size: f32) -> GlyphMetrics {
    return GlyphMetrics {
        ascent: font_size * 0.8,
        descent: font_size * 0.2,
        line_gap: 0.0,
    };
}

pub fn dispose_glyph_atlas(atlas: &Ref<GlyphAtlas>) {
    let runtime = get_glyph_atlas_runtime(atlas);
    let mut runtime = runtime.write().unwrap();
    let entries: &mut HashMap<u32, Ref<GlyphEntry>> = &mut runtime.entries;
    entries.clear();
    let entry_order: &mut Vec<u32> = &mut runtime.entry_order;
    entry_order.clear();
    let bitmaps: &mut HashMap<u32, GlyphRasterizedBitmap> = &mut runtime.bitmaps;
    bitmaps.clear();
    runtime.occupied_area = 0;
    runtime.retained_bytes = 0;
    let lru: &mut Vec<u32> = &mut runtime.lru;
    lru.clear();
    let shelves: &mut Vec<GlyphAtlasShelf> = &mut runtime.shelves;
    shelves.clear();
    runtime.pack_bottom = runtime.padding;
    runtime.dirty = false;
    runtime.layout_version += 1;
}

pub fn get_glyph_atlas_bitmap(atlas: &Ref<GlyphAtlas>) -> Ref<Bitmap> {
    let runtime = get_glyph_atlas_runtime(atlas);
    return runtime.read().unwrap().bitmap.clone();
}

/// Clears and fills caller-owned storage with cached codepoints in insertion order, without
/// rasterizing misses or exposing the private atlas runtime.
// flight-lint: allow(conform-extra) D5/D24: Rust exposes the private runtime through a caller-owned ordered snapshot
pub fn get_glyph_atlas_codepoints(out: &mut Vec<u32>, atlas: &Ref<GlyphAtlas>) {
    let runtime = get_glyph_atlas_runtime(atlas);
    let runtime = runtime.read().unwrap();
    out.clear();
    out.extend_from_slice(&runtime.entry_order);
}

pub fn get_glyph_atlas_layout_version(atlas: &Ref<GlyphAtlas>) -> u32 {
    let runtime = get_glyph_atlas_runtime(atlas);
    return runtime.read().unwrap().layout_version;
}

fn resolve_glyph_atlas_metrics(
    backend: &flight_font::HostGlyphRasterizerCapability,
    rasterize_options: &flight_font::GlyphRasterizeOptions,
) -> GlyphMetrics {
    return backend
        .measure_metrics(rasterize_options)
        .unwrap_or_else(|| derive_glyph_metrics_from_font_size(rasterize_options.font_size));
}
