//! The private CPU canvas behind a native canvas surface: a tiny-skia pixmap and the DOM 2D state
//! (save/restore stack, current path, styles, font, transform and clip). No tiny-skia type leaves
//! this module. Text draws glyphs from the host glyph capability the canvas was created with: each
//! Unicode scalar rasterizes from the registered face's outlines, without shaping (no kerning or
//! ligatures), and a scalar the face cannot map draws and advances nothing.

// flight-lint: allow-file(f64) D1: canvas coordinates and extents are the DOM's JS-number doubles, taken as f64 at the Canvas2DContext boundary and narrowed once into the rasterizer's f32 lanes

use std::sync::{Mutex, MutexGuard, PoisonError};

use flight_font::{GlyphRasterizeOptions, GlyphRasterizedBitmap, HostGlyphRasterizerCapability};
use flight_host::{Canvas2DContext, CanvasTextMetrics, CanvasTransform};
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, LineCap, LineJoin, Mask, Paint, Path, PathBuilder,
    Pixmap, PixmapPaint, Rect, Stroke, Transform,
};

use crate::canvas_color::parse_canvas_color;
use crate::canvas_font::{create_default_canvas_font, parse_canvas_font};
use crate::canvas_path::{
    CanvasPathEllipse, append_canvas_path_bezier, append_canvas_path_ellipse,
    append_canvas_path_point, append_canvas_path_quadratic, append_canvas_path_rect,
    append_canvas_path_round_rect, move_canvas_path_to,
};

/// One native canvas: its pixels and its drawing state. Every member takes `&self`, as a host
/// context is a shared object, so the state lives behind one lock.
pub(crate) struct NativeCanvas {
    glyphs: Option<HostGlyphRasterizerCapability>,
    inner: Mutex<NativeCanvasInner>,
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
    fill: Color,
    font: GlyphRasterizeOptions,
    global_alpha: f32,
    line_cap: LineCap,
    line_join: LineJoin,
    line_width: f32,
    miter_limit: f32,
    stroke: Color,
    text_align: NativeCanvasTextAlign,
    text_baseline: NativeCanvasTextBaseline,
    transform: Transform,
}

// The DOM `textAlign` keywords for a left-to-right canvas, where `start` is `left`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NativeCanvasTextAlign {
    Center,
    End,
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
    width: u32,
    height: u32,
    glyphs: Option<HostGlyphRasterizerCapability>,
) -> Option<NativeCanvas> {
    let pixmap = Pixmap::new(width, height)?;
    return Some(NativeCanvas {
        glyphs,
        inner: Mutex::new(NativeCanvasInner {
            pixmap: Some(pixmap),
            path: PathBuilder::new(),
            state: create_native_canvas_state(),
            saved: Vec::new(),
        }),
    });
}

// One glyph's coverage tinted with the fill color, premultiplied; an empty glyph has no pixmap.
fn create_native_canvas_glyph_pixmap(
    glyph: &GlyphRasterizedBitmap,
    color: Color,
) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(glyph.width, glyph.height)?;
    for (out, source) in pixmap
        .pixels_mut()
        .iter_mut()
        .zip(glyph.pixels.chunks_exact(4))
    {
        let mut tinted = color;
        tinted.apply_opacity(f32::from(source[3]) / 255.0);
        *out = tinted.premultiply().to_color_u8();
    }
    return Some(pixmap);
}

fn create_native_canvas_paint(inner: &NativeCanvasInner, color: Color) -> Paint<'static> {
    let mut paint = Paint::default();
    let mut color = color;
    color.apply_opacity(inner.state.global_alpha);
    paint.set_color(color);
    paint.anti_alias = true;
    return paint;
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

fn create_native_canvas_state() -> NativeCanvasState {
    return NativeCanvasState {
        clip: None,
        fill: Color::BLACK,
        font: create_default_canvas_font(),
        global_alpha: 1.0,
        line_cap: LineCap::Butt,
        line_join: LineJoin::Miter,
        line_width: 1.0,
        miter_limit: 10.0,
        stroke: Color::BLACK,
        text_align: NativeCanvasTextAlign::Start,
        text_baseline: NativeCanvasTextBaseline::Alphabetic,
        transform: Transform::identity(),
    };
}

fn add_native_canvas_rect(canvas: &NativeCanvas, x: f64, y: f64, width: f64, height: f64) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_rect(&mut inner.path, transform, [x, y, width, height]);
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
    fill_native_canvas_path(&mut inner, &path, &paint);
}

