//! The CSS filter a canvas draws through (`context.filter`): the ten CSS filter functions, parsed
//! from the filter string and applied in order to a drawing's premultiplied RGBA pixels before it
//! composites. Lengths are device pixels, unaffected by the transform. Color functions work on
//! straight sRGB values, as browsers apply the shorthand filter functions.

// flight-lint: allow-file(f64) D1: filter amounts are parsed from the CSS string as JS-number doubles and narrowed once into the rasterizer's f32 lanes

use tiny_skia::{Color, PremultipliedColorU8};

use crate::canvas_color::parse_canvas_color;

/// One CSS filter function with its resolved amount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CanvasFilterFunction {
    /// `blur(σ)`: a Gaussian with standard deviation σ device pixels.
    Blur(f32),
    /// `drop-shadow(dx dy σ color)`: the drawing over its blurred, offset silhouette.
    DropShadow {
        offset_x: f32,
        offset_y: f32,
        blur: f32,
        color: Color,
    },
    /// A 3x3 color matrix on straight RGB (`brightness`, `contrast` are affine and use the
    /// offset; `grayscale`, `hue-rotate`, `saturate`, `sepia` use only the matrix).
    Matrix { matrix: [f32; 9], offset: f32 },
    /// `invert(a)`: each channel moves to `a + c * (1 - 2a)`.
    Invert(f32),
    /// `opacity(a)`: alpha scales by `a`.
    Opacity(f32),
}

fn create_canvas_filter_hue_rotation(angle: f32) -> CanvasFilterFunction {
    let (sin, cos) = angle.sin_cos();
    return CanvasFilterFunction::Matrix {
        matrix: [
            0.213 + cos * 0.787 - sin * 0.213,
            0.715 - cos * 0.715 - sin * 0.715,
            0.072 - cos * 0.072 + sin * 0.928,
            0.213 - cos * 0.213 + sin * 0.143,
            0.715 + cos * 0.285 + sin * 0.140,
            0.072 - cos * 0.072 - sin * 0.283,
            0.213 - cos * 0.213 - sin * 0.787,
            0.715 - cos * 0.715 + sin * 0.715,
            0.072 + cos * 0.928 + sin * 0.072,
        ],
        offset: 0.0,
    };
}

// `saturate(s)`; `grayscale(a)` is `saturate(1 - a)`.
fn create_canvas_filter_saturation(s: f32) -> CanvasFilterFunction {
    return CanvasFilterFunction::Matrix {
        matrix: [
            0.213 + 0.787 * s,
            0.715 - 0.715 * s,
            0.072 - 0.072 * s,
            0.213 - 0.213 * s,
            0.715 + 0.285 * s,
            0.072 - 0.072 * s,
            0.213 - 0.213 * s,
            0.715 - 0.715 * s,
            0.072 + 0.928 * s,
        ],
        offset: 0.0,
    };
}

// Each channel to `slope * c + offset`: `brightness` and `contrast`.
fn create_canvas_filter_scale(slope: f32, offset: f32) -> CanvasFilterFunction {
    return CanvasFilterFunction::Matrix {
        matrix: [slope, 0.0, 0.0, 0.0, slope, 0.0, 0.0, 0.0, slope],
        offset,
    };
}

fn create_canvas_filter_sepia(amount: f32) -> CanvasFilterFunction {
    let s = 1.0 - amount;
    return CanvasFilterFunction::Matrix {
        matrix: [
            0.393 + 0.607 * s,
            0.769 - 0.769 * s,
            0.189 - 0.189 * s,
            0.349 - 0.349 * s,
            0.686 + 0.314 * s,
            0.168 - 0.168 * s,
            0.272 - 0.272 * s,
            0.534 - 0.534 * s,
            0.131 + 0.869 * s,
        ],
        offset: 0.0,
    };
}

// The drawing's silhouette in the shadow color, moved by the offset (rounded to whole pixels) and
// blurred.
fn create_canvas_filter_shadow(
    pixels: &[PremultipliedColorU8],
    width: u32,
    height: u32,
    offset_x: f32,
    offset_y: f32,
    blur: f32,
    color: Color,
) -> Vec<PremultipliedColorU8> {
    let transparent = PremultipliedColorU8::TRANSPARENT;
    let mut shadow = vec![transparent; pixels.len()];
    let (dx, dy) = (offset_x.round() as i64, offset_y.round() as i64);
    let (width, height) = (i64::from(width), i64::from(height));
    for y in 0..height {
        let source_y = y - dy;
        if source_y < 0 || source_y >= height {
            continue;
        }
        for x in 0..width {
            let source_x = x - dx;
            if source_x < 0 || source_x >= width {
                continue;
            }
            let coverage =
                f32::from(pixels[(source_y * width + source_x) as usize].alpha()) / 255.0;
            let mut tinted = color;
            tinted.apply_opacity(coverage);
            shadow[(y * width + x) as usize] = tinted.premultiply().to_color_u8();
        }
    }
    blur_canvas_filter_pixels(&mut shadow, width as u32, height as u32, blur);
    return shadow;
}

