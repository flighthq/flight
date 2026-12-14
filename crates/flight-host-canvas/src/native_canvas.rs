//! The private CPU canvas behind a native canvas surface: a tiny-skia pixmap and the DOM 2D state
//! (save/restore stack, current path, styles, font, transform and clip). No tiny-skia type leaves
//! this module. Text draws glyphs from the host glyph capability the canvas was created with: each
//! Unicode scalar rasterizes from the registered face's outlines, without shaping (no kerning or
//! ligatures), and a scalar the face cannot map draws and advances nothing.

// flight-lint: allow-file(f64) D1: canvas coordinates and extents are the DOM's JS-number doubles, taken as f64 at the Canvas2DContext boundary and narrowed once into the rasterizer's f32 lanes

use std::any::Any;
use std::borrow::Cow;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use flight_font::{
    GlyphMetrics, GlyphRasterizeOptions, GlyphRasterizedBitmap, HostGlyphRasterizerCapability,
};
use flight_host::{
    Canvas2DContext, CanvasGradient, CanvasPattern, CanvasTextMetrics, CanvasTransform,
    HostImageSource, ProviderRef,
};
use flight_surface::CanvasTextRaster;
use tiny_skia::{
    BlendMode, Color, ColorU8, FillRule, FilterQuality, LineCap, LineJoin, Mask, MaskType, Paint,
    Path, PathBuilder, Pattern, Pixmap, PixmapPaint, PremultipliedColorU8, Rect, SpreadMode,
    Stroke, Transform,
};

use crate::canvas_color::parse_canvas_color;
use crate::canvas_filter::{CanvasFilterFunction, apply_canvas_filter, parse_canvas_filter};
use crate::canvas_font::{create_default_canvas_font, parse_canvas_font};
use crate::canvas_path::{
    CanvasPathEllipse, append_canvas_path_bezier, append_canvas_path_ellipse,
    append_canvas_path_point, append_canvas_path_quadratic, append_canvas_path_rect,
    append_canvas_path_round_rect, move_canvas_path_to,
};
use crate::canvas_text::{
    CanvasTextSpacing, layout_canvas_text_run, parse_canvas_text_spacing,
    resolve_canvas_text_spacing,
};
use crate::native_canvas_style::{
    NativeCanvasGradient, NativeCanvasPattern, NativeCanvasStyle,
    create_native_canvas_linear_gradient, create_native_canvas_pattern,
    create_native_canvas_radial_gradient, get_native_canvas_pattern_bounds,
    get_native_canvas_style_shader,
};

/// One native canvas: its pixels and its drawing state. Every member takes `&self`, as a host
/// context is a shared object, so the state lives behind one lock.
pub(crate) struct NativeCanvas {
    glyphs: Option<HostGlyphRasterizerCapability>,
    inner: Mutex<NativeCanvasInner>,
    // The host that made the canvas, stamped on the gradients and patterns it makes.
    provider: ProviderRef,
}

struct NativeCanvasInner {
    // None once the surface is destroyed: every later call draws nothing.
    pixmap: Option<Pixmap>,
    // The current path in device pixels: each point maps through the transform when it is added.
    path: PathBuilder,
    state: NativeCanvasState,
    saved: Vec<NativeCanvasState>,
}

#[derive(Clone)]
struct NativeCanvasState {
    clip: Option<Mask>,
    composite: BlendMode,
    direction: NativeCanvasDirection,
    fill: NativeCanvasStyle,
    // The `filter` functions, applied in order to each drawing before it composites.
    filter: Vec<CanvasFilterFunction>,
    font: GlyphRasterizeOptions,
    global_alpha: f32,
    image_smoothing_enabled: bool,
    image_smoothing_quality: FilterQuality,
    letter_spacing: CanvasTextSpacing,
    line_cap: LineCap,
    line_join: LineJoin,
    line_width: f32,
    miter_limit: f32,
    stroke: NativeCanvasStyle,
    text_align: NativeCanvasTextAlign,
    text_baseline: NativeCanvasTextBaseline,
    // How `fill_text` rasterizes glyphs; `None` keeps the font-size raster drawn through the
    // transform, as a canvas that was never asked draws.
    text_raster: Option<CanvasTextRaster>,
    transform: Transform,
    word_spacing: CanvasTextSpacing,
}

// The DOM `direction`: which side `start` and `end` align to. `inherit` is `ltr`, as a canvas
// outside a document has no element to inherit from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NativeCanvasDirection {
    Ltr,
    Rtl,
}

// The DOM `textAlign` keywords; `start` and `end` resolve through the direction.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NativeCanvasTextAlign {
    Center,
    End,
    Left,
    Right,
    Start,
}

// The DOM `textBaseline` keywords. `hanging` sits on the ascent, as `top` does, since a face's
// hanging baseline is not among the glyph metrics a host lends.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NativeCanvasTextBaseline {
    Alphabetic,
    Bottom,
    Middle,
    Top,
}

/// A transparent canvas of `width`x`height` device pixels, or `None` when the rasterizer cannot
/// allocate that extent.
pub(crate) fn create_native_canvas(
    provider: &ProviderRef,
    width: u32,
    height: u32,
    glyphs: Option<HostGlyphRasterizerCapability>,
) -> Option<NativeCanvas> {
    let pixmap = Pixmap::new(width, height)?;
    return Some(NativeCanvas {
        provider: provider.clone(),
        glyphs,
        inner: Mutex::new(NativeCanvasInner {
            pixmap: Some(pixmap),
            path: PathBuilder::new(),
            state: create_native_canvas_state(),
            saved: Vec::new(),
        }),
    });
}

// One glyph's coverage as the alpha of a premultiplied pixmap; an empty glyph has no pixmap.
fn create_native_canvas_glyph_pixmap(glyph: &GlyphRasterizedBitmap) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(glyph.width, glyph.height)?;
    for (out, source) in pixmap
        .pixels_mut()
        .iter_mut()
        .zip(glyph.pixels.chunks_exact(4))
    {
        *out = ColorU8::from_rgba(0, 0, 0, source[3]).premultiply();
    }
    return Some(pixmap);
}

fn create_native_canvas_gradient_handle(
    canvas: &NativeCanvas,
    gradient: NativeCanvasGradient,
) -> CanvasGradient {
    return CanvasGradient {
        provider: canvas.provider.clone(),
        handle: Arc::new(gradient),
    };
}

// `createPattern(image, repetition)` over a copy of the image's pixels as they are now.
fn create_native_canvas_pattern_handle(
    canvas: &NativeCanvas,
    image: &HostImageSource,
    repetition: &str,
    transform: Transform,
) -> Option<CanvasPattern> {
    let pixmap = get_native_canvas_image_pixmap(image)?;
    let pattern = create_native_canvas_pattern(pixmap, repetition, transform)?;
    return Some(CanvasPattern {
        provider: canvas.provider.clone(),
        handle: Arc::new(pattern),
    });
}

// A finite axis-aligned rectangle path in user space; degenerate or non-finite rectangles draw
// nothing, as the DOM ignores them.
fn create_native_canvas_rect_path(x: f64, y: f64, width: f64, height: f64) -> Option<Path> {
    let (x, y, width, height) = (x as f32, y as f32, width as f32, height as f32);
    let rect = Rect::from_ltrb(
        x.min(x + width),
        y.min(y + height),
        x.max(x + width),
        y.max(y + height),
    )?;
    return Some(PathBuilder::from_rect(rect));
}

