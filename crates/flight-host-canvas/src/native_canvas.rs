//! The private CPU canvas behind a native canvas surface: a tiny-skia pixmap and the DOM 2D state
//! (save/restore stack, current path, styles, transform and clip). No tiny-skia type leaves this
//! module.

// flight-lint: allow-file(f64) D1: canvas coordinates and extents are the DOM's JS-number doubles, taken as f64 at the Canvas2DContext boundary and narrowed once into the rasterizer's f32 lanes

use std::sync::{Mutex, MutexGuard, PoisonError};

use flight_host::{Canvas2DContext, CanvasTextMetrics};
use tiny_skia::{
    BlendMode, Color, FillRule, Mask, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::canvas_color::parse_canvas_color;

/// One native canvas: its pixels and its drawing state. Every member takes `&self`, as a host
/// context is a shared object, so the state lives behind one lock.
pub(crate) struct NativeCanvas {
    inner: Mutex<NativeCanvasInner>,
}

struct NativeCanvasInner {
    // None once the surface is destroyed: every later call draws nothing.
    pixmap: Option<Pixmap>,
    path: PathBuilder,
    state: NativeCanvasState,
    saved: Vec<NativeCanvasState>,
}

#[derive(Clone)]
struct NativeCanvasState {
    clip: Option<Mask>,
    fill: Color,
    global_alpha: f32,
    line_width: f32,
    stroke: Color,
    transform: Transform,
}

/// A transparent canvas of `width`x`height` device pixels, or `None` when the rasterizer cannot
/// allocate that extent.
pub(crate) fn create_native_canvas(width: u32, height: u32) -> Option<NativeCanvas> {
    let pixmap = Pixmap::new(width, height)?;
    return Some(NativeCanvas {
        inner: Mutex::new(NativeCanvasInner {
            pixmap: Some(pixmap),
            path: PathBuilder::new(),
            state: create_native_canvas_state(),
            saved: Vec::new(),
        }),
    });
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
        global_alpha: 1.0,
        line_width: 1.0,
        stroke: Color::BLACK,
        transform: Transform::identity(),
    };
}

fn add_native_canvas_rect(canvas: &NativeCanvas, x: f64, y: f64, width: f64, height: f64) {
    let (x, y, width, height) = (x as f32, y as f32, width as f32, height as f32);
    let mut inner = lock_native_canvas(canvas);
    inner.path.move_to(x, y);
    inner.path.line_to(x + width, y);
    inner.path.line_to(x + width, y + height);
    inner.path.line_to(x, y + height);
    inner.path.close();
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
    let transform = inner.state.transform;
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
        Some(path) => mask.intersect_path(&path, FillRule::Winding, true, transform),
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

fn fill_native_canvas_text(_canvas: &NativeCanvas, _text: &str, _x: f64, _y: f64) {}

fn line_native_canvas_to(canvas: &NativeCanvas, x: f64, y: f64) {
    let mut inner = lock_native_canvas(canvas);
    if inner.path.is_empty() {
        inner.path.move_to(x as f32, y as f32);
    } else {
        inner.path.line_to(x as f32, y as f32);
    }
}

fn lock_native_canvas(canvas: &NativeCanvas) -> MutexGuard<'_, NativeCanvasInner> {
    return canvas.inner.lock().unwrap_or_else(PoisonError::into_inner);
}

fn measure_native_canvas_text(_canvas: &NativeCanvas, _text: &str) -> CanvasTextMetrics {
    return CanvasTextMetrics::default();
}

fn move_native_canvas_to(canvas: &NativeCanvas, x: f64, y: f64) {
    lock_native_canvas(canvas).path.move_to(x as f32, y as f32);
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

fn set_native_canvas_font(_canvas: &NativeCanvas, _font: &str) {}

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

fn set_native_canvas_text_align(_canvas: &NativeCanvas, _align: &str) {}

fn set_native_canvas_text_baseline(_canvas: &NativeCanvas, _baseline: &str) {}

fn set_native_canvas_transform(canvas: &NativeCanvas, matrix: [f64; 6]) {
    if matrix.iter().all(|value| value.is_finite()) {
        let [a, b, c, d, e, f] = matrix.map(|value| value as f32);
        lock_native_canvas(canvas).state.transform = Transform::from_row(a, b, c, d, e, f);
    }
}

fn stroke_native_canvas(canvas: &NativeCanvas) {
    let mut inner = lock_native_canvas(canvas);
    if let Some(path) = inner.path.clone().finish() {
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
        ..Stroke::default()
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

impl Canvas2DContext for NativeCanvas {
    fn begin_path(&self) {
        begin_native_canvas_path(self);
    }

    fn clear_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        clear_native_canvas_rect(self, x, y, width, height);
    }

    fn clip(&self) {
        clip_native_canvas(self);
    }

    fn fill_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        fill_native_canvas_rect(self, x, y, width, height);
    }

    fn fill_text(&self, text: &str, x: f64, y: f64) {
        fill_native_canvas_text(self, text, x, y);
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

    fn rect(&self, x: f64, y: f64, width: f64, height: f64) {
        add_native_canvas_rect(self, x, y, width, height);
    }

    fn restore(&self) {
        restore_native_canvas(self);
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

    fn set_line_width(&self, width: f64) {
        set_native_canvas_line_width(self, width);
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
}
