//! flight-compiler: target-native

//! Shape gradient fills as Canvas 2D styles. A shape gradient is authored in Flash's gradient box,
//! normalized to ±819.2 units and placed by the gradient matrix.

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderers are backend-typed dispatch over the host Canvas 2D API trait object and the generic render state they draw for

// flight-lint: allow-file(f64) D1: gradient geometry, and ratios are the TS Number lane the shape command stream carries

use flight_entity::Ref;
use flight_geometry::Matrix;
use flight_host::{
    Canvas2DContext, Canvas2DGradient, CanvasGradient, CanvasPattern, CanvasTransform,
    HostImageSource,
};
use flight_surface::get_surface_handle;
use flight_texture::{Texture, TextureUvTransform, TextureWrap};

use crate::canvas_texture_resolver::acquire_canvas_texture_resolver_surface;
use crate::canvas_texture_view::is_canvas_texture_filter_nearest;
use crate::canvas_texture_window_source::resolve_canvas_texture_window_source;
use crate::types::{CanvasShapeStyle, CanvasTextureResolvers};

/// A gradient's packed `0xRRGGBBAA` colors, their 0-255 ratios, index for index.
#[derive(Clone, Copy)]
pub struct CanvasGradientStops<'a> {
    pub colors: &'a [f64],
    pub ratios: &'a [f64],
}

/// A pattern over a texture's window (TS `createBitmapPattern`), repeating along the axes whose
/// sampler wrap is not `clamp-to-edge`. The context smooths it unless `allow_smoothing` is off or
/// the texture magnifies nearest. `None` when the texture's window does not resolve.
pub fn create_canvas_bitmap_pattern(
    context: &dyn Canvas2DContext,
    texture: &Ref<Texture>,
    resolvers: &CanvasTextureResolvers,
    allow_smoothing: bool,
) -> Option<CanvasPattern> {
    let source = resolve_canvas_texture_window_source(resolvers, texture)?;
    let guard = texture.read().unwrap();
    let sampler = &guard.texture_fields().sampler;
    let smooth = allow_smoothing && !is_canvas_texture_filter_nearest(sampler.mag_filter);
    context.set_image_smoothing_enabled(smooth);
    let repeat_x = sampler.wrap_u != TextureWrap::ClampToEdge;
    let repeat_y = sampler.wrap_v != TextureWrap::ClampToEdge;
    let repetition = match (repeat_x, repeat_y) {
        (true, true) => "repeat",
        (true, false) => "repeat-x",
        (false, true) => "repeat-y",
        (false, false) => "no-repeat",
    };
    return context.create_pattern(&source, repetition);
}

/// The style a shape gradient fill paints with (TS `createGradientPattern`): a radial gradient from
/// the clamped focal point, a linear gradient across the box for `pad`, or for `reflect` and
/// `repeat` a repeating pattern with a tile in gradient coordinates. A canvas interpolates in
/// sRGB, so the interpolation method has no argument here.
pub fn create_canvas_gradient_pattern(
    context: &dyn Canvas2DContext,
    resolvers: &CanvasTextureResolvers,
    gradient_type: &str,
    stops: CanvasGradientStops<'_>,
    matrix: Option<&Matrix>,
    spread_method: &str,
    focal_point_ratio: f64,
) -> Option<CanvasShapeStyle> {
    let matrix = matrix.map_or(IDENTITY, |m| [m.a, m.b, m.c, m.d, m.tx, m.ty]);
    if gradient_type == "radial" {
        let gradient = create_canvas_radial_gradient(context, &stops, matrix, focal_point_ratio);
        return Some(CanvasShapeStyle::Gradient(gradient));
    }
    return create_canvas_linear_gradient(context, resolvers, &stops, matrix, spread_method);
}

fn create_canvas_linear_gradient(
    context: &dyn Canvas2DContext,
    resolvers: &CanvasTextureResolvers,
    stops: &CanvasGradientStops<'_>,
    matrix: [f64; 6],
    spread_method: &str,
) -> Option<CanvasShapeStyle> {
    let (x1, y1) = transform_canvas_gradient_point(matrix, -GRADIENT_HALF, 0.0);
    let (x2, y2) = transform_canvas_gradient_point(matrix, GRADIENT_HALF, 0.0);
    if spread_method == "pad" {
        let (x2, y2) = get_canvas_linear_gradient_end(matrix, x1, y1, x2, y2);
        let gradient = context.create_linear_gradient(x1, y1, x2, y2);
        add_canvas_gradient_stops(&*gradient.handle, stops);
        return Some(CanvasShapeStyle::Gradient(gradient));
    }
    // Author one period in gradient space, then place it with the gradient matrix. Repetition
    // continues through negative coordinates and is independent of the target's crop or origin.
    let reflected = spread_method == "reflect";
    let width = if reflected {
        2.0 * GRADIENT_TILE_WIDTH
    } else {
        GRADIENT_TILE_WIDTH
    };
    let surface = acquire_canvas_texture_resolver_surface(resolvers, width, 1.0)?;
    let surface = surface.read().unwrap();
    let offscreen = &surface.context.handle;
    let tiled = offscreen.create_linear_gradient(0.0, 0.0, width, 0.0);
    if reflected {
        add_canvas_reflected_gradient_stops(&*tiled.handle, stops);
    } else {
        add_canvas_gradient_stops(&*tiled.handle, stops);
    }
    offscreen.set_fill_style_gradient(&tiled);
    offscreen.fill_rect(0.0, 0.0, width, 1.0);
    let handle = get_surface_handle(&*surface)?;
    let image = HostImageSource {
        provider: handle.provider,
        handle: handle.handle,
    };
    let pattern = context.create_transformed_repeating_pattern(
        &image,
        CanvasTransform {
            a: (x2 - x1) / GRADIENT_TILE_WIDTH,
            b: (y2 - y1) / GRADIENT_TILE_WIDTH,
            c: matrix[2],
            d: matrix[3],
            e: x1,
            f: y1,
        },
    )?;
    return Some(CanvasShapeStyle::Pattern(pattern));
}