// The coverage of `rect` in user space, mapped to device pixels by the current transform.
fn create_native_canvas_region_mask(inner: &NativeCanvasInner, rect: Rect) -> Option<Mask> {
    let pixmap = inner.pixmap.as_ref()?;
    let mut mask = Mask::new(pixmap.width(), pixmap.height())?;
    let path = PathBuilder::from_rect(rect);
    mask.fill_path(&path, FillRule::Winding, true, inner.state.transform);
    return Some(mask);
}

fn create_native_canvas_state() -> NativeCanvasState {
    return NativeCanvasState {
        clip: None,
        composite: BlendMode::SourceOver,
        direction: NativeCanvasDirection::Ltr,
        fill: NativeCanvasStyle::Color(Color::BLACK),
        filter: Vec::new(),
        font: create_default_canvas_font(),
        global_alpha: 1.0,
        image_smoothing_enabled: true,
        image_smoothing_quality: FilterQuality::Bilinear,
        letter_spacing: CanvasTextSpacing::Pixels(0.0),
        line_cap: LineCap::Butt,
        line_join: LineJoin::Miter,
        line_width: 1.0,
        miter_limit: 10.0,
        stroke: NativeCanvasStyle::Color(Color::BLACK),
        text_align: NativeCanvasTextAlign::Start,
        text_baseline: NativeCanvasTextBaseline::Alphabetic,
        text_raster: None,
        transform: Transform::identity(),
        word_spacing: CanvasTextSpacing::Pixels(0.0),
    };
}

fn add_native_canvas_arc(canvas: &NativeCanvas, arc: [f64; 5], counterclockwise: bool) {
    let [x, y, radius, start_angle, end_angle] = arc;
    let ellipse = CanvasPathEllipse {
        x,
        y,
        radius_x: radius,
        radius_y: radius,
        rotation: 0.0,
        start_angle,
        end_angle,
        counterclockwise,
    };
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_ellipse(&mut inner.path, transform, &ellipse);
}

fn add_native_canvas_bezier_curve(canvas: &NativeCanvas, points: [f64; 6]) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_bezier(&mut inner.path, transform, points);
}

fn add_native_canvas_ellipse(canvas: &NativeCanvas, ellipse: &CanvasPathEllipse) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_ellipse(&mut inner.path, transform, ellipse);
}

fn add_native_canvas_quadratic_curve(canvas: &NativeCanvas, points: [f64; 4]) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_quadratic(&mut inner.path, transform, points);
}

fn add_native_canvas_rect(canvas: &NativeCanvas, x: f64, y: f64, width: f64, height: f64) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_rect(&mut inner.path, transform, [x, y, width, height]);
}

fn add_native_canvas_round_rect(canvas: &NativeCanvas, rect: [f64; 4], radius: f64) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_round_rect(&mut inner.path, transform, rect, radius);
}

fn begin_native_canvas_path(canvas: &NativeCanvas) {
    lock_native_canvas(canvas).path = PathBuilder::new();
}

fn clear_native_canvas_rect(canvas: &NativeCanvas, x: f64, y: f64, width: f64, height: f64) {
    let Some(path) = create_native_canvas_rect_path(x, y, width, height) else {
        return;
    };
    let mut inner = lock_native_canvas(canvas);
    let mut paint = Paint::default();
    paint.blend_mode = BlendMode::Clear;
    paint.anti_alias = true;
    let transform = inner.state.transform;
    let NativeCanvasInner { pixmap, state, .. } = &mut *inner;
    if let Some(pixmap) = pixmap.as_mut() {
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            transform,
            state.clip.as_ref(),
        );
    }
}

fn clip_native_canvas(canvas: &NativeCanvas, fill_rule: &str) {
    let rule = match fill_rule {
        "nonzero" => FillRule::Winding,
        "evenodd" => FillRule::EvenOdd,
        _ => return,
    };
    let mut inner = lock_native_canvas(canvas);
    let Some((width, height)) = inner.pixmap.as_ref().map(|p| (p.width(), p.height())) else {
        return;
    };
    let path = inner.path.clone().finish();
    let mut mask = match inner.state.clip.take() {
        Some(mask) => mask,
        None => {
            let mut mask = Mask::new(width, height).expect("mask matches the pixmap extent");
            mask.data_mut().fill(255);
            mask
        }
    };
    match path {
        Some(path) => mask.intersect_path(&path, rule, true, Transform::identity()),
        None => mask.data_mut().fill(0),
    }
    inner.state.clip = Some(mask);
}

fn close_native_canvas_path(canvas: &NativeCanvas) {
    lock_native_canvas(canvas).path.close();
}

pub(crate) fn destroy_native_canvas(canvas: &NativeCanvas) {
    lock_native_canvas(canvas).pixmap = None;
}

// `drawImage(image, dx, dy)`: the whole image at its own size.
fn draw_native_canvas_image(canvas: &NativeCanvas, image: &HostImageSource, dx: f64, dy: f64) {
    let Some(size) = get_native_canvas_image_size(image) else {
        return;
    };
    let (width, height) = (f64::from(size.0), f64::from(size.1));
    draw_native_canvas_image_region(
        canvas,
        image,
        [0.0, 0.0, width, height],
        [dx, dy, width, height],
    );
}

// `drawImage(image, sx, sy, sw, sh, dx, dy, dw, dh)`. Negative extents flip to their positive
// rectangle; the source rectangle clips to the image and the destination shrinks with it, as the
// DOM does. Only a native canvas image source draws: any other host image draws nothing.
fn draw_native_canvas_image_region(
    canvas: &NativeCanvas,
    image: &HostImageSource,
    source: [f64; 4],
    destination: [f64; 4],
) {
    if !source
        .iter()
        .chain(destination.iter())
        .all(|value| value.is_finite())
    {
        return;
    }
    let Some(image) = get_native_canvas_image_pixmap(image) else {
        return;
    };
    let [sx, sy, sw, sh] = normalize_native_canvas_rect(source);
    let [dx, dy, dw, dh] = normalize_native_canvas_rect(destination);
    if sw == 0.0 || sh == 0.0 || dw == 0.0 || dh == 0.0 {
        return;
    }
    let (scale_x, scale_y) = (dw / sw, dh / sh);
    let left = sx.max(0.0);
    let top = sy.max(0.0);
    let right = (sx + sw).min(f64::from(image.width()));
    let bottom = (sy + sh).min(f64::from(image.height()));
    if right <= left || bottom <= top {
        return;
    }
    let Some(path) = create_native_canvas_rect_path(
        dx + (left - sx) * scale_x,
        dy + (top - sy) * scale_y,
        (right - left) * scale_x,
        (bottom - top) * scale_y,
    ) else {
        return;
    };
    let image_transform = Transform::from_row(
        scale_x as f32,
        0.0,
        0.0,
        scale_y as f32,
        (dx - sx * scale_x) as f32,
        (dy - sy * scale_y) as f32,
    );
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    let quality =
        resolve_native_canvas_image_quality(&inner.state, transform.pre_concat(image_transform));
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.shader = Pattern::new(
        image.as_ref(),
        SpreadMode::Pad,
        quality,
        inner.state.global_alpha,
        image_transform,
    );
    paint_native_canvas(&mut inner, None, |pixmap, blend_mode, mask| {
        paint.blend_mode = blend_mode;
        pixmap.fill_path(&path, &paint, FillRule::Winding, transform, mask);
    });
}

