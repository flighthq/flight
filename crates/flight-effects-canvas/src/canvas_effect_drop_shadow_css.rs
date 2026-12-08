//! flight-compiler: target-native

//! Drop-shadow and outer-glow effects as CSS `drop-shadow()` filter strings, the same strings the
//! DOM backend emits. Only source mode `Draw` with an isotropic blur fits in one `drop-shadow()`,
//! so any other descriptor has no CSS form.

// flight-lint: allow-file(f64) D1: offsets and blur radii are the TS Number lane the CSS filter string prints

use flight_effects::{DropShadowEffect, EffectSourceMode, OuterGlowEffect};

use crate::canvas_source_mode_compositing::format_canvas_css_rgba;

/// The CSS `drop-shadow()` for a drop shadow, or `None` when it has none (TS
/// `computeDropShadowEffectCss`). The offset comes from `angle` (degrees, default 45) and
/// `distance` (default 4), rounded to whole pixels.
pub fn compute_drop_shadow_effect_css(effect: &DropShadowEffect) -> Option<String> {
    if effect.source_mode.unwrap_or_default() != EffectSourceMode::Draw {
        return None;
    }
    let blur_x = effect.blur_x.unwrap_or(4.0);
    let blur_y = effect.blur_y.unwrap_or(4.0);
    if blur_x != blur_y {
        return None;
    }
    let radians = effect.angle.unwrap_or(45.0) * std::f64::consts::PI / 180.0;
    let distance = effect.distance.unwrap_or(4.0);
    let dx = round_canvas_css_pixel(radians.cos() * distance);
    let dy = round_canvas_css_pixel(radians.sin() * distance);
    let color = get_canvas_css_shadow_color(effect.color.unwrap_or(0x000000ff), effect.alpha);
    return Some(format!("drop-shadow({dx}px {dy}px {blur_x}px {color})"));
}

/// The centered CSS `drop-shadow()` for an outer glow, or `None` when it has none (TS
/// `computeOuterGlowEffectCss`).
pub fn compute_outer_glow_effect_css(effect: &OuterGlowEffect) -> Option<String> {
    if effect.source_mode.unwrap_or_default() != EffectSourceMode::Draw {
        return None;
    }
    let blur_x = effect.blur_x.unwrap_or(6.0);
    let blur_y = effect.blur_y.unwrap_or(6.0);
    if blur_x != blur_y {
        return None;
    }
    let color = get_canvas_css_shadow_color(effect.color.unwrap_or(0xff0000ff), effect.alpha);
    return Some(format!("drop-shadow(0px 0px {blur_x}px {color})"));
}

// The shadow color: the packed color's own alpha times the effect alpha, unclamped.
fn get_canvas_css_shadow_color(color: u32, alpha: Option<f32>) -> String {
    let alpha = f64::from(alpha.unwrap_or(1.0)) * (f64::from(color & 0xff) / 255.0);
    return format_canvas_css_rgba(color, alpha);
}

// `Math.round`: the nearest integer, halves toward positive infinity.
fn round_canvas_css_pixel(value: f64) -> f64 {
    return (value + 0.5).floor() + 0.0;
}
