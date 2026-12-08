//! flight-compiler: target-native

//! Drawing the laid-out glyph instances from each bitmap text atlas page.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers dispatch over the native canvas state

use flight_bitmaptext::{BitmapText, get_bitmap_text_pages};
use flight_render::{NodeRenderer, RenderProxy2D, noop_renderer_data};
use flight_textureatlas::TextureAtlasRotation;

use crate::canvas_atlas_region::draw_canvas_atlas_region;
use crate::canvas_quad_material_registry::apply_canvas_material;
use crate::canvas_render_state::{set_canvas_global_alpha, set_canvas_image_smoothing};
use crate::canvas_texture_resolver::resolve_canvas_texture;
use crate::types::CanvasRenderState;

/// The bitmap text renderer consumes the glyph pages prepared by `update_bitmap_text`.
pub static CANVAS_BITMAP_TEXT_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<CanvasRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_sprite_text,
};

/// Draws each laid-out glyph using the resolved image for its atlas page.
// flight-lint: allow(f64) atlas region dimensions and instance offsets widen into Canvas spatial coordinates
pub fn draw_canvas_sprite_text(
    state: &mut CanvasRenderState,
    proxy: &RenderProxy2D<CanvasRenderState>,
) {
    let source = proxy.proxy.source.read().unwrap();
    let Some(text) = source.as_any().downcast_ref::<BitmapText>() else {
        return;
    };
    let pages = get_bitmap_text_pages(text);
    let Some(context) = state.context.clone() else {
        return;
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, proxy.proxy.blend_mode.as_deref());
    }
    set_canvas_global_alpha(state, proxy.proxy.alpha);
    let smoothing_enabled = state.canvas_runtime.image_smoothing_enabled;
    if !state.render.allow_smoothing {
        set_canvas_image_smoothing(state, false);
    }
    let material = proxy
        .proxy
        .material
        .as_ref()
        .map(|value| value.read().unwrap());
    let restore_material = apply_canvas_material(state, material.as_deref());
    let context = &*context.handle;
    let t = &proxy.transform_2d;
    context.set_transform(t.a, t.b, t.c, t.d, t.tx, t.ty);

    let resolvers = &state.canvas_runtime.canvas_texture_resolvers;
    for page in pages {
        if page.instance_count == 0 {
            continue;
        }
        let atlas = page.atlas.read().unwrap();
        let Some(texture) = &atlas.texture else {
            continue;
        };
        let Some(image) = resolve_canvas_texture(resolvers, &*texture.read().unwrap()) else {
            continue;
        };
        for (&id, position) in page
            .ids
            .iter()
            .zip(page.transforms.chunks_exact(2))
            .take(page.instance_count)
        {
            let Some(region) = atlas.regions.get(usize::from(id)) else {
                continue;
            };
            let region = region.read().unwrap();
            if region.width <= 0.0 || region.height <= 0.0 {
                continue;
            }
            let (mut x, mut y) = (f64::from(position[0]), f64::from(position[1]));
            if state.render.round_pixels {
                x = x.trunc();
                y = y.trunc();
            }
            let (width, height) = if region.rotation == TextureAtlasRotation::None {
                (region.width, region.height)
            } else {
                (region.height, region.width)
            };
            draw_canvas_atlas_region(
                context,
                &image,
                &region,
                x,
                y,
                f64::from(width),
                f64::from(height),
            );
        }
    }

    if restore_material {
        context.restore();
    }
    context.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    if !state.render.allow_smoothing {
        set_canvas_image_smoothing(state, smoothing_enabled);
    }
}