fn add_canvas_filter_channels(sum: &mut [f32; 4], value: [f32; 4], sign: f32) {
    for (total, channel) in sum.iter_mut().zip(value) {
        *total += sign * channel;
    }
}

/// Applies the filter functions in order to premultiplied RGBA pixels of `width`x`height`.
pub(crate) fn apply_canvas_filter(
    pixels: &mut [PremultipliedColorU8],
    width: u32,
    height: u32,
    functions: &[CanvasFilterFunction],
) {
    for function in functions {
        match *function {
            CanvasFilterFunction::Blur(sigma) => {
                blur_canvas_filter_pixels(pixels, width, height, sigma)
            }
            CanvasFilterFunction::DropShadow {
                offset_x,
                offset_y,
                blur,
                color,
            } => {
                let shadow = create_canvas_filter_shadow(
                    pixels, width, height, offset_x, offset_y, blur, color,
                );
                for (pixel, shadow) in pixels.iter_mut().zip(shadow) {
                    *pixel = composite_canvas_filter_over(*pixel, shadow);
                }
            }
            CanvasFilterFunction::Invert(amount) => map_canvas_filter_colors(pixels, |rgb| {
                return rgb.map(|channel| amount + channel * (1.0 - 2.0 * amount));
            }),
            CanvasFilterFunction::Matrix { matrix, offset } => {
                map_canvas_filter_colors(pixels, |rgb| {
                    let [r, g, b] = rgb;
                    return [
                        matrix[0] * r + matrix[1] * g + matrix[2] * b + offset,
                        matrix[3] * r + matrix[4] * g + matrix[5] * b + offset,
                        matrix[6] * r + matrix[7] * g + matrix[8] * b + offset,
                    ];
                })
            }
            CanvasFilterFunction::Opacity(amount) => {
                for pixel in pixels.iter_mut() {
                    *pixel = scale_canvas_filter_pixel(*pixel, amount);
                }
            }
        }
    }
}

// One box pass along a line of `count` samples `stride` apart: each output averages the samples
// from `left` before to `right` after it.
fn blur_canvas_filter_line(
    channels: &mut [[f32; 4]],
    start: usize,
    stride: usize,
    count: usize,
    left: usize,
    right: usize,
    line: &mut Vec<[f32; 4]>,
) {
    line.clear();
    line.extend((0..count).map(|index| channels[start + index * stride]));
    let window = (left + right + 1) as f32;
    let mut sum = [0.0_f32; 4];
    for index in 0..right.min(count) {
        add_canvas_filter_channels(&mut sum, line[index], 1.0);
    }
    for index in 0..count {
        if index + right < count {
            add_canvas_filter_channels(&mut sum, line[index + right], 1.0);
        }
        if index > left {
            add_canvas_filter_channels(&mut sum, line[index - left - 1], -1.0);
        }
        channels[start + index * stride] = sum.map(|value| value / window);
    }
}

// Three box blurs approximate the Gaussian, sized as the Filter Effects specification gives for
// `feGaussianBlur`: an odd box size runs three centered passes, an even one two offset passes and
// one centered pass a pixel wider. Pixels beyond the edges are transparent.
fn blur_canvas_filter_pixels(
    pixels: &mut [PremultipliedColorU8],
    width: u32,
    height: u32,
    sigma: f32,
) {
    if !(sigma > 0.0) || width == 0 || height == 0 {
        return;
    }
    let size = (sigma * 3.0 * (2.0 * std::f32::consts::PI).sqrt() / 4.0 + 0.5).floor() as usize;
    if size <= 1 {
        return;
    }
    let passes: [(usize, usize); 3] = match size % 2 {
        1 => [(size / 2, size / 2); 3],
        _ => [
            (size / 2, size / 2 - 1),
            (size / 2 - 1, size / 2),
            (size / 2, size / 2),
        ],
    };
    let (width, height) = (width as usize, height as usize);
    let mut channels: Vec<[f32; 4]> = pixels
        .iter()
        .map(|pixel| {
            return [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()].map(f32::from);
        })
        .collect();
    let mut line = Vec::new();
    for (left, right) in passes {
        for row in 0..height {
            let start = row * width;
            blur_canvas_filter_line(&mut channels, start, 1, width, left, right, &mut line);
        }
        for column in 0..width {
            blur_canvas_filter_line(&mut channels, column, width, height, left, right, &mut line);
        }
    }
    for (pixel, channel) in pixels.iter_mut().zip(channels) {
        let [r, g, b, a] = channel.map(|value| value.round().clamp(0.0, 255.0) as u8);
        *pixel = PremultipliedColorU8::from_rgba(r.min(a), g.min(a), b.min(a), a).unwrap_or(*pixel);
    }
}

