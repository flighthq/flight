//! flight-compiler: target-native

//! Drawing nine-slice sprites: the texture blitted in pieces so its border keeps its size.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the canvas state

use std::sync::{Arc, RwLock};

use flight_geometry::create_vector2;
use flight_node::{NodeRef, RendererData, RendererDataRef};
use flight_render::{NodeRenderer, RenderProxy2D};
use flight_scene2d::{Scale9Sprite, create_sprite_renderer_data, is_sprite_renderer_dirty};
use flight_texture::{TextureDimension, TextureUvTransform, TextureVariant, get_texture_view_size};

use crate::canvas_node2d::draw_canvas_scene2d;
use crate::canvas_render_state::{
    resolve_canvas_texture_smoothing, set_canvas_global_alpha, set_canvas_image_smoothing,
};
use crate::canvas_scale9_sprite_slices::{
    CANVAS_SCALE9_SPRITE_SLICE_STRIDE, write_canvas_scale9_sprite_slices,
};
use crate::canvas_texture_window_source::resolve_canvas_texture_window_source;
use crate::canvas_transform::{set_canvas_scale9_transform, set_canvas_transform};
use crate::types::CanvasRenderState;

/// The nine-slice sprite renderer (TS `canvasScale9SpriteRenderer`). A nine-slice sprite reuses
/// the sprite renderer data and its texture-identity dirty test from the scene2d sprite contract.
pub static CANVAS_SCALE9_SPRITE_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: create_canvas_scale9_sprite_renderer_data,
    destroy_data: None,
    is_dirty: Some(is_canvas_scale9_sprite_renderer_dirty),
    submit: draw_canvas_scale9_sprite,
};

fn create_canvas_scale9_sprite_renderer_data(
    _state: &mut CanvasRenderState,
    source: &NodeRef,
) -> Option<RendererDataRef> {
    let data = create_sprite_renderer_data(&*source.read().unwrap());
    return Some(Arc::new(RwLock::new(data)));
}

/// Draws a nine-slice sprite (TS `drawCanvasScale9Sprite`): its texture's view, resolved through
/// the state's resolver set, in nine blits laid out at the node's scaled size under the proxy's
/// transform with that scale removed. The grid divides the node's texture, not its children. A
/// grid that cannot apply draws the texture whole under the full transform rather than nothing.
pub fn draw_canvas_scale9_sprite(
    state: &mut CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) {
    draw_canvas_scene2d(state, render_proxy);
    let source = render_proxy.proxy.source.read().unwrap();
    let Some(sprite) = source.as_any().downcast_ref::<Scale9Sprite>() else {
        return;
    };
    let Some(texture) = &sprite.data.texture else {
        return;
    };
    if texture.read().unwrap().dimension() != TextureDimension::Texture2D {
        return;
    }
    let resolvers = state.canvas_runtime.canvas_texture_resolvers.clone();
    let Some(drawable) = resolve_canvas_texture_window_source(&resolvers, texture) else {
        return;
    };
    let texture = texture.read().unwrap();
    let mut view_size = create_vector2(0.0, 0.0);
    get_texture_view_size(&mut view_size, &*texture);
    let (source_width, source_height) = (view_size.x, view_size.y);
    if source_width <= 0.0 || source_height <= 0.0 {
        return;
    }
    let Some(context) = state.context.clone() else {
        return;
    };
    let handle = &*context.handle;
    if let Some(apply) = state.apply_blend_mode {
        apply(state, render_proxy.proxy.blend_mode.as_deref());
    }
    set_canvas_global_alpha(state, render_proxy.proxy.alpha);
    let smoothing =
        resolve_canvas_texture_smoothing(state, texture.texture_fields().sampler.mag_filter);
    if !smoothing {
        set_canvas_image_smoothing(state, false);
    }
    let (scale_x, scale_y) = (sprite.scale_x, sprite.scale_y);
    let mut slices = Vec::with_capacity(9 * CANVAS_SCALE9_SPRITE_SLICE_STRIDE);
    let slice_count = write_canvas_scale9_sprite_slices(
        &mut slices,
        source_width,
        source_height,
        &sprite.data.scale9_grid,
        source_width * scale_x,
        source_height * scale_y,
    );
    if slice_count == 0 {
        set_canvas_transform(state, handle, &render_proxy.transform_2d);
        handle.draw_image_region(
            &drawable,
            0.0,
            0.0,
            source_width,
            source_height,
            0.0,
            0.0,
            source_width,
            source_height,
        );
    } else {
        set_canvas_scale9_transform(state, handle, &render_proxy.transform_2d, scale_x, scale_y);
        for slice in slices.chunks_exact(CANVAS_SCALE9_SPRITE_SLICE_STRIDE) {
            handle.draw_image_region(
                &drawable, slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6],
                slice[7],
            );
        }
    }
    if !smoothing {
        set_canvas_image_smoothing(state, true);
    }
}

fn is_canvas_scale9_sprite_renderer_dirty(
    _state: &CanvasRenderState,
    source: &NodeRef,
    renderer_data: Option<&RendererDataRef>,
) -> bool {
    let Some(renderer_data) = renderer_data else {
        return is_sprite_renderer_dirty(&*source.read().unwrap(), None);
    };
    let mut guard = renderer_data.write().unwrap();
    let data: &mut dyn RendererData = &mut *guard;
    return is_sprite_renderer_dirty(&*source.read().unwrap(), Some(data));
}
