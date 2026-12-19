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
use flight_render_wgpu::contract::get_wgpu_render_state_runtime;
use flight_render_wgpu::{
    WgpuEffectContext, WgpuRenderState, WgpuRenderTexturePool, begin_wgpu_frame, submit_wgpu_frame,
};
use flight_scene2d_wgpu::contract::{
    get_wgpu_render_cache_target, refresh_wgpu_render_cache, release_wgpu_render_cache,
};

use crate::contract::get_wgpu_effect_runner;
use crate::wgpu_custom_shader_effect::{create_wgpu_chain_inputs, release_wgpu_chain_inputs};

/// Capture once with a separate cache state. Enable cache rendering,
/// promote with create_shared_render_cache, then call use_render_cache to
/// substitute this snapshot for the source.
/// Bake outside a pass. A standalone bake submits its own frame.
// flight-lint: allow(conform-params) D17 Rust passes the cache proxy store separately.
pub fn bake_wgpu_effect_cache(
    state: &mut WgpuRenderState,
    cache_state: &mut WgpuRenderState,
    cache_proxies: &mut RenderProxies2D<WgpuRenderState>,
    pool: &mut WgpuRenderTexturePool,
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
    let standalone = get_wgpu_render_state_runtime(state)
        .command_encoder
        .is_none();
    if standalone {
        begin_wgpu_frame(state);
    }
    refresh_wgpu_render_cache(
        state,
        cache_state,
        cache_proxies,
        &cache,
        source,
        Some(&opts),
    );
    let target = get_wgpu_render_cache_target(state, &cache.read().unwrap())
        .expect("fresh render cache target");
    // Preserve the original for named inputs until all passes finish.
    let pool = &mut pool.effect_targets;

    let mut chain = create_wgpu_chain_inputs(target.read().unwrap().view.clone());
    let mut scratch = Vec::new();
    let mut current = target.clone();
    let mut slots = [0usize, 1];
    let mut next = 0;
    for effect in effects {
        let effect = effect.read().unwrap();
        let Some(runner) = get_wgpu_effect_runner(state, &effect.effect_fields().kind) else {
            continue;
        };
        let index = slots[next];
        if scratch.len() <= index {
            let original = target.read().unwrap();
            scratch.push(flight_render_wgpu::acquire_wgpu_texture_render_target(
                state,
                pool,
                &flight_render_wgpu::WgpuTextureRenderTargetDescriptor {
                    width: original.width.into(),
                    height: original.height.into(),
                    format: Some(original.format),
                    color_space: Some(original.color_space),
                    sample_count: None,
                },
            ));
        }
        let dest = &scratch[index];
        crate::wgpu_effect_pass::clear_wgpu_effect_target(state, &dest.read().unwrap());
        chain.run(
            &mut WgpuEffectContext {
                state,
                source: current,
                dest: dest.clone(),
                pool,
                scene_depth_texture: None,
                scene_velocity_texture: None,
            },
            &*effect,
            runner,
        );
        current = dest.clone();
        // Retire the written slot before another pass can overwrite its named texture.
        if effect.effect_fields().step_name.is_some() {
            slots[next] = slots[0].max(slots[1]) + 1;
        }
        next ^= 1;
    }
    if !scratch.is_empty() {
        let original = target.read().unwrap();
        crate::wgpu_effect_pass::clear_wgpu_effect_target(state, &original);
        crate::wgpu_effect_blit_shader::apply_wgpu_effect_blit_pass(
            state,
            &current.read().unwrap(),
            &original,
        );
    }
    release_wgpu_chain_inputs(chain, pool);
    for item in scratch {
        flight_render_wgpu::release_wgpu_texture_render_target(pool, item);
    }

    if standalone {
        submit_wgpu_frame(state);
    }
    Arc::into_inner(cache)
        .expect("unattached cache")
        .into_inner()
        .unwrap()
}

/// After submitting draws, release the snapshot and detach only its own adapter.
pub fn invalidate_wgpu_effect_cache(
    state: &mut WgpuRenderState,
    source: &NodeRef,
    cache: &Ref<RenderCache>,
) {
    if get_render_proxy_cache(state, source).is_some_and(|old| Arc::ptr_eq(&old, cache)) {
        set_render_proxy_adapter(state, source, None);
    }
    release_wgpu_render_cache(state, &cache.read().unwrap());
}
