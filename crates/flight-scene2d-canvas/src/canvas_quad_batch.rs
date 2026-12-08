//! flight-compiler: target-native

//! Drawing quad batches: one atlas region per instance, each at its own offset or transform.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the canvas state
// flight-lint: allow-file(f64) D1: instance offsets and transforms widen from the f32 instance lane into the TS Number lane the context carries

use flight_geometry::{create_matrix, multiply_matrix, set_matrix_from_float32_array};
use flight_node::{NodeRef, RendererDataRef};
use flight_quadbatch::{QuadBatch, QuadTransformType};
use flight_render::{NodeRenderer, RenderProxy2D};
use flight_texture::TextureUvTransform;
use flight_textureatlas::TextureAtlasRotation;

use crate::canvas_atlas_region::draw_canvas_atlas_region;
use crate::canvas_quad_material_registry::apply_canvas_material;
use crate::canvas_render_state::{
    resolve_canvas_texture_smoothing, set_canvas_global_alpha, set_canvas_image_smoothing,
};
use crate::canvas_texture_resolver::resolve_canvas_texture;
use crate::types::CanvasRenderState;

/// The quad batch renderer (TS `canvasQuadBatchRenderer`); it keeps no per-node data.
pub static CANVAS_QUAD_BATCH_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: create_canvas_quad_batch_renderer_data,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_quad_batch,
};

fn create_canvas_quad_batch_renderer_data(
    _state: &mut CanvasRenderState,
    _source: &NodeRef,
) -> Option<RendererDataRef> {
    return None;
}

/// Draws a quad batch (TS `drawCanvasQuadBatch`): each instance's atlas region, resolved through
/// the state's resolver set, at its offset (`Vector2`) or under its own transform (`Matrix3x2`)
/// composed with the proxy's, at the proxy's alpha, blend mode and material. An instance whose id
/// names no region, or whose region is empty, is skipped; a batch with no atlas texture, an
/// unresolved one or no instances draws nothing.
pub fn draw_canvas_quad_batch(
    state: &mut CanvasRenderState,
    quad_batch: &RenderProxy2D<CanvasRenderState>,
) {
    let source = quad_batch.proxy.source.read().unwrap();
    let Some(source) = source.as_any().downcast_ref::<QuadBatch>() else {
        return;
    };
    let data = &source.data;
    let Some(atlas) = &data.atlas else {
        return;
    };
    let atlas = atlas.read().unwrap();
    let Some(texture) = &atlas.texture else {
        return;
    };
    if data.instance_count == 0 {
        return;
    }
    let texture = texture.read().unwrap();
    let resolvers = state.canvas_runtime.canvas_texture_resolvers.clone();
    let Some(image) = resolve_canvas_texture(&resolvers, &*texture) else {
        return;
    };
    let Some(context) = state.context.clone() else {
        return;
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, quad_batch.proxy.blend_mode.as_deref());
    }
    let handle = &*context.handle;
    let transform = &quad_batch.transform_2d;
    let round_pixels = state.render.round_pixels;
    let stride = match data.transform_type {
        QuadTransformType::Vector2 => 2,
        QuadTransformType::Matrix3x2 => 6,
    };
    set_canvas_global_alpha(state, quad_batch.proxy.alpha);
    let smoothing =
        resolve_canvas_texture_smoothing(state, texture.texture_fields().sampler.mag_filter);
    if !smoothing {
        set_canvas_image_smoothing(state, false);
    }
    let material = quad_batch
        .proxy
        .material
        .as_ref()
        .map(|value| value.read().unwrap());
    let restore_material = apply_canvas_material(state, material.as_deref());
    handle.set_transform(
        transform.a,
        transform.b,
        transform.c,
        transform.d,
        transform.tx,
        transform.ty,
    );
    let mut local = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    let mut quad_transform = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    let count = data.instance_count.min(data.ids.len());
    for index in 0..count {
        let Some(region) = atlas.regions.get(usize::from(data.ids[index])) else {
            continue;
        };
        let region = region.read().unwrap();
        if region.width <= 0.0 || region.height <= 0.0 {
            continue;
        }
        let rotated = region.rotation != TextureAtlasRotation::None;
        let (width, height) = if rotated {
            (f64::from(region.height), f64::from(region.width))
        } else {
            (f64::from(region.width), f64::from(region.height))
        };
        let offset = index * stride;
        if offset + stride > data.transforms.len() {
            break;
        }
        if stride == 2 {
            let dx = f64::from(data.transforms[offset]);
            let dy = f64::from(data.transforms[offset + 1]);
            let (dx, dy) = if round_pixels {
                (dx.trunc(), dy.trunc())
            } else {
                (dx, dy)
            };
            draw_canvas_atlas_region(handle, &image, &region, dx, dy, width, height);
        } else {
            set_matrix_from_float32_array(&mut local, offset, &data.transforms);
            multiply_matrix(&mut quad_transform, transform, &local);
            if round_pixels {
                quad_transform.tx = (quad_transform.tx + 0.5).floor();
                quad_transform.ty = (quad_transform.ty + 0.5).floor();
            }
            handle.set_transform(
                quad_transform.a,
                quad_transform.b,
                quad_transform.c,
                quad_transform.d,
                quad_transform.tx,
                quad_transform.ty,
            );
            draw_canvas_atlas_region(handle, &image, &region, 0.0, 0.0, width, height);
        }
    }
    if restore_material {
        handle.restore();
    }
    handle.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    if !smoothing {
        set_canvas_image_smoothing(state, true);
    }
}
