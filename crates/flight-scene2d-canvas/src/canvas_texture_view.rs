//! flight-compiler: target-native

//! Drawing a texture's uv window into a Canvas 2D context's current local space.

// flight-lint: allow-file(f64) D1: texture extents, uv windows and view sizes are the TS Number lane
// flight-lint: allow-file(contract-vocabulary) D17 texture views draw a host image handle through the host Canvas 2D API trait object

use flight_geometry::create_matrix3;
use flight_host::{Canvas2DContext, HostImageSource};
use flight_texture::{
    TextureFilter, TextureVariant, get_texture_height, get_texture_uv_matrix, get_texture_width,
};

/// Draws `texture`'s view of `source` into the context's current local space, filling `view_width`
/// by `view_height` (TS `drawCanvasTextureView`). The caller owns the local-to-target transform and
/// smoothing. A positive, unrotated, unflipped window is one cropped `drawImage`; a quarter-turn or
/// flipped window is one transform and one cropped `drawImage`; only an oblique uv transform clips
/// around a whole-source draw. An empty texture or view, or a singular uv transform, draws nothing.
pub fn draw_canvas_texture_view<T: TextureVariant>(
    context: &dyn Canvas2DContext,
    source: &HostImageSource,
    texture: &T,
    view_width: f64,
    view_height: f64,
) {
    let backing_width = f64::from(get_texture_width(texture));
    let backing_height = f64::from(get_texture_height(texture));
    if backing_width <= 0.0 || backing_height <= 0.0 || view_width <= 0.0 || view_height <= 0.0 {
        return;
    }
    let fields = texture.texture_fields();
    let (offset, scale) = (&fields.uv_offset, &fields.uv_scale);
    if fields.uv_rotation == 0.0
        && !fields.flip_x
        && !fields.flip_y
        && scale.x > 0.0
        && scale.y > 0.0
    {
        context.draw_image_region(
            source,
            offset.x * backing_width,
            offset.y * backing_height,
            scale.x * backing_width,
            scale.y * backing_height,
            0.0,
            0.0,
            view_width,
            view_height,
        );
        return;
    }
    let mut uv = create_matrix3();
    get_texture_uv_matrix(&mut uv, texture);
    let m = uv.m;
    let a = backing_width * m[0] / view_width;
    let b = backing_height * m[1] / view_width;
    let c = backing_width * m[3] / view_height;
    let d = backing_height * m[4] / view_height;
    let origin_x = backing_width * m[6];
    let origin_y = backing_height * m[7];
    let determinant = a * d - b * c;
    if !determinant.is_finite() || determinant.abs() <= f64::EPSILON {
        return;
    }
    // The inverse of the local-pixel to source-pixel map: a canvas transforms destinations, so it
    // lands each source texel at the local point whose uv selects it.
    let inverse = [
        d / determinant,
        -b / determinant,
        -c / determinant,
        a / determinant,
        (c * origin_y - d * origin_x) / determinant,
        (b * origin_x - a * origin_y) / determinant,
    ];
    let [ia, ib, ic, id, ie, i_f] = inverse;
    if is_canvas_texture_view_cardinal(a, b, c, d) {
        let (x1, y1) = (origin_x + a * view_width, origin_y + b * view_width);
        let (x2, y2) = (origin_x + c * view_height, origin_y + d * view_height);
        let (x3, y3) = (x1 + c * view_height, y1 + d * view_height);
        let left = origin_x.min(x1).min(x2).min(x3);
        let top = origin_y.min(y1).min(y2).min(y3);
        let width = origin_x.max(x1).max(x2).max(x3) - left;
        let height = origin_y.max(y1).max(y2).max(y3) - top;
        context.transform(ia, ib, ic, id, ie, i_f);
        context.draw_image_region(source, left, top, width, height, left, top, width, height);
        return;
    }
    context.save();
    context.begin_path();
    context.rect(0.0, 0.0, view_width, view_height);
    context.clip("nonzero");
    context.transform(ia, ib, ic, id, ie, i_f);
    context.draw_image_region(
        source,
        0.0,
        0.0,
        backing_width,
        backing_height,
        0.0,
        0.0,
        backing_width,
        backing_height,
    );
    context.restore();
}

/// Whether a filter samples nearest texels, as the `nearest` filters (mipmapped or not) do.
pub fn is_canvas_texture_filter_nearest(filter: TextureFilter) -> bool {
    return matches!(
        filter,
        TextureFilter::Nearest
            | TextureFilter::NearestMipmapLinear
            | TextureFilter::NearestMipmapNearest
    );
}

// Whether the uv map only scales, flips or turns by quarter turns.
fn is_canvas_texture_view_cardinal(a: f64, b: f64, c: f64, d: f64) -> bool {
    let near_zero = |value: f64| value.abs() <= CARDINAL_EPSILON;
    return (near_zero(b) && near_zero(c)) || (near_zero(a) && near_zero(d));
}

const CARDINAL_EPSILON: f64 = 1e-12;