// Source-over of two premultiplied pixels.
fn composite_canvas_filter_over(
    top: PremultipliedColorU8,
    bottom: PremultipliedColorU8,
) -> PremultipliedColorU8 {
    let keep = 255 - u32::from(top.alpha());
    let mix = |top: u8, bottom: u8| -> u8 {
        return (u32::from(top) + (u32::from(bottom) * keep + 127) / 255).min(255) as u8;
    };
    let alpha = mix(top.alpha(), bottom.alpha());
    let red = mix(top.red(), bottom.red()).min(alpha);
    let green = mix(top.green(), bottom.green()).min(alpha);
    let blue = mix(top.blue(), bottom.blue()).min(alpha);
    return PremultipliedColorU8::from_rgba(red, green, blue, alpha).unwrap_or(top);
}

// The index of the parenthesis closing the one at `open`, counting nested pairs.
fn find_canvas_filter_close(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0_usize;
    for (index, character) in text[open..].char_indices() {
        match character {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + index);
                }
            }
            _ => {}
        }
    }
    return None;
}

// Maps each pixel's straight RGB through `map`, clamped to [0, 1]; alpha is unchanged.
fn map_canvas_filter_colors(
    pixels: &mut [PremultipliedColorU8],
    map: impl Fn([f32; 3]) -> [f32; 3],
) {
    for pixel in pixels.iter_mut() {
        if pixel.alpha() == 0 {
            continue;
        }
        let straight = pixel.demultiply();
        let rgb = [straight.red(), straight.green(), straight.blue()].map(|c| f32::from(c) / 255.0);
        let [r, g, b] = map(rgb).map(|channel| channel.clamp(0.0, 1.0));
        let alpha = f32::from(straight.alpha()) / 255.0;
        if let Some(color) = Color::from_rgba(r, g, b, alpha) {
            *pixel = color.premultiply().to_color_u8();
        }
    }
}

/// Parses a CSS `filter` value: `none` (or only whitespace) is an empty list, and anything that is
/// not a whitespace-separated list of known filter functions with valid arguments is `None`, which
/// leaves the previous filter in place, as the DOM does. `url()` references name no document here
/// and parse as `None`.
pub(crate) fn parse_canvas_filter(filter: &str) -> Option<Vec<CanvasFilterFunction>> {
    let filter = filter.trim();
    if filter.is_empty() || filter.eq_ignore_ascii_case("none") {
        return Some(Vec::new());
    }
    let mut functions = Vec::new();
    let mut rest = filter;
    while !rest.is_empty() {
        let open = rest.find('(')?;
        let name = rest[..open].trim().to_ascii_lowercase();
        let close = find_canvas_filter_close(rest, open)?;
        let arguments = rest[open + 1..close].trim();
        functions.push(parse_canvas_filter_function(&name, arguments)?);
        rest = rest[close + 1..].trim_start();
    }
    return Some(functions);
}

// A non-negative `<number>` or `<percentage>` amount; empty is `default`.
fn parse_canvas_filter_amount(argument: &str, default: f32) -> Option<f32> {
    if argument.is_empty() {
        return Some(default);
    }
    let value: f64 = match argument.strip_suffix('%') {
        Some(percent) => percent.trim().parse::<f64>().ok()? / 100.0,
        None => argument.parse().ok()?,
    };
    if !(value.is_finite() && value >= 0.0) {
        return None;
    }
    return Some(value as f32);
}

// The angle a `hue-rotate()` argument names, in radians: `deg`, `rad`, `grad`, `turn`, or a bare
// zero.
fn parse_canvas_filter_angle(argument: &str) -> Option<f32> {
    let units = [
        ("deg", 1.0 / 360.0),
        ("grad", 1.0 / 400.0),
        ("rad", 0.5 / std::f64::consts::PI),
        ("turn", 1.0),
    ];
    for (unit, turns) in units {
        if let Some(number) = argument.strip_suffix(unit) {
            let value: f64 = number.trim().parse().ok()?;
            return Some((value * turns * 2.0 * std::f64::consts::PI) as f32)
                .filter(|value| value.is_finite());
        }
    }
    let value: f64 = argument.parse().ok()?;
    return (value == 0.0).then_some(0.0);
}

