//! flight-compiler: target-native

//! Drawing triangle batches one triangle at a time (TS `canvasTriangleBatch.ts`): the per-triangle
//! fallback for the GPU single-draw renderers, in the same index order.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the canvas state

use flight_geometry::create_vector2;
use flight_render::{NodeRenderer, RenderProxy2D, noop_renderer_data};
use flight_texture::{Texture, TextureUvTransform, get_texture_view_size};
use flight_trianglebatch::{TriangleBatch, TriangleBatchCulling};

use crate::canvas_render_state::{
    resolve_canvas_texture_smoothing, set_canvas_global_alpha, set_canvas_image_smoothing,
};
use crate::canvas_texture_resolver::resolve_canvas_texture;
use crate::canvas_texture_view::draw_canvas_texture_view;
use crate::canvas_transform::set_canvas_transform;
use crate::types::CanvasRenderState;

/// The opt-in TriangleBatch renderer (TS `canvasTriangleBatchRenderer`): register it against
/// `TRIANGLE_BATCH_KIND`. It keeps no per-node data.
pub static CANVAS_TRIANGLE_BATCH_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<CanvasRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_triangle_batch,
};

/// Draws a TriangleBatch one triangle at a time (TS `drawCanvasTriangleBatch`). Canvas cannot
/// interpolate across a triangle, so each takes the average of its three vertex colors: an
/// untextured triangle fills with it, a textured one clips to the triangle and draws the texture
/// view under the affine map from its UV corners, scaled by the average alpha only. Each triangle
/// is a separate antialiased fill, so adjacent edges can show hairline seams the GPU renderers do
/// not. Culling tests the same local winding as the GPU draws and the hit test.
// flight-lint: allow(f64) 2D vertex positions and texture-view sizes are f64 canvas coordinates (Task Q)
pub fn draw_canvas_triangle_batch(
    state: &mut CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) {
    let source = render_proxy.proxy.source.read().unwrap();
    let Some(batch) = source.as_any().downcast_ref::<TriangleBatch>() else {
        return;
    };
    let data = &batch.data;
    let index_count = data.index_count.min(data.indices.len());
    let end = index_count - index_count % 3;
    let vertex_count = data.vertex_count;
    if end == 0 || vertex_count == 0 {
        return;
    }
    let texture_guard = data.texture.as_ref().map(|texture| texture.read().unwrap());
    let mut drawable = None;
    let mut view_size = create_vector2(0.0, 0.0);
    if let Some(texture) = texture_guard.as_deref() {
        if !matches!(texture, Texture::Texture2D(_)) {
            return;
        }
        let resolvers = state.canvas_runtime.canvas_texture_resolvers.clone();
        let Some(resolved) = resolve_canvas_texture(&resolvers, texture) else {
            return;
        };
        get_texture_view_size(&mut view_size, texture);
        if view_size.x <= 0.0 || view_size.y <= 0.0 {
            return;
        }
        drawable = Some(resolved);
    }
    let Some(context) = state.context.clone() else {
        return;
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, render_proxy.proxy.blend_mode.as_deref());
    }
    let node_alpha = render_proxy.proxy.alpha;
    set_canvas_global_alpha(state, node_alpha);
    let handle = &*context.handle;
    set_canvas_transform(state, handle, &render_proxy.transform_2d);
    let smoothing = texture_guard.as_deref().is_none_or(|texture| {
        resolve_canvas_texture_smoothing(state, texture.texture_fields().sampler.mag_filter)
    });
    if !smoothing {
        set_canvas_image_smoothing(state, false);
    }

    let positions = &data.positions;
    for triangle in data.indices[..end].chunks_exact(3) {
        let (i0, i1, i2) = (
            triangle[0] as usize,
            triangle[1] as usize,
            triangle[2] as usize,
        );
        if i0 >= vertex_count || i1 >= vertex_count || i2 >= vertex_count {
            continue;
        }
        let corners = [
            (
                f64::from(positions[i0 * 2]),
                f64::from(positions[i0 * 2 + 1]),
            ),
            (
                f64::from(positions[i1 * 2]),
                f64::from(positions[i1 * 2 + 1]),
            ),
            (
                f64::from(positions[i2 * 2]),
                f64::from(positions[i2 * 2 + 1]),
            ),
        ];
        let [(x0, y0), (x1, y1), (x2, y2)] = corners;
        let area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
        let culled = match data.culling {
            TriangleBatchCulling::Positive => area > 0.0,
            TriangleBatchCulling::Negative => area < 0.0,
            TriangleBatchCulling::None => false,
        };
        if area == 0.0 || culled {
            continue;
        }

        let (mut red, mut green, mut blue, mut alpha) = (255.0_f64, 255.0_f64, 255.0_f64, 1.0_f64);
        if let Some(colors) = &data.colors {
            let channel = |shift: u32| -> f64 {
                return f64::from(
                    ((colors[i0] >> shift) & 0xff)
                        + ((colors[i1] >> shift) & 0xff)
                        + ((colors[i2] >> shift) & 0xff),
                ) / 3.0;
            };
            red = channel(24);
            green = channel(16);
            blue = channel(8);
            alpha = channel(0) / 255.0;
        }
        if alpha <= 0.0 {
            continue;
        }

        let Some(drawable) = &drawable else {
            handle.set_fill_style(&format!(
                "rgba({},{},{},{})",
                red.round(),
                green.round(),
                blue.round(),
                alpha
            ));
            trace_canvas_triangle(handle, &corners);
            handle.fill("nonzero");
            continue;
        };
        let Some(matrix) = solve_canvas_triangle_texture_matrix(
            &data.uvs,
            [i0, i1, i2],
            view_size.x,
            view_size.y,
            &corners,
        ) else {
            continue;
        };
        handle.save();
        trace_canvas_triangle(handle, &corners);
        handle.clip("nonzero");
        if alpha < 1.0 {
            handle.set_global_alpha(node_alpha * alpha as f32);
        }
        handle.transform(
            matrix[0], matrix[1], matrix[2], matrix[3], matrix[4], matrix[5],
        );
        if let Some(texture) = texture_guard.as_deref() {
            draw_canvas_texture_view(handle, drawable, texture, view_size.x, view_size.y);
        }
        handle.restore();
    }

    if !smoothing {
        set_canvas_image_smoothing(state, true);
    }
}