// Fills the current path, already in device pixels, under the fill rule; an unknown rule fills
// nothing, as the DOM rejects it.
fn fill_native_canvas(canvas: &NativeCanvas, fill_rule: &str) {
    let rule = match fill_rule {
        "nonzero" => FillRule::Winding,
        "evenodd" => FillRule::EvenOdd,
        _ => return,
    };
    let mut inner = lock_native_canvas(canvas);
    let Some(path) = inner.path.clone().finish() else {
        return;
    };
    let style = inner.state.fill.clone();
    let transform = inner.state.transform;
    paint_native_canvas_style(&mut inner, &style, transform, |pixmap, paint, mask| {
        pixmap.fill_path(&path, paint, rule, Transform::identity(), mask);
    });
}

// `fill_text` under a requested text raster and a transform that scales both axes alike: each glyph
// rasterizes at its device size and is copied unresampled onto the device pixel grid. The baseline
// sits on a whole device row; each pen sits on a whole column, or, with fractional positioning, at
// its whole-column floor with the fraction rasterized into the glyph.
// flight-lint: allow(f64) the fill_text origin is the DOM's f64 user-space coordinate
fn fill_native_canvas_device_text(
    canvas: &NativeCanvas,
    state: &NativeCanvasState,
    raster: CanvasTextRaster,
    scale: f32,
    text: &str,
    x: f64,
    y: f64,
) {
    let mut font = state.font.clone();
    font.antialiasing = Some(raster.antialiasing);
    font.font_size = state.font.font_size * scale;
    font.hinting = Some(raster.hinting);
    let device_glyphs = rasterize_native_canvas_text(canvas, &font, text);
    if device_glyphs.is_empty() {
        return;
    }
    // Layout runs in user space, so spacing and alignment read as they do without a raster.
    let glyphs: Vec<(char, GlyphRasterizedBitmap)> = device_glyphs
        .iter()
        .map(|(character, glyph)| {
            let mut logical = glyph.clone();
            logical.advance = glyph.advance / scale;
            return (*character, logical);
        })
        .collect();
    let mut pens = Vec::new();
    let width = layout_native_canvas_text(&mut pens, state, &glyphs);
    let start_x = x as f32 + resolve_native_canvas_text_align_offset(state, width);
    let baseline_y = y as f32 + resolve_native_canvas_baseline_offset(canvas, state);
    let device_baseline = (state.transform.ty + baseline_y * scale).round();
    let inner = lock_native_canvas(canvas);
    let Some(mut coverage) = inner
        .pixmap
        .as_ref()
        .and_then(|pixmap| Pixmap::new(pixmap.width(), pixmap.height()))
    else {
        return;
    };
    drop(inner);
    for ((character, glyph), pen) in device_glyphs.iter().zip(&pens) {
        let device_pen = state.transform.tx + (start_x + pen) * scale;
        let (column, fraction) = if raster.fractional_positioning {
            let column = device_pen.floor();
            (column, device_pen - column)
        } else {
            (device_pen.round(), 0.0)
        };
        let shifted;
        let glyph = if fraction > 0.0 && fraction < 1.0 {
            let mut offset_font = font.clone();
            offset_font.subpixel_offset_x = Some(fraction);
            let Some(shifted_glyph) = canvas
                .glyphs
                .as_ref()
                .and_then(|glyphs| (glyphs.rasterize)(u32::from(*character), &offset_font))
            else {
                continue;
            };
            shifted = shifted_glyph;
            &shifted
        } else {
            glyph
        };
        if let Some(glyph_pixmap) = create_native_canvas_glyph_pixmap(glyph) {
            let transform = Transform::from_translate(
                column + glyph.bearing_x as f32,
                device_baseline - glyph.bearing_y as f32,
            );
            let paint = PixmapPaint {
                opacity: 1.0,
                blend_mode: BlendMode::SourceOver,
                quality: FilterQuality::Nearest,
            };
            coverage.draw_pixmap(0, 0, glyph_pixmap.as_ref(), &paint, transform, None);
        }
    }
    let coverage = Mask::from_pixmap(coverage.as_ref(), MaskType::Alpha);
    let mut inner = lock_native_canvas(canvas);
    paint_native_canvas_style(
        &mut inner,
        &state.fill,
        state.transform,
        |pixmap, paint, mask| {
            let mask = intersect_native_canvas_masks(mask, Some(&coverage));
            let Some(bounds) =
                Rect::from_xywh(0.0, 0.0, pixmap.width() as f32, pixmap.height() as f32)
            else {
                return;
            };
            pixmap.fill_rect(bounds, paint, Transform::identity(), mask.as_deref());
        },
    );
}

fn fill_native_canvas_rect(canvas: &NativeCanvas, x: f64, y: f64, width: f64, height: f64) {
    let Some(path) = create_native_canvas_rect_path(x, y, width, height) else {
        return;
    };
    let mut inner = lock_native_canvas(canvas);
    let style = inner.state.fill.clone();
    let transform = inner.state.transform;
    paint_native_canvas_style(
        &mut inner,
        &style,
        Transform::identity(),
        |pixmap, paint, mask| {
            pixmap.fill_path(&path, paint, FillRule::Winding, transform, mask);
        },
    );
}

fn fill_native_canvas_text(canvas: &NativeCanvas, text: &str, x: f64, y: f64) {
    if !(x.is_finite() && y.is_finite()) {
        return;
    }
    let state = lock_native_canvas(canvas).state.clone();
    if let Some(raster) = state.text_raster
        && let Some(scale) = get_native_canvas_uniform_scale(state.transform)
    {
        fill_native_canvas_device_text(canvas, &state, raster, scale, text, x, y);
        return;
    }
    let mut font = state.font.clone();
    if let Some(raster) = state.text_raster {
        font.antialiasing = Some(raster.antialiasing);
        font.hinting = Some(raster.hinting);
    }
    let glyphs = rasterize_native_canvas_text(canvas, &font, text);
    if glyphs.is_empty() {
        return;
    }
    let mut pens = Vec::new();
    let width = layout_native_canvas_text(&mut pens, &state, &glyphs);
    let start_x = x as f32 + resolve_native_canvas_text_align_offset(&state, width);
    let baseline_y = y as f32 + resolve_native_canvas_baseline_offset(canvas, &state);
    let mut inner = lock_native_canvas(canvas);
    let Some(mut coverage) = inner
        .pixmap
        .as_ref()
        .and_then(|pixmap| Pixmap::new(pixmap.width(), pixmap.height()))
    else {
        return;
    };
    for ((_, glyph), pen) in glyphs.iter().zip(&pens) {
        if let Some(glyph_pixmap) = create_native_canvas_glyph_pixmap(glyph) {
            let transform = state.transform.pre_translate(
                start_x + pen + glyph.bearing_x as f32,
                baseline_y - glyph.bearing_y as f32,
            );
            let paint = PixmapPaint {
                opacity: 1.0,
                blend_mode: BlendMode::SourceOver,
                quality: if is_native_canvas_pixel_aligned(transform) {
                    FilterQuality::Nearest
                } else {
                    FilterQuality::Bilinear
                },
            };
            coverage.draw_pixmap(0, 0, glyph_pixmap.as_ref(), &paint, transform, None);
        }
    }
    let coverage = Mask::from_pixmap(coverage.as_ref(), MaskType::Alpha);
    paint_native_canvas_style(
        &mut inner,
        &state.fill,
        state.transform,
        |pixmap, paint, mask| {
            let mask = intersect_native_canvas_masks(mask, Some(&coverage));
            let Some(bounds) =
                Rect::from_xywh(0.0, 0.0, pixmap.width() as f32, pixmap.height() as f32)
            else {
                return;
            };
            pixmap.fill_rect(bounds, paint, Transform::identity(), mask.as_deref());
        },
    );
}

