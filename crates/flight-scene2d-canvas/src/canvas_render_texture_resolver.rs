//! flight-compiler: target-native

//! Resolving render-target textures to the canvas a state drew them into.

// flight-lint: allow-file(contract-vocabulary) D17 the resolver is a stored callback over the state's shared render-texture table

use std::sync::Arc;

use flight_render::RENDER_TARGET_TEXTURE_SOURCE_KIND;

use crate::canvas_render_texture::get_canvas_render_texture_image;
use crate::canvas_texture_resolver::register_canvas_texture_resolver;
use crate::types::{CanvasRenderState, CanvasTextureResolvers};

/// Registers on `resolvers` the resolver for render-target textures `state` draws into (TS
/// `registerCanvasRenderTextureResolver`): a ready render texture resolves to its target's image.
/// It reads the state's render-texture table, which it shares, so it needs no state in hand.
pub fn register_canvas_render_texture_resolver(
    resolvers: &CanvasTextureResolvers,
    state: &CanvasRenderState,
) {
    let render_textures = state.canvas_runtime.render_textures.clone();
    register_canvas_texture_resolver(
        resolvers,
        RENDER_TARGET_TEXTURE_SOURCE_KIND.to_string(),
        Some(Arc::new(move |_resolvers, texture| {
            return get_canvas_render_texture_image(&render_textures, texture);
        })),
    );
}
