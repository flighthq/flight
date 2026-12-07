//! A host text shaper that measures with a native canvas: the native counterpart of the web host's
//! canvas text shaper. It reports advances and font metrics only (no shaped runs, glyph extents or
//! glyph indices), measured exactly as a native canvas draws text, so a layout measured with it
//! fills the width the canvas then draws.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use flight_host::{Canvas2DContext, ProviderRef};
use flight_textformat::TextFormat;
use flight_textshaper::{FontMetrics, HostTextShaperCapabilities, HostTextShaperCapability};

use crate::native_canvas::{NativeCanvas, create_native_canvas};
use crate::types::*;

/// Creates a text shaper that measures with a private canvas drawing `host`'s glyphs. Its
/// `measure_text` is the advance `measureText` gives for the format's font and letter spacing,
/// with no word spacing and left-to-right; its `get_font_metrics` takes the ascent and descent
/// from the font's bounding box, the cap height and x-height from the ink of `H` and `x`, no line
/// gap, size-relative underline metrics, and the font size as units per em. Advances are cached
/// per font, letter spacing and text, up to 512 strings, evicting the oldest first.
pub fn create_native_canvas_text_shaper(host: &NativeCanvasHost) -> NativeCanvasTextShaper {
    let provider: ProviderRef = host.context.provider.clone();
    let canvas = Arc::new(
        create_native_canvas(&provider, 1, 1, host.glyphs.clone())
            .expect("a one-pixel canvas always allocates"),
    );
    let cache = Arc::new(Mutex::new(NativeCanvasTextShaperCache::default()));
    let measure_canvas = canvas.clone();
    let measure_cache = cache.clone();
    let metrics_cache = cache.clone();
    let shaper = HostTextShaperCapability {
        provider,
        get_code_point_for_glyph: None,
        get_font_metrics: Some(Arc::new(move |format| {
            let _serial = lock_native_canvas_text_shaper_cache(&metrics_cache);
            return Some(measure_native_canvas_text_shaper_font(&canvas, format));
        })),
        get_glyph_extents: None,
        get_glyph_index_for_code_point: None,
        get_glyph_name: None,
        measure_text: Arc::new(move |text, format| {
            return measure_native_canvas_text_shaper_advance(
                &measure_canvas,
                &measure_cache,
                text,
                format,
            );
        }),
        shape_run: None,
    };
    return NativeCanvasTextShaper {
        cache,
        capabilities: HostTextShaperCapabilities {
            shaper: Some(shaper.clone()),
        },
        shaper,
    };
}

// The canvas `font` a format draws with, as Flight's `computeTextFormatFontString` writes it.
fn create_native_canvas_text_shaper_font(format: &TextFormat) -> String {
    let style = match format.italic.unwrap_or(false) {
        true => "italic",
        false => "normal",
    };
    let weight = match format.bold.unwrap_or(false) {
        true => "bold",
        false => "normal",
    };
    let size = format.size.unwrap_or(12.0);
    let family = format.font.as_deref().unwrap_or("sans-serif");
    return format!("{style} {weight} {size}px {family}");
}

/// Empties the advance cache. Call it after the text host registers or replaces a face, so strings
/// measured before then are measured again.
pub fn clear_native_canvas_text_shaper_cache(shaper: &NativeCanvasTextShaper) {
    let mut cache = lock_native_canvas_text_shaper_cache(&shaper.cache);
    cache.advances.clear();
    cache.order.clear();
}

/// Borrows the text-shaper capability group, with its `shaper` slot filled.
pub fn get_native_canvas_text_shaper_capabilities(
    shaper: &NativeCanvasTextShaper,
) -> &HostTextShaperCapabilities {
    return &shaper.capabilities;
}

/// Borrows the text-shaper capability.
pub fn get_native_canvas_text_shaper_capability(
    shaper: &NativeCanvasTextShaper,
) -> &HostTextShaperCapability {
    return &shaper.shaper;
}

fn lock_native_canvas_text_shaper_cache(
    cache: &Mutex<NativeCanvasTextShaperCache>,
) -> MutexGuard<'_, NativeCanvasTextShaperCache> {
    return cache.lock().unwrap_or_else(PoisonError::into_inner);
}

// One cached advance. The cache lock is held across the canvas calls, so concurrent measurements
// cannot interleave their font and spacing settings.
fn measure_native_canvas_text_shaper_advance(
    canvas: &NativeCanvas,
    cache: &Mutex<NativeCanvasTextShaperCache>,
    text: &str,
    format: &TextFormat,
) -> f32 {
    let font = create_native_canvas_text_shaper_font(format);
    let letter_spacing = format
        .letter_spacing
        .filter(|spacing| spacing.is_finite())
        .unwrap_or(0.0);
    let key = format!("{font}\u{0}{letter_spacing}\u{0}{text}");
    let mut cache = lock_native_canvas_text_shaper_cache(cache);
    if let Some(advance) = cache.advances.get(&key) {
        return *advance;
    }
    canvas.set_font(&font);
    canvas.set_letter_spacing(&format!("{letter_spacing}px"));
    canvas.set_word_spacing("0px");
    canvas.set_direction("ltr");
    let advance = canvas.measure_text(text).width;
    if cache.order.len() >= NATIVE_CANVAS_TEXT_SHAPER_CACHE_SIZE
        && let Some(oldest) = cache.order.pop_front()
    {
        cache.advances.remove(&oldest);
    }
    cache.order.push_back(key.clone());
    cache.advances.insert(key, advance);
    return advance;
}

// Font metrics from three probes: `H` for the cap height and the font box, `x` for the x-height.
fn measure_native_canvas_text_shaper_font(
    canvas: &NativeCanvas,
    format: &TextFormat,
) -> FontMetrics {
    canvas.set_font(&create_native_canvas_text_shaper_font(format));
    canvas.set_text_baseline("alphabetic");
    let cap = canvas.measure_text("H");
    let x = canvas.measure_text("x");
    let size = format.size.unwrap_or(12.0);
    return FontMetrics {
        ascent: cap.font_bounding_box_ascent,
        cap_height: cap.actual_bounding_box_ascent,
        descent: cap.font_bounding_box_descent,
        line_gap: 0.0,
        underline_position: -(size * 0.1),
        underline_thickness: (size * 0.05).max(1.0),
        units_per_em: size,
        x_height: x.actual_bounding_box_ascent,
    };
}

// How many strings the advance cache holds before it evicts the oldest.
const NATIVE_CANVAS_TEXT_SHAPER_CACHE_SIZE: usize = 512;
