//! CSS color strings as a canvas `fillStyle`/`strokeStyle` accepts them: `rgba()`/`rgb()` with
//! numeric channels (what Flight's `computeRgbaCssString` writes), `#rrggbb`, `#rrggbbaa` and the
//! keyword `transparent`. Anything else is not a color, and the DOM then keeps the previous style.

use tiny_skia::Color;

pub(crate) fn parse_canvas_color(style: &str) -> Option<Color> {
    let style = style.trim();
    if style.eq_ignore_ascii_case("transparent") {
        return Some(Color::TRANSPARENT);
    }
    if let Some(hex) = style.strip_prefix('#') {
        return parse_hex(hex);
    }
    let lower = style.to_ascii_lowercase();
    let (body, with_alpha) = if let Some(body) = lower.strip_prefix("rgba(") {
        (body, true)
    } else if let Some(body) = lower.strip_prefix("rgb(") {
        (body, false)
    } else {
        return None;
    };
    let body = body.strip_suffix(')')?;
    let parts: Vec<&str> = body.split(',').map(str::trim).collect();
    if parts.len() != if with_alpha { 4 } else { 3 } {
        return None;
    }
    let channel = |text: &str| -> Option<u8> {
        let value: f32 = text.parse().ok()?;
        return value
            .is_finite()
            .then(|| value.round().clamp(0.0, 255.0) as u8);
    };
    let (red, green, blue) = (channel(parts[0])?, channel(parts[1])?, channel(parts[2])?);
    let alpha = if with_alpha {
        let value: f32 = parts[3].parse().ok()?;
        if !value.is_finite() {
            return None;
        }
        value.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let mut color = Color::from_rgba8(red, green, blue, 255);
    color.set_alpha(alpha);
    return Some(color);
}

fn parse_hex(hex: &str) -> Option<Color> {
    if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |index: usize| u8::from_str_radix(&hex[index..index + 2], 16).ok();
    return match hex.len() {
        6 => Some(Color::from_rgba8(byte(0)?, byte(2)?, byte(4)?, 255)),
        8 => Some(Color::from_rgba8(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
        _ => None,
    };
}
