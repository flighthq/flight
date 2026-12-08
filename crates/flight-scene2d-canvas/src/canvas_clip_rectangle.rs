//! flight-compiler: target-native

//! Native-context clips: a rectangle or flattened contours under a transform, bracketed by a
//! context save/restore so popping needs no per-form dispatch.

// flight-lint: allow-file(f64) clip contours keep the source path's f64 coordinates

use flight_geometry::{Matrix, Rectangle};
use flight_path::PathWinding;

use crate::canvas_transform::set_canvas_transform;
use crate::types::CanvasRenderState;

/// Pops one clip pushed by `push_canvas_clip_rectangle` or `push_canvas_clip_contours` (TS
/// `popCanvasClipRectangle`): restores the context saved by the push.
pub fn pop_canvas_clip_rectangle(state: &mut CanvasRenderState) {
    if let Some(context) = &state.context {
        context.handle.restore();
    }
}

/// Clips the context to flattened `contours` (TS `pushCanvasClipContours`), each an `x, y` list,
/// under `transform` with the native canvas clip: crisp at any zoom, no resolution-bound texture.
/// Contours with fewer than one point are skipped; empty contours clip everything away.
pub fn push_canvas_clip_contours(
    state: &mut CanvasRenderState,
    contours: &[Vec<f64>],
    winding: PathWinding,
    transform: &Matrix,
) {
    let Some(context) = state.context.clone() else {
        return;
    };
    let handle = &*context.handle;
    handle.save();
    set_canvas_transform(state, handle, transform);
    handle.begin_path();
    for contour in contours {
        if contour.len() < 2 {
            continue;
        }
        handle.move_to(contour[0], contour[1]);
        let mut i = 2;
        while i + 1 < contour.len() {
            handle.line_to(contour[i], contour[i + 1]);
            i += 2;
        }
        handle.close_path();
    }
    let rule = match winding {
        PathWinding::EvenOdd => "evenodd",
        PathWinding::NonZero => "nonzero",
    };
    handle.clip(rule);
}

/// Clips the context to `rect` under `transform` (TS `pushCanvasClipRectangle`), saving the
/// context first so `pop_canvas_clip_rectangle` restores the prior clip.
pub fn push_canvas_clip_rectangle(
    state: &mut CanvasRenderState,
    rect: &Rectangle,
    transform: &Matrix,
) {
    let Some(context) = state.context.clone() else {
        return;
    };
    let handle = &*context.handle;
    handle.save();
    set_canvas_transform(state, handle, transform);
    handle.begin_path();
    handle.rect(rect.x, rect.y, rect.width, rect.height);
    handle.clip("nonzero");
}
