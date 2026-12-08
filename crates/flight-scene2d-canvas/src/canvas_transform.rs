//! flight-compiler: target-native

//! Writing a node's world transform into a Canvas 2D context.

// flight-lint: allow-file(contract-vocabulary) D17 the transform is written to the host Canvas 2D API trait object
// flight-lint: allow-file(f64) D1: transform components are the TS Number lane DOMMatrix carries

use flight_geometry::Matrix;
use flight_host::Canvas2DContext;

use crate::types::CanvasRenderState;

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