// The backing store's extent in device pixels, zero once destroyed.
pub(crate) fn get_native_canvas_extent(canvas: &NativeCanvas) -> (u32, u32) {
    let inner = lock_native_canvas(canvas);
    return inner
        .pixmap
        .as_ref()
        .map_or((0, 0), |pixmap| (pixmap.width(), pixmap.height()));
}

// The canvas font's ascent and descent from the glyph capability, when it measures them.
fn get_native_canvas_font_metrics(
    canvas: &NativeCanvas,
    state: &NativeCanvasState,
) -> Option<GlyphMetrics> {
    let measure_metrics = canvas.glyphs.as_ref()?.measure_metrics.as_ref()?;
    return measure_metrics(&state.font);
}

// How far a glyph's ink reaches above and below the baseline: the rows with any coverage, not the
// bitmap's padded extent. An inkless glyph has none.
fn get_native_canvas_glyph_ink_rows(glyph: &GlyphRasterizedBitmap) -> Option<(f32, f32)> {
    let stride = glyph.width as usize * 4;
    if stride == 0 {
        return None;
    }
    let inked = |row: &[u8]| row.chunks_exact(4).any(|pixel| pixel[3] != 0);
    let rows: Vec<&[u8]> = glyph.pixels.chunks_exact(stride).collect();
    let first = rows.iter().position(|row| inked(row))?;
    let last = rows.iter().rposition(|row| inked(row))?;
    let top = glyph.bearing_y as f32 - first as f32;
    let bottom = (last + 1) as f32 - glyph.bearing_y as f32;
    return Some((top, bottom));
}

// The native gradient behind a gradient handle, when a native canvas made it.
fn get_native_canvas_gradient(gradient: &CanvasGradient) -> Option<Arc<NativeCanvasGradient>> {
    let handle: Arc<dyn Any + Send + Sync> = gradient.handle.clone();
    return handle.downcast::<NativeCanvasGradient>().ok();
}

/// The native canvas behind an image source, when the source is one.
pub(crate) fn get_native_canvas_image_canvas(image: &HostImageSource) -> Option<Arc<NativeCanvas>> {
    return image.handle.clone().downcast::<NativeCanvas>().ok();
}

// `getImageData`: straight-alpha RGBA rows of the rectangle, transparent off the canvas.
fn get_native_canvas_image_data(
    out: &mut Vec<u8>,
    canvas: &NativeCanvas,
    origin: (i32, i32),
    width: u32,
    height: u32,
) -> bool {
    let Some(length) = (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4))
    else {
        return false;
    };
    if length == 0 {
        return false;
    }
    let inner = lock_native_canvas(canvas);
    let Some(pixmap) = inner.pixmap.as_ref() else {
        return false;
    };
    out.clear();
    out.resize(length, 0);
    for row in 0..height {
        let Some(y) = to_native_canvas_index(i64::from(origin.1) + i64::from(row), pixmap.height())
        else {
            continue;
        };
        for column in 0..width {
            let x = i64::from(origin.0) + i64::from(column);
            let Some(x) = to_native_canvas_index(x, pixmap.width()) else {
                continue;
            };
            let color = pixmap.pixels()[y * pixmap.width() as usize + x].demultiply();
            let at = (row as usize * width as usize + column as usize) * 4;
            out[at..at + 4].copy_from_slice(&[
                color.red(),
                color.green(),
                color.blue(),
                color.alpha(),
            ]);
        }
    }
    return true;
}

// A copy of an image source's pixels, taken under the source's own lock and released before the
// destination locks, so a canvas can draw itself.
fn get_native_canvas_image_pixmap(image: &HostImageSource) -> Option<Pixmap> {
    let canvas = get_native_canvas_image_canvas(image)?;
    return lock_native_canvas(&canvas).pixmap.clone();
}

fn get_native_canvas_image_size(image: &HostImageSource) -> Option<(u32, u32)> {
    let canvas = get_native_canvas_image_canvas(image)?;
    let inner = lock_native_canvas(&canvas);
    let pixmap = inner.pixmap.as_ref()?;
    return Some((pixmap.width(), pixmap.height()));
}

// The native pattern behind a pattern handle, when a native canvas made it.
fn get_native_canvas_pattern(pattern: &CanvasPattern) -> Option<Arc<NativeCanvasPattern>> {
    return pattern
        .handle
        .clone()
        .downcast::<NativeCanvasPattern>()
        .ok();
}

fn get_native_canvas_transform(canvas: &NativeCanvas) -> CanvasTransform {
    let transform = lock_native_canvas(canvas).state.transform;
    return CanvasTransform {
        a: f64::from(transform.sx),
        b: f64::from(transform.ky),
        c: f64::from(transform.kx),
        d: f64::from(transform.sy),
        e: f64::from(transform.tx),
        f: f64::from(transform.ty),
    };
}

// The scale of a transform that scales both axes alike and does not rotate or skew, the one form
// under which a glyph rasterized at its device size lands on the device grid.
fn get_native_canvas_uniform_scale(transform: Transform) -> Option<f32> {
    if transform.kx != 0.0 || transform.ky != 0.0 || transform.sx != transform.sy {
        return None;
    }
    return (transform.sx > 0.0 && transform.sx.is_finite()).then_some(transform.sx);
}

// The product of two coverage masks; borrowed when only one is present.
fn intersect_native_canvas_masks<'a>(
    first: Option<&'a Mask>,
    second: Option<&'a Mask>,
) -> Option<Cow<'a, Mask>> {
    return match (first, second) {
        (None, None) => None,
        (Some(mask), None) | (None, Some(mask)) => Some(Cow::Borrowed(mask)),
        (Some(first), Some(second)) => {
            let mut product = first.clone();
            for (out, other) in product.data_mut().iter_mut().zip(second.data()) {
                *out = ((u16::from(*out) * u16::from(*other) + 127) / 255) as u8;
            }
            Some(Cow::Owned(product))
        }
    };
}

// The operators that also clear the canvas outside what they draw, as the DOM composites a
// drawing's whole-canvas image: with nothing drawn, these still change the destination.
fn is_native_canvas_composite_unbounded(blend_mode: BlendMode) -> bool {
    return matches!(
        blend_mode,
        BlendMode::Source
            | BlendMode::SourceIn
            | BlendMode::SourceOut
            | BlendMode::DestinationIn
            | BlendMode::DestinationAtop
    );
}

// Whether a transform only moves by whole device pixels, so a glyph bitmap copies unfiltered.
fn is_native_canvas_pixel_aligned(transform: Transform) -> bool {
    return transform.is_translate() && transform.tx.fract() == 0.0 && transform.ty.fract() == 0.0;
}

// Lays the glyphs out under the current spacing; see `layout_canvas_text_run`.
fn layout_native_canvas_text(
    out: &mut Vec<f32>,
    state: &NativeCanvasState,
    glyphs: &[(char, GlyphRasterizedBitmap)],
) -> f32 {
    let size = state.font.font_size;
    let letter = resolve_canvas_text_spacing(state.letter_spacing, size);
    let word = resolve_canvas_text_spacing(state.word_spacing, size);
    let run: Vec<(char, f32)> = glyphs
        .iter()
        .map(|(character, glyph)| (*character, glyph.advance))
        .collect();
    return layout_canvas_text_run(out, &run, letter, word);
}

fn line_native_canvas_to(canvas: &NativeCanvas, x: f64, y: f64) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_point(&mut inner.path, transform, x, y);
}

