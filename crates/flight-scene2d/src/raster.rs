//! flight-compiler: target-native

use flight_geometry::{Matrix, Rectangle, Vector2};

use crate::types::RasterScaleMode;

/// Where a raster drawn over `raster` (a rectangle from [`compute_raster_rectangle`]) lands: its corner
/// mapped through `transform`. A transform that only translates puts that corner on whole display pixels
/// as well, so the texel grid lands on the device grid rather than between pixels; a scaled or rotated
/// transform cannot be snapped and maps unchanged.
// flight-lint: allow(f64) 2D geometry and the display pixel ratio are f64 CPU values (Task Q)
pub fn compute_raster_origin(
    out: &mut Vector2,
    transform: &Matrix,
    raster: &Rectangle,
    display_pixel_ratio: f64,
) {
    let x = transform.tx + transform.a * raster.x + transform.c * raster.y;
    let y = transform.ty + transform.b * raster.x + transform.d * raster.y;
    let translation_only =
        transform.a == 1.0 && transform.b == 0.0 && transform.c == 0.0 && transform.d == 1.0;
    if !translation_only || display_pixel_ratio <= 0.0 {
        out.x = x;
        out.y = y;
        return;
    }
    out.x = (x * display_pixel_ratio).round() / display_pixel_ratio;
    out.y = (y * display_pixel_ratio).round() / display_pixel_ratio;
}

/// The device pixels per unit a node rasterizes at: the display's `display_pixel_ratio` under
/// `RasterScaleMode::Display`, or the node's `raster_scale` under `Fixed`. A fixed scale that is not a
/// finite positive number falls back to the display ratio, as an unset one would.
// flight-lint: allow(f64) the pixel ratio and raster scale are f64 CPU values (Task Q)
pub fn compute_raster_pixel_ratio(
    mode: RasterScaleMode,
    raster_scale: f64,
    display_pixel_ratio: f64,
) -> f64 {
    if mode == RasterScaleMode::Fixed && raster_scale.is_finite() && raster_scale > 0.0 {
        return raster_scale;
    }
    return display_pixel_ratio;
}

/// The device pixels per unit a shape rasterizes at along each axis, written to `out`: under
/// `RasterScaleMode::Screen` the node's on-screen scale (the length of `transform`'s x and y axes) times
/// `display_pixel_ratio`, so a magnified shape stays sharp; under the other modes both axes take
/// [`compute_raster_pixel_ratio`]. Each axis is then capped so a raster of `bounds` stays within
/// `max_dimension` device pixels, the device's largest texture, after growing to whole pixels.
// flight-lint: allow(f64) 2D geometry and the pixel ratio are f64 CPU values (Task Q)
pub fn compute_raster_pixel_scale(
    out: &mut Vector2,
    mode: RasterScaleMode,
    raster_scale: f64,
    transform: &Matrix,
    display_pixel_ratio: f64,
    bounds: &Rectangle,
    max_dimension: f64,
) {
    let ratio = compute_raster_pixel_ratio(mode, raster_scale, display_pixel_ratio);
    let (mut x, mut y) = (ratio, ratio);
    if mode == RasterScaleMode::Screen {
        let axis = |a: f64, b: f64| {
            let scale = a.hypot(b) * display_pixel_ratio;
            if scale.is_finite() && scale > 0.0 {
                scale
            } else {
                display_pixel_ratio
            }
        };
        x = axis(transform.a, transform.b);
        y = axis(transform.c, transform.d);
    }
    // Growing to whole pixels adds at most one pixel at each edge.
    if max_dimension > 2.0 {
        if bounds.width > 0.0 {
            x = x.min((max_dimension - 2.0) / bounds.width);
        }
        if bounds.height > 0.0 {
            y = y.min((max_dimension - 2.0) / bounds.height);
        }
    }
    out.x = x;
    out.y = y;
}

/// The local rectangle a raster of `bounds` covers at `pixel_ratio_x` by `pixel_ratio_y` device pixels
/// per unit: `bounds` grown outward to whole raster pixels on each axis, so the raster is exactly
/// `width * pixel_ratio_x` by `height * pixel_ratio_y` whole pixels and each texel maps onto one pixel
/// cell of the local grid at that scale. Drawing the raster over this rectangle neither stretches it
/// nor places its origin between pixels.
// flight-lint: allow(f64) local geometry and the pixel ratio are f64 CPU values (Task Q)
pub fn compute_raster_rectangle(
    out: &mut Rectangle,
    bounds: &Rectangle,
    pixel_ratio_x: f64,
    pixel_ratio_y: f64,
) {
    let left = (bounds.x * pixel_ratio_x).floor();
    let top = (bounds.y * pixel_ratio_y).floor();
    let right = ((bounds.x + bounds.width) * pixel_ratio_x).ceil();
    let bottom = ((bounds.y + bounds.height) * pixel_ratio_y).ceil();
    out.x = left / pixel_ratio_x;
    out.y = top / pixel_ratio_y;
    out.width = (right - left) / pixel_ratio_x;
    out.height = (bottom - top) / pixel_ratio_y;
}