fn create_canvas_radial_gradient(
    context: &dyn Canvas2DContext,
    stops: &CanvasGradientStops<'_>,
    matrix: [f64; 6],
    focal_point_ratio: f64,
) -> CanvasGradient {
    let focal = focal_point_ratio.clamp(-1.0, 1.0);
    let (fx, fy) = transform_canvas_gradient_point(matrix, focal * GRADIENT_HALF, 0.0);
    let (cx, cy) = transform_canvas_gradient_point(matrix, 0.0, 0.0);
    let (ex, ey) = transform_canvas_gradient_point(matrix, GRADIENT_HALF, 0.0);
    let radius = ((ex - cx) * (ex - cx) + (ey - cy) * (ey - cy)).sqrt();
    let gradient = context.create_radial_gradient(fx, fy, 0.0, cx, cy, radius);
    add_canvas_gradient_stops(&*gradient.handle, stops);
    return gradient;
}

fn add_canvas_gradient_stops(gradient: &dyn Canvas2DGradient, stops: &CanvasGradientStops<'_>) {
    for index in 0..stops.colors.len() {
        let ratio = (get_canvas_gradient_ratio(stops, index) / 255.0).clamp(0.0, 1.0);
        gradient.add_color_stop(ratio, &get_canvas_gradient_color(stops, index));
    }
}

// The reflected tile contains two boxes, with the second box mirroring the first.
fn add_canvas_reflected_gradient_stops(
    gradient: &dyn Canvas2DGradient,
    stops: &CanvasGradientStops<'_>,
) {
    for index in 0..stops.colors.len() {
        let offset = (get_canvas_gradient_ratio(stops, index) / 255.0).clamp(0.0, 1.0) * 0.5;
        gradient.add_color_stop(offset, &get_canvas_gradient_color(stops, index));
    }
    for index in (0..stops.colors.len()).rev() {
        let offset = (get_canvas_gradient_ratio(stops, index) / 255.0).clamp(0.0, 1.0) * 0.5;
        gradient.add_color_stop(1.0 - offset, &get_canvas_gradient_color(stops, index));
    }
}

fn get_canvas_gradient_color(stops: &CanvasGradientStops<'_>, index: usize) -> String {
    let color = stops.colors.get(index).copied().unwrap_or(0.0) as u32;
    return get_canvas_shape_rgba_string(color);
}

fn get_canvas_gradient_ratio(stops: &CanvasGradientStops<'_>, index: usize) -> f64 {
    return stops.ratios.get(index).copied().unwrap_or(0.0);
}

// A canvas linear gradient's bands run perpendicular to its two points, but a skewed matrix's bands
// run along its transformed y axis. Moving the end point onto the normal of that axis, keeping its
// distance along the normal, gives the same colour at every point. A degenerate y axis keeps the
// end point.
fn get_canvas_linear_gradient_end(
    matrix: [f64; 6],
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> (f64, f64) {
    let (nx, ny) = (matrix[3], -matrix[2]);
    let length = (nx * nx + ny * ny).sqrt();
    if length == 0.0 || !length.is_finite() {
        return (x2, y2);
    }
    let (nx, ny) = (nx / length, ny / length);
    let along = (x2 - x1) * nx + (y2 - y1) * ny;
    return (x1 + nx * along, y1 + ny * along);
}

/// The CSS color for `color`, a packed `0xRRGGBBAA` stop or solid paint (build one with
/// `pack_color` or `pack_opaque_color` from `flight_color`).
pub fn get_canvas_shape_rgba_string(color: u32) -> String {
    let red = (color >> 24) & 0xff;
    let green = (color >> 16) & 0xff;
    let blue = (color >> 8) & 0xff;
    let alpha = f64::from(color & 0xff) / 255.0;
    return format!("rgba({red},{green},{blue},{alpha})");
}

fn transform_canvas_gradient_point(matrix: [f64; 6], x: f64, y: f64) -> (f64, f64) {
    let [a, b, c, d, tx, ty] = matrix;
    return (a * x + c * y + tx, b * x + d * y + ty);
}

// Half the width of Flash's normalized gradient box.
const GRADIENT_HALF: f64 = 819.2;

const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

// One gradient box covers 256 texels, matching the 8-bit authored stop positions.
const GRADIENT_TILE_WIDTH: f64 = 256.0;
