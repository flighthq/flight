//! flight-compiler: target-native

//! Drawing tilemaps: one atlas region per cell, laid out on the tile grid.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the canvas state
// flight-lint: allow-file(f64) D1: tile offsets and sizes are the TS Number lane the context carries

use flight_node::{NodeRef, RendererDataRef};
use flight_render::{NodeRenderer, RenderProxy2D};
use flight_texture::TextureUvTransform;
use flight_tilemap::Tilemap;

use crate::canvas_atlas_region::draw_canvas_atlas_region;
use crate::canvas_quad_material_registry::apply_canvas_material;
use crate::canvas_render_state::{
    resolve_canvas_texture_smoothing, set_canvas_global_alpha, set_canvas_image_smoothing,
};
use crate::canvas_texture_resolver::resolve_canvas_texture;
use crate::types::CanvasRenderState;

/// The tilemap renderer (TS `canvasTilemapRenderer`); it keeps no per-node data.
pub static CANVAS_TILEMAP_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: create_canvas_tilemap_renderer_data,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_tilemap,
};

fn create_canvas_tilemap_renderer_data(
    _state: &mut CanvasRenderState,
    _source: &NodeRef,
) -> Option<RendererDataRef> {
    return None;
}

/// Draws a tilemap (TS `drawCanvasTilemap`): each cell's atlas region, resolved through the
/// state's resolver set, scaled into its tile at the cell's offset under the proxy's transform,
/// alpha, blend mode and material. A cell whose id names no region, or whose region is empty, is
/// skipped; a tilemap with no atlas texture, an unresolved one or no cells draws nothing.
pub fn draw_canvas_tilemap(
    state: &mut CanvasRenderState,
    tilemap_node: &RenderProxy2D<CanvasRenderState>,
) {
    let source = tilemap_node.proxy.source.read().unwrap();
    let Some(source) = source.as_any().downcast_ref::<Tilemap>() else {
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
    let texture = texture.read().unwrap();
    let resolvers = state.canvas_runtime.canvas_texture_resolvers.clone();
    let Some(image) = resolve_canvas_texture(&resolvers, &*texture) else {
        return;
    };
    if data.columns <= 0 || data.rows <= 0 {
        return;
    }
    let Some(context) = state.context.clone() else {
        return;
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, tilemap_node.proxy.blend_mode.as_deref());
    }
    let handle = &*context.handle;
    let round_pixels = state.render.round_pixels;
    set_canvas_global_alpha(state, tilemap_node.proxy.alpha);
    let smoothing =
        resolve_canvas_texture_smoothing(state, texture.texture_fields().sampler.mag_filter);
    if !smoothing {
        set_canvas_image_smoothing(state, false);
    }
    let material = tilemap_node
        .proxy
        .material
        .as_ref()
        .map(|value| value.read().unwrap());
    let restore_material = apply_canvas_material(state, material.as_deref());
    // The world transform applies once: tile positions are local offsets within it.
    let transform = &tilemap_node.transform_2d;
    handle.set_transform(
        transform.a,
        transform.b,
        transform.c,
        transform.d,
        transform.tx,
        transform.ty,
    );
    let columns = data.columns as usize;
    for row in 0..data.rows as usize {
        for column in 0..columns {
            let Some(&id) = data.tiles.get(row * columns + column) else {
                continue;
            };
            let Some(region) = usize::try_from(id)
                .ok()
                .and_then(|id| atlas.regions.get(id))
            else {
                continue;
            };
            let region = region.read().unwrap();
            if region.width <= 0.0 || region.height <= 0.0 {
                continue;
            }
            let dx = column as f64 * data.tile_width;
            let dy = row as f64 * data.tile_height;
            let (dx, dy) = if round_pixels {
                (dx.trunc(), dy.trunc())
            } else {
                (dx, dy)
            };
            draw_canvas_atlas_region(
                handle,
                &image,
                &region,
                dx,
                dy,
                data.tile_width,
                data.tile_height,
            );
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
