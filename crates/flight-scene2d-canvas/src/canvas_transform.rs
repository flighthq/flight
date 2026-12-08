//! flight-compiler: target-native

//! Writing a node's world transform into a Canvas 2D context.

// flight-lint: allow-file(contract-vocabulary) D17 the transform is written to the host Canvas 2D API trait object
// flight-lint: allow-file(f64) D1: transform components are the TS Number lane DOMMatrix carries

use flight_geometry::Matrix;
use flight_host::Canvas2DContext;

use crate::types::CanvasRenderState;

// Sets `context`'s transform to `transform` with the node's own scale divided back out, so nine
// slices already laid out at the scaled size are not scaled twice (TS `applyStrippedTransform`).
// The shape and sprite paths share it so both land on the same pixels.
pub(crate) fn set_canvas_scale9_transform(
    state: &CanvasRenderState,
    context: &dyn Canvas2DContext,
    transform: &Matrix,
    scale_x: f64,
    scale_y: f64,
) {
    let unscale = |value: f64, scale: f64| if scale != 0.0 { value / scale } else { value };
    let (tx, ty) = if state.render.round_pixels {
        (
            f64::from(transform.tx as f32),
            f64::from(transform.ty as f32),
        )
    } else {
        (transform.tx, transform.ty)
    };
    context.set_transform(
        unscale(transform.a, scale_x),
        unscale(transform.b, scale_x),
        unscale(transform.c, scale_y),
        unscale(transform.d, scale_y),
        tx,
        ty,
    );
}

/// Sets `context`'s transform to `transform` (TS `setCanvasTransform`). A state that rounds pixels
/// narrows the translation to single precision, as the TS `Math.fround` does.
pub fn set_canvas_transform(
    state: &CanvasRenderState,
    context: &dyn Canvas2DContext,
    transform: &Matrix,
) {
    let (tx, ty) = if state.render.round_pixels {
        (
            f64::from(transform.tx as f32),
            f64::from(transform.ty as f32),
        )
    } else {
        (transform.tx, transform.ty)
    };
    context.set_transform(transform.a, transform.b, transform.c, transform.d, tx, ty);
}