fn lock_native_canvas(canvas: &NativeCanvas) -> MutexGuard<'_, NativeCanvasInner> {
    return canvas.inner.lock().unwrap_or_else(PoisonError::into_inner);
}

// `measureText`: the advance with spacing, and the ink and font extents measured from the line the
// current `textBaseline` names. A run with no ink has zero ink extents, and a face without
// metrics zero font extents.
fn measure_native_canvas_text(canvas: &NativeCanvas, text: &str) -> CanvasTextMetrics {
    let state = lock_native_canvas(canvas).state.clone();
    let glyphs = rasterize_native_canvas_text(canvas, &state.font, text);
    let mut pens = Vec::new();
    let width = layout_native_canvas_text(&mut pens, &state, &glyphs);
    let offset = resolve_native_canvas_baseline_offset(canvas, &state);
    let inked = glyphs
        .iter()
        .filter_map(|(_, glyph)| get_native_canvas_glyph_ink_rows(glyph));
    let (ink_ascent, ink_descent) = inked.fold((None, None), |(ascent, descent), (top, bottom)| {
        return (
            Some(ascent.map_or(top, |ascent: f32| ascent.max(top))),
            Some(descent.map_or(bottom, |descent: f32| descent.max(bottom))),
        );
    });
    let (font_ascent, font_descent) = match get_native_canvas_font_metrics(canvas, &state) {
        Some(metrics) => (metrics.ascent - offset, metrics.descent + offset),
        None => (0.0, 0.0),
    };
    return CanvasTextMetrics {
        actual_bounding_box_ascent: ink_ascent.map_or(0.0, |ascent| ascent - offset),
        actual_bounding_box_descent: ink_descent.map_or(0.0, |descent| descent + offset),
        font_bounding_box_ascent: font_ascent,
        font_bounding_box_descent: font_descent,
        width,
    };
}

fn move_native_canvas_to(canvas: &NativeCanvas, x: f64, y: f64) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    move_canvas_path_to(&mut inner.path, transform, x, y);
}

fn multiply_native_canvas_transform(canvas: &NativeCanvas, matrix: [f64; 6]) {
    if matrix.iter().all(|value| value.is_finite()) {
        let [a, b, c, d, e, f] = matrix.map(|value| value as f32);
        let mut inner = lock_native_canvas(canvas);
        inner.state.transform = inner
            .state
            .transform
            .pre_concat(Transform::from_row(a, b, c, d, e, f));
    }
}

// `[x, y, width, height]` with negative extents flipped to the same rectangle's positive form.
fn normalize_native_canvas_rect(rect: [f64; 4]) -> [f64; 4] {
    let [x, y, width, height] = rect;
    return [
        x.min(x + width),
        y.min(y + height),
        width.abs(),
        height.abs(),
    ];
}

// Draws one operation under the current filter and compositing, limited to `region` when there is
// one. An unfiltered drawing under a bounded operator draws straight into the canvas. Otherwise it
// draws into a transparent layer, which is filtered and then composites over the canvas inside the
// clip; an unbounded operator composites the layer over the whole canvas.
fn paint_native_canvas(
    inner: &mut NativeCanvasInner,
    region: Option<&Mask>,
    draw: impl FnOnce(&mut Pixmap, BlendMode, Option<&Mask>),
) {
    let NativeCanvasInner { pixmap, state, .. } = inner;
    let Some(pixmap) = pixmap.as_mut() else {
        return;
    };
    let unbounded = is_native_canvas_composite_unbounded(state.composite);
    if !unbounded && state.filter.is_empty() {
        let mask = intersect_native_canvas_masks(state.clip.as_ref(), region);
        draw(pixmap, state.composite, mask.as_deref());
        return;
    }
    let Some(mut layer) = Pixmap::new(pixmap.width(), pixmap.height()) else {
        return;
    };
    draw(&mut layer, BlendMode::SourceOver, region);
    let (width, height) = (layer.width(), layer.height());
    apply_canvas_filter(layer.pixels_mut(), width, height, &state.filter);
    let paint = PixmapPaint {
        opacity: 1.0,
        blend_mode: state.composite,
        quality: FilterQuality::Nearest,
    };
    if !unbounded {
        let clip = state.clip.as_ref();
        pixmap.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), clip);
        return;
    }
    let before = state.clip.as_ref().map(|_| pixmap.clone());
    pixmap.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), None);
    if let (Some(before), Some(clip)) = (before, state.clip.as_ref()) {
        restore_native_canvas_outside_clip(pixmap, &before, clip);
    }
}

// Paints with a fill or stroke style: `draw` gets the paint, whose shader maps user space by
// `shader_transform` (the part of the current transform the draw call does not apply itself),
// and the mask to draw through. A pattern that does not repeat both ways paints only over its
// image's extent along those axes, and a style that paints nothing draws nothing.
fn paint_native_canvas_style(
    inner: &mut NativeCanvasInner,
    style: &NativeCanvasStyle,
    shader_transform: Transform,
    draw: impl FnOnce(&mut Pixmap, &Paint, Option<&Mask>),
) {
    let quality = resolve_native_canvas_image_quality(&inner.state, inner.state.transform);
    let opacity = inner.state.global_alpha;
    let Some(shader) = get_native_canvas_style_shader(style, opacity, quality, shader_transform)
    else {
        return;
    };
    let region = match style {
        NativeCanvasStyle::Pattern(pattern) => get_native_canvas_pattern_bounds(pattern)
            .and_then(|bounds| create_native_canvas_region_mask(inner, bounds)),
        _ => None,
    };
    let mut paint = Paint::default();
    paint.shader = shader;
    paint.anti_alias = true;
    paint_native_canvas(inner, region.as_ref(), |pixmap, blend_mode, mask| {
        paint.blend_mode = blend_mode;
        draw(pixmap, &paint, mask);
    });
}

// The DOM `globalCompositeOperation` keywords; `lighter` adds and `copy` replaces.
fn parse_native_canvas_composite(operation: &str) -> Option<BlendMode> {
    return Some(match operation {
        "color" => BlendMode::Color,
        "color-burn" => BlendMode::ColorBurn,
        "color-dodge" => BlendMode::ColorDodge,
        "copy" => BlendMode::Source,
        "darken" => BlendMode::Darken,
        "destination-atop" => BlendMode::DestinationAtop,
        "destination-in" => BlendMode::DestinationIn,
        "destination-out" => BlendMode::DestinationOut,
        "destination-over" => BlendMode::DestinationOver,
        "difference" => BlendMode::Difference,
        "exclusion" => BlendMode::Exclusion,
        "hard-light" => BlendMode::HardLight,
        "hue" => BlendMode::Hue,
        "lighten" => BlendMode::Lighten,
        "lighter" => BlendMode::Plus,
        "luminosity" => BlendMode::Luminosity,
        "multiply" => BlendMode::Multiply,
        "overlay" => BlendMode::Overlay,
        "saturation" => BlendMode::Saturation,
        "screen" => BlendMode::Screen,
        "soft-light" => BlendMode::SoftLight,
        "source-atop" => BlendMode::SourceAtop,
        "source-in" => BlendMode::SourceIn,
        "source-out" => BlendMode::SourceOut,
        "source-over" => BlendMode::SourceOver,
        "xor" => BlendMode::Xor,
        _ => return None,
    });
}

