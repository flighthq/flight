//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 backend targets and caller-owned cache references
use std::sync::Arc;

use flight_effects::{EffectRef, compute_effect_padding};
use flight_entity::Ref;
use flight_node::NodeRef;
use flight_render::{
    EffectPadding, RenderCache, RenderCacheRefreshOptions, RenderProxies2D, create_render_cache,
    create_shared_render_cache, get_render_proxy_cache, set_render_proxy_adapter,
};
use flight_render_gl::{GlRenderState, GlRenderTexturePool};
use flight_scene2d_gl::contract::{
    get_gl_render_cache_target, refresh_gl_render_cache, release_gl_render_cache,
};

use crate::contract::{GlEffectContext, get_gl_effect_runner};
use crate::gl_custom_shader_effect::create_gl_chain_inputs;

/// Capture once with a separate cache state. Enable cache rendering,
/// promote with create_shared_render_cache, then call use_render_cache to
/// substitute this snapshot for the source.
/// Bake during an active frame, outside a draw pass.
// flight-lint: allow(conform-params) D17 Rust passes the cache proxy store separately.
pub fn bake_gl_effect_cache(
    state: &mut GlRenderState,
    cache_state: &mut GlRenderState,
    cache_proxies: &mut RenderProxies2D<GlRenderState>,
    pool: &mut GlRenderTexturePool,
    source: &NodeRef,
    effects: &[EffectRef],
    options: Option<&RenderCacheRefreshOptions>,
) -> RenderCache {
    let mut padding = EffectPadding {
        left: 0.,
        right: 0.,
        top: 0.,
        bottom: 0.,
    };
    compute_effect_padding(&mut padding, state, effects);
    let mut opts = options.copied().unwrap_or_default();
    opts.padding = Some(
        opts.padding
            .unwrap_or(0.)
            .max(padding.left)
            .max(padding.right)
            .max(padding.top)
            .max(padding.bottom)
            .ceil(),
    );
    let cache = create_shared_render_cache(create_render_cache());
    refresh_gl_render_cache(
        state,
        cache_state,
        cache_proxies,
        &cache,
        source,
        Some(&opts),
    );
    let target = get_gl_render_cache_target(state, &cache.read().unwrap())
        .expect("fresh render cache target");
    // Preserve the original for named inputs until all passes finish.
    let pool = &mut pool.effect_targets;
    let original = target.borrow();
    let mut chain = create_gl_chain_inputs(original.texture);
    let mut scratch = Vec::new();
    let result = flight_render_gl::with_gl_render_state(state, |state| -> Result<(), String> {
        let mut current = None;
        let clear = flight_render::RenderTargetClear {
            color: Some([0.; 4]),
            ..Default::default()
        };
        let mut slots = [0usize, 1];
        let mut next = 0;
        for effect in effects {
            let effect = effect.read().unwrap();
            let Some(runner) = get_gl_effect_runner(state, &effect.effect_fields().kind) else {
                continue;
            };
            let index = slots[next];
            if scratch.len() <= index {
                scratch.push(crate::gl_effect_support::acquire_gl_effect_target(
                    state, pool, &original,
                )?);
            }
            let dest = &scratch[index];
            flight_render_gl::clear_gl_render_target(dest, &clear);
            chain.run(
                &mut GlEffectContext {
                    state,
                    source: current.map_or(&*original, |i: usize| &scratch[i]),
                    dest,
                    pool,
                    scene_depth_texture: None,
                    scene_velocity_texture: None,
                },
                &*effect,
                runner,
            )?;
            current = Some(index);
            // Retire the written slot before another pass can overwrite its named texture.
            if effect.effect_fields().step_name.is_some() {
                slots[next] = slots[0].max(slots[1]) + 1;
            }
            next ^= 1;
        }
        if let Some(last) = current {
            flight_render_gl::clear_gl_render_target(&*original, &clear);
            crate::gl_effect_blit_shader::apply_gl_effect_blit_pass(
                state,
                &scratch[last],
                &original,
            )?;
        }
        Ok(())
    });
    for item in scratch {
        flight_render_gl::release_gl_texture_render_target(pool, item);
    }
    drop(original);
    if let Err(error) = result {
        release_gl_render_cache(state, &cache.read().unwrap());
        flight_entity::throw_error(&error);
    }

    Arc::into_inner(cache)
        .expect("unattached cache")
        .into_inner()
        .unwrap()
}

/// After submitting draws, release the snapshot and detach only its own adapter.
pub fn invalidate_gl_effect_cache(
    state: &mut GlRenderState,
    source: &NodeRef,
    cache: &Ref<RenderCache>,
) {
    if get_render_proxy_cache(state, source).is_some_and(|old| Arc::ptr_eq(&old, cache)) {
        set_render_proxy_adapter(state, source, None);
    }
    release_gl_render_cache(state, &cache.read().unwrap());
}
