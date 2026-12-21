//! flight-compiler: target-native

//! The compositing steps shadow and glow recipes share: clearing a target, compositing one target
//! onto another, the source-mode tail, and the tinted alpha masks a shadow or glow is cut from.

// flight-lint: allow-file(contract-vocabulary) D17 recipes draw through the host Canvas 2D context trait object of a scene2d-canvas target
// flight-lint: allow-file(f64) D1: offsets and target extents are the TS Number device-pixel lane the Canvas 2D context carries

use flight_effects::EffectSourceMode;
use flight_scene2d_canvas::CanvasRenderTarget;

use crate::canvas_effect_compositing::get_canvas_effect_target_image;
use crate::types::CanvasEffectSourceMode;

/// Erases every pixel of `dest` (TS `clearCanvasTarget`).
pub fn clear_canvas_target(dest: &CanvasRenderTarget) {
    let ctx = &*dest.context.handle;
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_alpha(1.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, f64::from(dest.width), f64::from(dest.height));
    ctx.restore();
}

/// Draws `source` onto `dest` at (`dx`, `dy`) under `composite_operation` (`source-over` when
/// `None`) without clearing `dest` (TS `compositeCanvasImage`).
pub fn composite_canvas_image(
    dest: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    dx: f64,
    dy: f64,
    composite_operation: Option<&str>,
) {
    let ctx = &*dest.context.handle;
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_alpha(1.0);
    ctx.set_global_composite_operation(composite_operation.unwrap_or("source-over"));
    ctx.set_filter("none");
    if let Some(image) = get_canvas_effect_target_image(source) {
        ctx.draw_image(&image, dx, dy);
    }
    ctx.restore();
}

/// The source-mode tail of a shadow or glow (TS `compositeCanvasSourceMode`): `Draw` lays the
/// source over the result, `Knockout` cuts the source out of it, and `Hide` leaves it alone.
pub fn composite_canvas_source_mode(
    dest: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    source_mode: CanvasEffectSourceMode,
) {
    let operation = match source_mode {
        EffectSourceMode::Hide => return,
        EffectSourceMode::Knockout => "destination-out",
        EffectSourceMode::Draw => "source-over",
    };
    composite_canvas_image(dest, source, 0.0, 0.0, Some(operation));
}

/// The complement of `draw_canvas_tinted_alpha_mask` (TS `drawCanvasInvertedTintedAlphaMask`): tint
/// everywhere the source is not, with alpha following the inverted source alpha. This is what makes
/// an inner effect inner — the glow or shadow starts outside the silhouette and is later blurred
/// across the boundary and clipped back to the shape, so the light falls inward from the edge.
/// Realized as a full-target fill knocked out by the source, offset by (`offset_x`, `offset_y`) to
/// give an inner shadow its direction. `color` is a packed `0xRRGGBBAA` color (build one with
/// `pack_color` or `pack_opaque_color` from `flight_color`); its alpha multiplies `alpha *
/// strength`.
pub fn draw_canvas_inverted_tinted_alpha_mask(
    dest: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    color: u32,
    alpha: f32,
    strength: f32,
    offset_x: f64,
    offset_y: f64,
) {
    let ctx = &*dest.context.handle;
    let width = f64::from(dest.width);
    let height = f64::from(dest.height);
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_alpha(1.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, width, height);
    ctx.set_fill_style(&get_canvas_css_rgba_from_color(
        color,
        (alpha * strength).min(1.0),
    ));
    ctx.fill_rect(0.0, 0.0, width, height);
    ctx.set_global_composite_operation("destination-out");
    if let Some(image) = get_canvas_effect_target_image(source) {
        ctx.draw_image(&image, offset_x, offset_y);
    }
    ctx.restore();
}

/// Tints the source silhouette (TS `drawCanvasTintedAlphaMask`): `dest` becomes `color` wherever
/// `source` has coverage, at the source alpha times `alpha * strength`. `color` is a packed
/// `0xRRGGBBAA` color (build one with `pack_color` or `pack_opaque_color` from `flight_color`); its
/// alpha multiplies too.
pub fn draw_canvas_tinted_alpha_mask(
    dest: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    color: u32,
    alpha: f32,
    strength: f32,
) {
    let ctx = &*dest.context.handle;
    let width = f64::from(dest.width);
    let height = f64::from(dest.height);
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_alpha(1.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, width, height);
    if let Some(image) = get_canvas_effect_target_image(source) {
        ctx.draw_image(&image, 0.0, 0.0);
    }
    ctx.set_global_composite_operation("source-in");
    ctx.set_fill_style(&get_canvas_css_rgba_from_color(color, alpha * strength));
    ctx.fill_rect(0.0, 0.0, width, height);
    ctx.restore();
}

// `value.toFixed(digits)` for a finite value: the nearest multiple of 10^-digits, and on an exact
// tie the larger one, decided on the exact binary value rather than a rounded product.
pub(crate) fn format_canvas_css_fixed(value: f64, digits: u32) -> String {
    let negative = value < 0.0;
    let magnitude = value.abs();
    let scale = 10_u64.pow(digits);
    let mut units = (magnitude * scale as f64).round() as u64;
    let bits = magnitude.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i64;
    if exponent > 0 || bits != 0 {
        let mantissa = if exponent == 0 {
            bits & ((1 << 52) - 1)
        } else {
            (bits & ((1 << 52) - 1)) | (1 << 52)
        };
        let shift = 1075 - exponent.max(1);
        if (1..127).contains(&shift) {
            let exact = u128::from(mantissa) * u128::from(scale);
            let floor = exact >> shift;
            let remainder = exact - (floor << shift);
            let half = 1_u128 << (shift - 1);
            units = (floor + u128::from(remainder >= half)) as u64;
        }
    }
    let whole = units / scale;
    let fraction = units % scale;
    let sign = if negative { "-" } else { "" };
    if digits == 0 {
        return format!("{sign}{whole}");
    }
    return format!("{sign}{whole}.{fraction:0width$}", width = digits as usize);
}

// `rgba(r,g,b,a)` with the alpha to three decimals the way a TS number prints through
// `toFixed(3)`, so both languages build the same filter and style strings.
pub(crate) fn format_canvas_css_rgba(color: u32, alpha: f64) -> String {
    let r = (color >> 24) & 0xff;
    let g = (color >> 16) & 0xff;
    let b = (color >> 8) & 0xff;
    return format!("rgba({r},{g},{b},{})", format_canvas_css_fixed(alpha, 3));
}

// Flight's packed sRGB `0xRRGGBBAA` as a CSS `rgba()`, clamping the alpha: the color's own alpha
// multiplies `alpha`, the effect-level opacity, so no call site splits the value itself.
fn get_canvas_css_rgba_from_color(color: u32, alpha: f32) -> String {
    let a = (f64::from(alpha) * (f64::from(color & 0xff) / 255.0)).clamp(0.0, 1.0);
    return format_canvas_css_rgba(color, a);
}