// `putImageData`: replaces device pixels with straight-alpha RGBA rows, ignoring transform, alpha,
// compositing and clip. Data whose length is not `width * height * 4` writes nothing.
fn put_native_canvas_image_data(
    canvas: &NativeCanvas,
    data: &[u8],
    extent: (u32, u32),
    origin: (i32, i32),
) {
    let (width, height) = extent;
    let length = (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4));
    if length != Some(data.len()) {
        return;
    }
    let mut inner = lock_native_canvas(canvas);
    let Some(pixmap) = inner.pixmap.as_mut() else {
        return;
    };
    let (canvas_width, canvas_height) = (pixmap.width(), pixmap.height());
    let pixels = pixmap.pixels_mut();
    for row in 0..height {
        let y = i64::from(origin.1) + i64::from(row);
        let Some(y) = to_native_canvas_index(y, canvas_height) else {
            continue;
        };
        for column in 0..width {
            let x = i64::from(origin.0) + i64::from(column);
            let Some(x) = to_native_canvas_index(x, canvas_width) else {
                continue;
            };
            let at = (row as usize * width as usize + column as usize) * 4;
            let color = ColorU8::from_rgba(data[at], data[at + 1], data[at + 2], data[at + 3]);
            pixels[y * canvas_width as usize + x] = color.premultiply();
        }
    }
}

// The glyphs of `text` in the canvas font with the scalar each draws, one per Unicode scalar the
// face maps. The host capability is called without the canvas lock held.
fn rasterize_native_canvas_text(
    canvas: &NativeCanvas,
    font: &GlyphRasterizeOptions,
    text: &str,
) -> Vec<(char, GlyphRasterizedBitmap)> {
    let Some(glyphs) = canvas.glyphs.as_ref() else {
        return Vec::new();
    };
    return text
        .chars()
        .filter_map(|character| {
            let glyph = (glyphs.rasterize)(u32::from(character), font)?;
            return Some((character, glyph));
        })
        .filter(|(_, glyph)| glyph.advance.is_finite())
        .collect();
}

/// Copies the pixels as straight-alpha RGBA rows into `out` and returns the extent, or `None`
/// once destroyed.
pub(crate) fn read_native_canvas_pixels(
    out: &mut Vec<u8>,
    canvas: &NativeCanvas,
) -> Option<(u32, u32)> {
    let inner = lock_native_canvas(canvas);
    let pixmap = inner.pixmap.as_ref()?;
    out.clear();
    out.reserve(pixmap.pixels().len() * 4);
    for pixel in pixmap.pixels() {
        let color = pixel.demultiply();
        out.extend_from_slice(&[color.red(), color.green(), color.blue(), color.alpha()]);
    }
    return Some((pixmap.width(), pixmap.height()));
}

// How far the alphabetic baseline sits below the y a `fillText` names, from the face's metrics.
fn resolve_native_canvas_baseline_offset(canvas: &NativeCanvas, state: &NativeCanvasState) -> f32 {
    if state.text_baseline == NativeCanvasTextBaseline::Alphabetic {
        return 0.0;
    }
    let Some(metrics) = get_native_canvas_font_metrics(canvas, state) else {
        return 0.0;
    };
    return match state.text_baseline {
        NativeCanvasTextBaseline::Alphabetic => 0.0,
        NativeCanvasTextBaseline::Bottom => -metrics.descent,
        NativeCanvasTextBaseline::Middle => (metrics.ascent - metrics.descent) / 2.0,
        NativeCanvasTextBaseline::Top => metrics.ascent,
    };
}

// The sampling an image draw uses: unfiltered when smoothing is off or the image lands on whole
// device pixels at its own size, otherwise the `imageSmoothingQuality` filter.
fn resolve_native_canvas_image_quality(
    state: &NativeCanvasState,
    transform: Transform,
) -> FilterQuality {
    if !state.image_smoothing_enabled || is_native_canvas_pixel_aligned(transform) {
        return FilterQuality::Nearest;
    }
    return state.image_smoothing_quality;
}

// Where a run of `width` starts relative to the x a `fillText` names.
fn resolve_native_canvas_text_align_offset(state: &NativeCanvasState, width: f32) -> f32 {
    let rtl = state.direction == NativeCanvasDirection::Rtl;
    return match state.text_align {
        NativeCanvasTextAlign::Center => -width / 2.0,
        NativeCanvasTextAlign::End if rtl => 0.0,
        NativeCanvasTextAlign::Start if rtl => -width,
        NativeCanvasTextAlign::End | NativeCanvasTextAlign::Right => -width,
        NativeCanvasTextAlign::Left | NativeCanvasTextAlign::Start => 0.0,
    };
}

fn restore_native_canvas(canvas: &NativeCanvas) {
    let mut inner = lock_native_canvas(canvas);
    if let Some(state) = inner.saved.pop() {
        inner.state = state;
    }
}

// Blends each pixel back toward its value before a draw by the clip's coverage. A mask passed to
// the rasterizer scales the source instead, which for an unbounded operator would still clear
// the destination outside the clip.
fn restore_native_canvas_outside_clip(pixmap: &mut Pixmap, before: &Pixmap, clip: &Mask) {
    let pixels = pixmap.pixels_mut().iter_mut();
    for ((pixel, previous), coverage) in pixels.zip(before.pixels()).zip(clip.data()) {
        let coverage = u32::from(*coverage);
        if coverage == 255 {
            continue;
        }
        let blend = |drawn: u8, kept: u8| -> u8 {
            let (drawn, kept) = (u32::from(drawn), u32::from(kept));
            return ((drawn * coverage + kept * (255 - coverage) + 127) / 255) as u8;
        };
        let blended = PremultipliedColorU8::from_rgba(
            blend(pixel.red(), previous.red()),
            blend(pixel.green(), previous.green()),
            blend(pixel.blue(), previous.blue()),
            blend(pixel.alpha(), previous.alpha()),
        );
        *pixel = blended.unwrap_or(*previous);
    }
}

fn save_native_canvas(canvas: &NativeCanvas) {
    let mut inner = lock_native_canvas(canvas);
    let state = inner.state.clone();
    inner.saved.push(state);
}

fn set_native_canvas_composite(canvas: &NativeCanvas, operation: &str) {
    if let Some(blend_mode) = parse_native_canvas_composite(operation) {
        lock_native_canvas(canvas).state.composite = blend_mode;
    }
}

fn set_native_canvas_direction(canvas: &NativeCanvas, direction: &str) {
    let direction = match direction {
        "inherit" | "ltr" => NativeCanvasDirection::Ltr,
        "rtl" => NativeCanvasDirection::Rtl,
        _ => return,
    };
    lock_native_canvas(canvas).state.direction = direction;
}

fn set_native_canvas_fill_style(canvas: &NativeCanvas, style: &str) {
    if let Some(color) = parse_canvas_color(style) {
        lock_native_canvas(canvas).state.fill = NativeCanvasStyle::Color(color);
    }
}

fn set_native_canvas_fill_style_gradient(canvas: &NativeCanvas, gradient: &CanvasGradient) {
    if let Some(gradient) = get_native_canvas_gradient(gradient) {
        lock_native_canvas(canvas).state.fill = NativeCanvasStyle::Gradient(gradient);
    }
}

fn set_native_canvas_fill_style_pattern(canvas: &NativeCanvas, pattern: &CanvasPattern) {
    if let Some(pattern) = get_native_canvas_pattern(pattern) {
        lock_native_canvas(canvas).state.fill = NativeCanvasStyle::Pattern(pattern);
    }
}

// `filter = value`: an unparseable value keeps the previous filter.
fn set_native_canvas_filter(canvas: &NativeCanvas, filter: &str) {
    if let Some(functions) = parse_canvas_filter(filter) {
        lock_native_canvas(canvas).state.filter = functions;
    }
}