fn clip_native_canvas(canvas: &NativeCanvas) {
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
        Some(path) => mask.intersect_path(&path, FillRule::Winding, true, Transform::identity()),
        None => mask.data_mut().fill(0),
    }
    inner.state.clip = Some(mask);
}

/// Frees the backing store; the canvas then draws and reads nothing.
pub(crate) fn destroy_native_canvas(canvas: &NativeCanvas) {
    lock_native_canvas(canvas).pixmap = None;
}

fn fill_native_canvas_path(inner: &mut NativeCanvasInner, path: &Path, paint: &Paint) {
    let transform = inner.state.transform;
    let clip = inner.state.clip.clone();
    if let Some(pixmap) = inner.pixmap.as_mut() {
        pixmap.fill_path(path, paint, FillRule::Winding, transform, clip.as_ref());
    }
}

fn fill_native_canvas_rect(canvas: &NativeCanvas, x: f64, y: f64, width: f64, height: f64) {
    let Some(path) = create_native_canvas_rect_path(x, y, width, height) else {
        return;
    };
    let mut inner = lock_native_canvas(canvas);
    let paint = create_native_canvas_paint(&inner, inner.state.fill);
    fill_native_canvas_path(&mut inner, &path, &paint);
}

fn fill_native_canvas_text(canvas: &NativeCanvas, text: &str, x: f64, y: f64) {
    if !(x.is_finite() && y.is_finite()) {
        return;
    }
    let state = lock_native_canvas(canvas).state.clone();
    let glyphs = rasterize_native_canvas_text(canvas, &state.font, text);
    if glyphs.is_empty() {
        return;
    }
    let width: f32 = glyphs.iter().map(|glyph| glyph.advance).sum();
    let mut pen_x = x as f32
        + match state.text_align {
            NativeCanvasTextAlign::Center => -width / 2.0,
            NativeCanvasTextAlign::End => -width,
            NativeCanvasTextAlign::Start => 0.0,
        };
    let baseline_y = y as f32 + resolve_native_canvas_baseline_offset(canvas, &state);
    let mut inner = lock_native_canvas(canvas);
    let Some(pixmap) = inner.pixmap.as_mut() else {
        return;
    };
    for glyph in &glyphs {
        if let Some(tinted) = create_native_canvas_glyph_pixmap(glyph, state.fill) {
            let transform = state.transform.pre_translate(
                pen_x + glyph.bearing_x as f32,
                baseline_y - glyph.bearing_y as f32,
            );
            let paint = PixmapPaint {
                opacity: state.global_alpha,
                blend_mode: BlendMode::SourceOver,
                quality: if is_native_canvas_pixel_aligned(transform) {
                    FilterQuality::Nearest
                } else {
                    FilterQuality::Bilinear
                },
            };
            pixmap.draw_pixmap(
                0,
                0,
                tinted.as_ref(),
                &paint,
                transform,
                state.clip.as_ref(),
            );
        }
        pen_x += glyph.advance;
    }
}

// Whether a transform only moves by whole device pixels, so a glyph bitmap copies unfiltered.
fn is_native_canvas_pixel_aligned(transform: Transform) -> bool {
    return transform.is_translate() && transform.tx.fract() == 0.0 && transform.ty.fract() == 0.0;
}

fn line_native_canvas_to(canvas: &NativeCanvas, x: f64, y: f64) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_point(&mut inner.path, transform, x, y);
}

fn lock_native_canvas(canvas: &NativeCanvas) -> MutexGuard<'_, NativeCanvasInner> {
    return canvas.inner.lock().unwrap_or_else(PoisonError::into_inner);
}

fn measure_native_canvas_text(canvas: &NativeCanvas, text: &str) -> CanvasTextMetrics {
    let font = lock_native_canvas(canvas).state.font.clone();
    let glyphs = rasterize_native_canvas_text(canvas, &font, text);
    return CanvasTextMetrics {
        width: glyphs.iter().map(|glyph| glyph.advance).sum(),
    };
}

fn move_native_canvas_to(canvas: &NativeCanvas, x: f64, y: f64) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    move_canvas_path_to(&mut inner.path, transform, x, y);
}