// The affine map taking each corner's texture-view pixel (u * width, v * height) to the corner,
// solved from the two edge vectors out of the first corner; none when the UV pixels have no area.
// flight-lint: allow(f64) canvas coordinates and texture-view sizes are f64 (Task Q)
fn solve_canvas_triangle_texture_matrix(
    uvs: &[f32],
    indices: [usize; 3],
    width: f64,
    height: f64,
    corners: &[(f64, f64); 3],
) -> Option<[f64; 6]> {
    let uv = |index: usize, axis: usize, size: f64| -> f64 {
        return f64::from(uvs[index * 3 + axis]) * size;
    };
    let (px, py) = (uv(indices[0], 0, width), uv(indices[0], 1, height));
    let (p1x, p1y) = (
        uv(indices[1], 0, width) - px,
        uv(indices[1], 1, height) - py,
    );
    let (p2x, p2y) = (
        uv(indices[2], 0, width) - px,
        uv(indices[2], 1, height) - py,
    );
    let det = p1x * p2y - p2x * p1y;
    if det == 0.0 || !det.is_finite() {
        return None;
    }
    let [(x0, y0), (x1, y1), (x2, y2)] = *corners;
    let (q1x, q1y, q2x, q2y) = (x1 - x0, y1 - y0, x2 - x0, y2 - y0);
    let a = (q1x * p2y - q2x * p1y) / det;
    let c = (q2x * p1x - q1x * p2x) / det;
    let b = (q1y * p2y - q2y * p1y) / det;
    let d = (q2y * p1x - q1y * p2x) / det;
    return Some([a, b, c, d, x0 - (a * px + c * py), y0 - (b * px + d * py)]);
}

// flight-lint: allow(f64) canvas path coordinates are f64 (Task Q)
fn trace_canvas_triangle(handle: &dyn flight_host::Canvas2DContext, corners: &[(f64, f64); 3]) {
    handle.begin_path();
    handle.move_to(corners[0].0, corners[0].1);
    handle.line_to(corners[1].0, corners[1].1);
    handle.line_to(corners[2].0, corners[2].1);
    handle.close_path();
}