fn set_native_canvas_font(canvas: &NativeCanvas, font: &str) {
    if let Some(font) = parse_canvas_font(font) {
        lock_native_canvas(canvas).state.font = font;
    }
}

fn set_native_canvas_global_alpha(canvas: &NativeCanvas, alpha: f32) {
    if alpha.is_finite() && (0.0..=1.0).contains(&alpha) {
        lock_native_canvas(canvas).state.global_alpha = alpha;
    }
}

fn set_native_canvas_image_smoothing_enabled(canvas: &NativeCanvas, enabled: bool) {
    lock_native_canvas(canvas).state.image_smoothing_enabled = enabled;
}

// `low` and `medium` filter bilinearly and `high` bicubically.
fn set_native_canvas_image_smoothing_quality(canvas: &NativeCanvas, quality: &str) {
    let quality = match quality {
        "high" => FilterQuality::Bicubic,
        "low" | "medium" => FilterQuality::Bilinear,
        _ => return,
    };
    lock_native_canvas(canvas).state.image_smoothing_quality = quality;
}

fn set_native_canvas_letter_spacing(canvas: &NativeCanvas, spacing: &str) {
    if let Some(spacing) = parse_canvas_text_spacing(spacing) {
        lock_native_canvas(canvas).state.letter_spacing = spacing;
    }
}

fn set_native_canvas_line_cap(canvas: &NativeCanvas, cap: &str) {
    let cap = match cap {
        "butt" => LineCap::Butt,
        "round" => LineCap::Round,
        "square" => LineCap::Square,
        _ => return,
    };
    lock_native_canvas(canvas).state.line_cap = cap;
}

fn set_native_canvas_line_join(canvas: &NativeCanvas, join: &str) {
    let join = match join {
        "bevel" => LineJoin::Bevel,
        "miter" => LineJoin::Miter,
        "round" => LineJoin::Round,
        _ => return,
    };
    lock_native_canvas(canvas).state.line_join = join;
}

fn set_native_canvas_line_width(canvas: &NativeCanvas, width: f64) {
    if width.is_finite() && width > 0.0 {
        lock_native_canvas(canvas).state.line_width = width as f32;
    }
}

fn set_native_canvas_miter_limit(canvas: &NativeCanvas, limit: f64) {
    if limit.is_finite() && limit > 0.0 {
        lock_native_canvas(canvas).state.miter_limit = limit as f32;
    }
}

fn set_native_canvas_stroke_style(canvas: &NativeCanvas, style: &str) {
    if let Some(color) = parse_canvas_color(style) {
        lock_native_canvas(canvas).state.stroke = NativeCanvasStyle::Color(color);
    }
}

fn set_native_canvas_stroke_style_gradient(canvas: &NativeCanvas, gradient: &CanvasGradient) {
    if let Some(gradient) = get_native_canvas_gradient(gradient) {
        lock_native_canvas(canvas).state.stroke = NativeCanvasStyle::Gradient(gradient);
    }
}

fn set_native_canvas_stroke_style_pattern(canvas: &NativeCanvas, pattern: &CanvasPattern) {
    if let Some(pattern) = get_native_canvas_pattern(pattern) {
        lock_native_canvas(canvas).state.stroke = NativeCanvasStyle::Pattern(pattern);
    }
}

fn set_native_canvas_text_align(canvas: &NativeCanvas, align: &str) {
    let align = match align {
        "center" => NativeCanvasTextAlign::Center,
        "end" => NativeCanvasTextAlign::End,
        "left" => NativeCanvasTextAlign::Left,
        "right" => NativeCanvasTextAlign::Right,
        "start" => NativeCanvasTextAlign::Start,
        _ => return,
    };
    lock_native_canvas(canvas).state.text_align = align;
}

fn set_native_canvas_text_baseline(canvas: &NativeCanvas, baseline: &str) {
    let baseline = match baseline {
        "alphabetic" => NativeCanvasTextBaseline::Alphabetic,
        "bottom" | "ideographic" => NativeCanvasTextBaseline::Bottom,
        "middle" => NativeCanvasTextBaseline::Middle,
        "top" | "hanging" => NativeCanvasTextBaseline::Top,
        _ => return,
    };
    lock_native_canvas(canvas).state.text_baseline = baseline;
}

/// Frees the backing store; the canvas then draws and reads nothing.
/// Sets how the canvas's later `fill_text` calls rasterize glyphs; part of the saved state.
pub(crate) fn set_native_canvas_text_raster(canvas: &NativeCanvas, raster: &CanvasTextRaster) {
    lock_native_canvas(canvas).state.text_raster = Some(*raster);
}

fn set_native_canvas_transform(canvas: &NativeCanvas, matrix: [f64; 6]) {
    if matrix.iter().all(|value| value.is_finite()) {
        let [a, b, c, d, e, f] = matrix.map(|value| value as f32);
        lock_native_canvas(canvas).state.transform = Transform::from_row(a, b, c, d, e, f);
    }
}

fn set_native_canvas_word_spacing(canvas: &NativeCanvas, spacing: &str) {
    if let Some(spacing) = parse_canvas_text_spacing(spacing) {
        lock_native_canvas(canvas).state.word_spacing = spacing;
    }
}

// The device-space path maps back into the current user space, so the line width, caps and joins
// are in user units and the transform at stroke time widens them; a singular transform strokes
// nothing.
fn stroke_native_canvas(canvas: &NativeCanvas) {
    let mut inner = lock_native_canvas(canvas);
    let Some(inverse) = inner.state.transform.invert() else {
        return;
    };
    if let Some(path) = inner
        .path
        .clone()
        .finish()
        .and_then(|path| path.transform(inverse))
    {
        stroke_native_canvas_path(&mut inner, &path);
    }
}

fn stroke_native_canvas_path(inner: &mut NativeCanvasInner, path: &Path) {
    if !(inner.state.line_width.is_finite() && inner.state.line_width > 0.0) {
        return;
    }
    let style = inner.state.stroke.clone();
    let stroke = Stroke {
        width: inner.state.line_width,
        miter_limit: inner.state.miter_limit,
        line_cap: inner.state.line_cap,
        line_join: inner.state.line_join,
        dash: None,
    };
    let transform = inner.state.transform;
    paint_native_canvas_style(
        inner,
        &style,
        Transform::identity(),
        |pixmap, paint, mask| {
            pixmap.stroke_path(path, paint, &stroke, transform, mask);
        },
    );
}

fn stroke_native_canvas_rect(canvas: &NativeCanvas, x: f64, y: f64, width: f64, height: f64) {
    let (x, y, width, height) = (x as f32, y as f32, width as f32, height as f32);
    let mut builder = PathBuilder::new();
    builder.move_to(x, y);
    builder.line_to(x + width, y);
    builder.line_to(x + width, y + height);
    builder.line_to(x, y + height);
    builder.close();
    if let Some(path) = builder.finish() {
        stroke_native_canvas_path(&mut lock_native_canvas(canvas), &path);
    }
}

// A coordinate as an index into an extent, or `None` off its edge.
fn to_native_canvas_index(value: i64, extent: u32) -> Option<usize> {
    if value < 0 || value >= i64::from(extent) {
        return None;
    }
    return Some(value as usize);
}