// The glyphs of `text` in the canvas font, one per Unicode scalar the face maps. The host
// capability is called without the canvas lock held.
fn rasterize_native_canvas_text(
    canvas: &NativeCanvas,
    font: &GlyphRasterizeOptions,
    text: &str,
) -> Vec<GlyphRasterizedBitmap> {
    let Some(glyphs) = canvas.glyphs.as_ref() else {
        return Vec::new();
    };
    return text
        .chars()
        .filter_map(|character| (glyphs.rasterize)(u32::from(character), font))
        .filter(|glyph| glyph.advance.is_finite())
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
    let metrics = canvas
        .glyphs
        .as_ref()
        .and_then(|glyphs| glyphs.measure_metrics.as_ref())
        .and_then(|measure_metrics| measure_metrics(&state.font));
    let Some(metrics) = metrics else {
        return 0.0;
    };
    return match state.text_baseline {
        NativeCanvasTextBaseline::Alphabetic => 0.0,
        NativeCanvasTextBaseline::Bottom => -metrics.descent,
        NativeCanvasTextBaseline::Middle => (metrics.ascent - metrics.descent) / 2.0,
        NativeCanvasTextBaseline::Top => metrics.ascent,
    };
}

fn restore_native_canvas(canvas: &NativeCanvas) {
    let mut inner = lock_native_canvas(canvas);
    if let Some(state) = inner.saved.pop() {
        inner.state = state;
    }
}

fn save_native_canvas(canvas: &NativeCanvas) {
    let mut inner = lock_native_canvas(canvas);
    let state = inner.state.clone();
    inner.saved.push(state);
}

fn set_native_canvas_fill_style(canvas: &NativeCanvas, style: &str) {
    if let Some(color) = parse_canvas_color(style) {
        lock_native_canvas(canvas).state.fill = color;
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

fn set_native_canvas_line_width(canvas: &NativeCanvas, width: f64) {
    if width.is_finite() && width > 0.0 {
        lock_native_canvas(canvas).state.line_width = width as f32;
    }
}

fn set_native_canvas_stroke_style(canvas: &NativeCanvas, style: &str) {
    if let Some(color) = parse_canvas_color(style) {
        lock_native_canvas(canvas).state.stroke = color;
    }
}

fn set_native_canvas_text_align(canvas: &NativeCanvas, align: &str) {
    let align = match align {
        "center" => NativeCanvasTextAlign::Center,
        "end" | "right" => NativeCanvasTextAlign::End,
        "start" | "left" => NativeCanvasTextAlign::Start,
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

fn set_native_canvas_transform(canvas: &NativeCanvas, matrix: [f64; 6]) {
    if matrix.iter().all(|value| value.is_finite()) {
        let [a, b, c, d, e, f] = matrix.map(|value| value as f32);
        lock_native_canvas(canvas).state.transform = Transform::from_row(a, b, c, d, e, f);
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
    let paint = create_native_canvas_paint(inner, inner.state.stroke);
    let stroke = Stroke {
        width: inner.state.line_width,
        miter_limit: inner.state.miter_limit,
        line_cap: inner.state.line_cap,
        line_join: inner.state.line_join,
        dash: None,
    };
    let transform = inner.state.transform;
    let clip = inner.state.clip.clone();
    if let Some(pixmap) = inner.pixmap.as_mut() {
        pixmap.stroke_path(path, &paint, &stroke, transform, clip.as_ref());
    }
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

fn add_native_canvas_round_rect(canvas: &NativeCanvas, rect: [f64; 4], radius: f64) {
    let mut inner = lock_native_canvas(canvas);
    let transform = inner.state.transform;
    append_canvas_path_round_rect(&mut inner.path, transform, rect, radius);
}

fn close_native_canvas_path(canvas: &NativeCanvas) {
    lock_native_canvas(canvas).path.close();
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
    let paint = create_native_canvas_paint(&inner, inner.state.fill);
    let clip = inner.state.clip.clone();
    if let Some(pixmap) = inner.pixmap.as_mut() {
        pixmap.fill_path(&path, &paint, rule, Transform::identity(), clip.as_ref());
    }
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

fn set_native_canvas_miter_limit(canvas: &NativeCanvas, limit: f64) {
    if limit.is_finite() && limit > 0.0 {
        lock_native_canvas(canvas).state.miter_limit = limit as f32;
    }
}

impl Canvas2DContext for NativeCanvas {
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

    fn clip(&self) {
        clip_native_canvas(self);
    }

    fn close_path(&self) {
        close_native_canvas_path(self);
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

    fn set_fill_style(&self, style: &str) {
        set_native_canvas_fill_style(self, style);
    }

    fn set_font(&self, font: &str) {
        set_native_canvas_font(self, font);
    }

    fn set_global_alpha(&self, alpha: f32) {
        set_native_canvas_global_alpha(self, alpha);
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

    fn set_text_align(&self, align: &str) {
        set_native_canvas_text_align(self, align);
    }

    fn set_text_baseline(&self, baseline: &str) {
        set_native_canvas_text_baseline(self, baseline);
    }

    fn set_transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        set_native_canvas_transform(self, [a, b, c, d, e, f]);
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
