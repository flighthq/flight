//! flight-compiler: target-native

//! Drawing 2D particle emitters: one atlas region per live particle, under its own transform.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the canvas state
// flight-lint: allow-file(f64) D1: particle transforms widen once into the f64 context lane

use flight_particleemitter::ParticleEmitter2D;
use flight_render::{NodeRenderer, RenderProxy2D, noop_renderer_data};
use flight_texture::TextureUvTransform;
use flight_textureatlas::TextureAtlasRotation;

use crate::canvas_atlas_region::draw_canvas_atlas_region;
use crate::canvas_render_state::{
    resolve_canvas_texture_smoothing, set_canvas_global_alpha, set_canvas_image_smoothing,
};
use crate::canvas_texture_resolver::resolve_canvas_texture;
use crate::types::CanvasRenderState;

/// The 2D particle emitter renderer (TS `canvasParticleEmitter2DRenderer`); it keeps no per-node
/// data.
pub static CANVAS_PARTICLE_EMITTER2D_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<CanvasRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_particle_emitter2d,
};

/// Draws a 2D particle emitter (TS `drawCanvasParticleEmitter2D`): each live particle's atlas
/// region at its position, rotation (radians) and scale, composed with the proxy transform unless
/// the emitter simulates in world space, at the proxy alpha times the particle alpha. Canvas 2D
/// has no per-pixel color multiply, so particle colors do not tint. A particle whose id names no
/// region, whose region is empty, or whose scale or alpha is zero is skipped; an emitter with no
/// atlas texture, an unresolved one or no particles draws nothing.
pub fn draw_canvas_particle_emitter2d(
    state: &mut CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) {
    let source = render_proxy.proxy.source.read().unwrap();
    let Some(source) = source.as_any().downcast_ref::<ParticleEmitter2D>() else {
        return;
    };
    let data = &source.data;
    if data.particle_count == 0 {
        return;
    }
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
    let Some(context) = state.context.clone() else {
        return;
    };
    let handle = &*context.handle;
    if let Some(apply) = state.apply_blend_mode {
        apply(state, render_proxy.proxy.blend_mode.as_deref());
    }
    let smoothing =
        resolve_canvas_texture_smoothing(state, texture.texture_fields().sampler.mag_filter);
    if !smoothing {
        set_canvas_image_smoothing(state, false);
    }
    let node_alpha = render_proxy.proxy.alpha;
    let t = &render_proxy.transform_2d;
    for index in 0..data.particle_count {
        let Some(region) = data
            .ids
            .get(index)
            .and_then(|&id| atlas.regions.get(usize::from(id)))
        else {
            continue;
        };
        let region = region.read().unwrap();
        if region.width <= 0.0 || region.height <= 0.0 {
            continue;
        }
        let tt = index * 4;
        let Some(particle) = data.transforms.get(tt..tt + 4) else {
            continue;
        };
        let alpha = data.alphas.get(index).copied().unwrap_or(0.0);
        let scale = f64::from(particle[3]);
        if scale == 0.0 || alpha <= 0.0 {
            continue;
        }
        let (px, py) = (f64::from(particle[0]), f64::from(particle[1]));
        let rotation = f64::from(particle[2]);
        let cos = rotation.cos() * scale;
        let sin = rotation.sin() * scale;
        // A world-space emitter's positions are already in pixel space: the node transform is
        // skipped.
        let (a, b, c, d, tx, ty) = if data.world_space {
            (cos, sin, -sin, cos, px, py)
        } else {
            (
                t.a * cos + t.c * sin,
                t.b * cos + t.d * sin,
                t.a * -sin + t.c * cos,
                t.b * -sin + t.d * cos,
                t.a * px + t.c * py + t.tx,
                t.b * px + t.d * py + t.ty,
            )
        };
        set_canvas_global_alpha(state, node_alpha * alpha);
        handle.set_transform(a, b, c, d, tx, ty);
        let (width, height) = if region.rotation == TextureAtlasRotation::None {
            (region.width, region.height)
        } else {
            (region.height, region.width)
        };
        draw_canvas_atlas_region(
            handle,
            &image,
            &region,
            0.0,
            0.0,
            f64::from(width),
            f64::from(height),
        );
    }
    if !smoothing {
        set_canvas_image_smoothing(state, true);
    }
}