impl Canvas2DContext for NativeCanvas {
    fn create_linear_gradient(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> CanvasGradient {
        let gradient = create_native_canvas_linear_gradient([x0, y0, x1, y1]);
        return create_native_canvas_gradient_handle(self, gradient);
    }

    fn create_pattern(&self, image: &HostImageSource, repetition: &str) -> Option<CanvasPattern> {
        return create_native_canvas_pattern_handle(self, image, repetition, Transform::identity());
    }

    fn create_radial_gradient(
        &self,
        x0: f64,
        y0: f64,
        r0: f64,
        x1: f64,
        y1: f64,
        r1: f64,
    ) -> CanvasGradient {
        let gradient = create_native_canvas_radial_gradient([x0, y0, r0], [x1, y1, r1]);
        return create_native_canvas_gradient_handle(self, gradient);
    }

    fn create_transformed_repeating_pattern(
        &self,
        image: &HostImageSource,
        transform: CanvasTransform,
    ) -> Option<CanvasPattern> {
        let transform = Transform::from_row(
            transform.a as f32,
            transform.b as f32,
            transform.c as f32,
            transform.d as f32,
            transform.e as f32,
            transform.f as f32,
        );
        return create_native_canvas_pattern_handle(self, image, "repeat", transform);
    }

    fn arc(
        &self,
        x: f64,
        y: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        counterclockwise: bool,
    ) {
        add_native_canvas_arc(
            self,
            [x, y, radius, start_angle, end_angle],
            counterclockwise,
        );
    }

    fn begin_path(&self) {
        begin_native_canvas_path(self);
    }

    fn bezier_curve_to(&self, cp1x: f64, cp1y: f64, cp2x: f64, cp2y: f64, x: f64, y: f64) {
        add_native_canvas_bezier_curve(self, [cp1x, cp1y, cp2x, cp2y, x, y]);
    }

    fn clear_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        clear_native_canvas_rect(self, x, y, width, height);
    }

    fn clip(&self, fill_rule: &str) {
        clip_native_canvas(self, fill_rule);
    }

    fn close_path(&self) {
        close_native_canvas_path(self);
    }

    fn draw_image(&self, image: &HostImageSource, dx: f64, dy: f64) {
        draw_native_canvas_image(self, image, dx, dy);
    }

    fn draw_image_region(
        &self,
        image: &HostImageSource,
        sx: f64,
        sy: f64,
        sw: f64,
        sh: f64,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    ) {
        draw_native_canvas_image_region(self, image, [sx, sy, sw, sh], [dx, dy, dw, dh]);
    }

    fn ellipse(
        &self,
        x: f64,
        y: f64,
        radius_x: f64,
        radius_y: f64,
        rotation: f64,
        start_angle: f64,
        end_angle: f64,
        counterclockwise: bool,
    ) {
        let ellipse = CanvasPathEllipse {
            x,
            y,
            radius_x,
            radius_y,
            rotation,
            start_angle,
            end_angle,
            counterclockwise,
        };
        add_native_canvas_ellipse(self, &ellipse);
    }

    fn fill(&self, fill_rule: &str) {
        fill_native_canvas(self, fill_rule);
    }

    fn fill_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        fill_native_canvas_rect(self, x, y, width, height);
    }

    fn fill_text(&self, text: &str, x: f64, y: f64) {
        fill_native_canvas_text(self, text, x, y);
    }

    fn get_canvas_height(&self) -> u32 {
        return get_native_canvas_extent(self).1;
    }

    fn get_canvas_width(&self) -> u32 {
        return get_native_canvas_extent(self).0;
    }

    fn get_image_data(&self, out: &mut Vec<u8>, sx: i32, sy: i32, sw: u32, sh: u32) -> bool {
        return get_native_canvas_image_data(out, self, (sx, sy), sw, sh);
    }

    fn get_transform(&self) -> CanvasTransform {
        return get_native_canvas_transform(self);
    }

    fn line_to(&self, x: f64, y: f64) {
        line_native_canvas_to(self, x, y);
    }

    fn measure_text(&self, text: &str) -> CanvasTextMetrics {
        return measure_native_canvas_text(self, text);
    }

    fn move_to(&self, x: f64, y: f64) {
        move_native_canvas_to(self, x, y);
    }

    fn put_image_data(&self, data: &[u8], width: u32, height: u32, dx: i32, dy: i32) {
        put_native_canvas_image_data(self, data, (width, height), (dx, dy));
    }

    fn quadratic_curve_to(&self, cpx: f64, cpy: f64, x: f64, y: f64) {
        add_native_canvas_quadratic_curve(self, [cpx, cpy, x, y]);
    }

    fn rect(&self, x: f64, y: f64, width: f64, height: f64) {
        add_native_canvas_rect(self, x, y, width, height);
    }

    fn restore(&self) {
        restore_native_canvas(self);
    }

    fn round_rect(&self, x: f64, y: f64, width: f64, height: f64, radius: f64) {
        add_native_canvas_round_rect(self, [x, y, width, height], radius);
    }

    fn save(&self) {
        save_native_canvas(self);
    }

    fn set_direction(&self, direction: &str) {
        set_native_canvas_direction(self, direction);
    }

    fn set_fill_style(&self, style: &str) {
        set_native_canvas_fill_style(self, style);
    }

    fn set_fill_style_gradient(&self, gradient: &CanvasGradient) {
        set_native_canvas_fill_style_gradient(self, gradient);
    }

    fn set_fill_style_pattern(&self, pattern: &CanvasPattern) {
        set_native_canvas_fill_style_pattern(self, pattern);
    }

    fn set_filter(&self, filter: &str) {
        set_native_canvas_filter(self, filter);
    }

    fn set_font(&self, font: &str) {
        set_native_canvas_font(self, font);
    }

    fn set_global_alpha(&self, alpha: f32) {
        set_native_canvas_global_alpha(self, alpha);
    }

    fn set_global_composite_operation(&self, operation: &str) {
        set_native_canvas_composite(self, operation);
    }

    fn set_image_smoothing_enabled(&self, enabled: bool) {
        set_native_canvas_image_smoothing_enabled(self, enabled);
    }

    fn set_image_smoothing_quality(&self, quality: &str) {
        set_native_canvas_image_smoothing_quality(self, quality);
    }

    fn set_letter_spacing(&self, spacing: &str) {
        set_native_canvas_letter_spacing(self, spacing);
    }

    fn set_line_cap(&self, cap: &str) {
        set_native_canvas_line_cap(self, cap);
    }

    fn set_line_join(&self, join: &str) {
        set_native_canvas_line_join(self, join);
    }

    fn set_line_width(&self, width: f64) {
        set_native_canvas_line_width(self, width);
    }

    fn set_miter_limit(&self, limit: f64) {
        set_native_canvas_miter_limit(self, limit);
    }

    fn set_stroke_style(&self, style: &str) {
        set_native_canvas_stroke_style(self, style);
    }

    fn set_stroke_style_gradient(&self, gradient: &CanvasGradient) {
        set_native_canvas_stroke_style_gradient(self, gradient);
    }

    fn set_stroke_style_pattern(&self, pattern: &CanvasPattern) {
        set_native_canvas_stroke_style_pattern(self, pattern);
    }

    fn set_text_align(&self, align: &str) {
        set_native_canvas_text_align(self, align);
    }

    fn set_text_baseline(&self, baseline: &str) {
        set_native_canvas_text_baseline(self, baseline);
    }

    fn set_transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        set_native_canvas_transform(self, [a, b, c, d, e, f]);
    }

    fn set_word_spacing(&self, spacing: &str) {
        set_native_canvas_word_spacing(self, spacing);
    }

    fn stroke(&self) {
        stroke_native_canvas(self);
    }

    fn stroke_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        stroke_native_canvas_rect(self, x, y, width, height);
    }

    fn transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        multiply_native_canvas_transform(self, [a, b, c, d, e, f]);
    }
}
