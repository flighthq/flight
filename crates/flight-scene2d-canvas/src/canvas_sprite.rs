//! flight-compiler: target-native

//! Drawing sprites: a texture's view at its view size, through the state's resolver set.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the canvas state

use std::sync::{Arc, RwLock};

use flight_geometry::create_vector2;
use flight_node::{NodeRef, RendererData, RendererDataRef};
use flight_render::{NodeRenderer, RenderProxy2D};
use flight_scene2d::{Sprite, create_sprite_renderer_data, is_sprite_renderer_dirty};
use flight_texture::{Texture, TextureUvTransform, get_texture_view_size};

use crate::canvas_node2d::draw_canvas_scene2d;
use crate::canvas_render_state::{
    resolve_canvas_texture_smoothing, set_canvas_global_alpha, set_canvas_image_smoothing,
};
use crate::canvas_texture_resolver::resolve_canvas_texture;
use crate::canvas_texture_view::draw_canvas_texture_view;
use crate::canvas_transform::set_canvas_transform;
use crate::types::CanvasRenderState;

/// The sprite renderer (TS `canvasSpriteRenderer`): its data tracks the sprite's texture identity
/// so a swapped texture re-prepares the proxy.
pub static CANVAS_SPRITE_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: create_canvas_sprite_renderer_data,
    destroy_data: None,
    is_dirty: Some(is_canvas_sprite_renderer_dirty),
    submit: draw_canvas_sprite,
};

fn create_canvas_sprite_renderer_data(
    _state: &mut CanvasRenderState,
    source: &NodeRef,
) -> Option<RendererDataRef> {
    let data = create_sprite_renderer_data(&*source.read().unwrap());
    return Some(Arc::new(RwLock::new(data)));
}

/// Draws a sprite (TS `drawCanvasSprite`): its 2D texture's view, resolved through the state's
/// resolver set, at the view size under the proxy's transform, alpha and blend mode. Smoothing is
/// off for the draw when the state forbids it or the texture magnifies nearest. A sprite with no
/// texture, an unresolved one or an empty view draws nothing.
pub fn draw_canvas_sprite(
    state: &mut CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) {
    draw_canvas_scene2d(state, render_proxy);
    let source = render_proxy.proxy.source.read().unwrap();
    let Some(sprite) = source.as_any().downcast_ref::<Sprite>() else {
        return;
    };
    let Some(texture) = &sprite.data.texture else {
        return;
    };
    let texture = texture.read().unwrap();
    if !matches!(&*texture, Texture::Texture2D(_)) {
        return;
    }
    let resolvers = state.canvas_runtime.canvas_texture_resolvers.clone();
    let Some(drawable) = resolve_canvas_texture(&resolvers, &*texture) else {
        return;
    };
    let mut view_size = create_vector2(0.0, 0.0);
    get_texture_view_size(&mut view_size, &*texture);
    if view_size.x <= 0.0 || view_size.y <= 0.0 {
        return;
    }
    let Some(context) = state.context.clone() else {
        return;
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, render_proxy.proxy.blend_mode.as_deref());
    }
    set_canvas_global_alpha(state, render_proxy.proxy.alpha);
    set_canvas_transform(state, &*context.handle, &render_proxy.transform_2d);
    let smoothing =
        resolve_canvas_texture_smoothing(state, texture.texture_fields().sampler.mag_filter);
    if !smoothing {
        set_canvas_image_smoothing(state, false);
    }
    draw_canvas_texture_view(
        &*context.handle,
        &drawable,
        &*texture,
        view_size.x,
        view_size.y,
    );
    if !smoothing {
        set_canvas_image_smoothing(state, true);
    }
}

fn is_canvas_sprite_renderer_dirty(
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