fn parse_canvas_filter_function(name: &str, arguments: &str) -> Option<CanvasFilterFunction> {
    return match name {
        "blur" => match arguments.is_empty() {
            true => Some(CanvasFilterFunction::Blur(0.0)),
            false => Some(CanvasFilterFunction::Blur(
                parse_canvas_filter_length(arguments).filter(|value| *value >= 0.0)?,
            )),
        },
        "brightness" => {
            let amount = parse_canvas_filter_amount(arguments, 1.0)?;
            Some(create_canvas_filter_scale(amount, 0.0))
        }
        "contrast" => {
            let amount = parse_canvas_filter_amount(arguments, 1.0)?;
            Some(create_canvas_filter_scale(amount, 0.5 - 0.5 * amount))
        }
        "drop-shadow" => parse_canvas_filter_shadow(arguments),
        "grayscale" => {
            let amount = parse_canvas_filter_amount(arguments, 1.0)?.min(1.0);
            Some(create_canvas_filter_saturation(1.0 - amount))
        }
        "hue-rotate" => {
            let angle = match arguments.is_empty() {
                true => 0.0,
                false => parse_canvas_filter_angle(arguments)?,
            };
            Some(create_canvas_filter_hue_rotation(angle))
        }
        "invert" => Some(CanvasFilterFunction::Invert(
            parse_canvas_filter_amount(arguments, 1.0)?.min(1.0),
        )),
        "opacity" => Some(CanvasFilterFunction::Opacity(
            parse_canvas_filter_amount(arguments, 1.0)?.min(1.0),
        )),
        "saturate" => Some(create_canvas_filter_saturation(parse_canvas_filter_amount(
            arguments, 1.0,
        )?)),
        "sepia" => {
            let amount = parse_canvas_filter_amount(arguments, 1.0)?.min(1.0);
            Some(create_canvas_filter_sepia(amount))
        }
        _ => None,
    };
}

// A `<length>` in `px`, or a bare zero.
fn parse_canvas_filter_length(argument: &str) -> Option<f32> {
    let value: f64 = match argument.strip_suffix("px") {
        Some(number) => number.trim().parse().ok()?,
        None => argument.parse().ok().filter(|value: &f64| *value == 0.0)?,
    };
    return Some(value as f32).filter(|value| value.is_finite());
}

// `drop-shadow(<color>? <offset-x> <offset-y> <blur>?)`, with the color first or last; without
// one the shadow is black, as a canvas resolves `currentcolor`.
fn parse_canvas_filter_shadow(arguments: &str) -> Option<CanvasFilterFunction> {
    let mut tokens = split_canvas_filter_arguments(arguments);
    let mut color = None;
    if let Some(first) = tokens.first().copied()
        && parse_canvas_filter_length(first).is_none()
    {
        color = Some(parse_canvas_color(first)?);
        tokens.remove(0);
    } else if let Some(last) = tokens.last().copied()
        && parse_canvas_filter_length(last).is_none()
    {
        color = Some(parse_canvas_color(last)?);
        tokens.pop();
    }
    let lengths = tokens
        .iter()
        .map(|token| parse_canvas_filter_length(token))
        .collect::<Option<Vec<f32>>>()?;
    if !(2..=3).contains(&lengths.len()) {
        return None;
    }
    let blur = lengths.get(2).copied().unwrap_or(0.0);
    if blur < 0.0 {
        return None;
    }
    return Some(CanvasFilterFunction::DropShadow {
        offset_x: lengths[0],
        offset_y: lengths[1],
        blur,
        color: color.unwrap_or(Color::BLACK),
    });
}

fn scale_canvas_filter_pixel(pixel: PremultipliedColorU8, amount: f32) -> PremultipliedColorU8 {
    let scale = |channel: u8| -> u8 { (f32::from(channel) * amount).round() as u8 };
    return PremultipliedColorU8::from_rgba(
        scale(pixel.red()),
        scale(pixel.green()),
        scale(pixel.blue()),
        scale(pixel.alpha()),
    )
    .unwrap_or(pixel);
}

// Splits arguments on whitespace outside parentheses, so a color like `rgba(0, 0, 0, 0.5)` stays
// one token.
fn split_canvas_filter_arguments(arguments: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut depth = 0_usize;
    let mut start = None;
    for (index, character) in arguments.char_indices() {
        match character {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if character.is_whitespace() && depth == 0 {
            if let Some(from) = start.take() {
                tokens.push(&arguments[from..index]);
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(from) = start {
        tokens.push(&arguments[from..]);
    }
    return tokens;
}
