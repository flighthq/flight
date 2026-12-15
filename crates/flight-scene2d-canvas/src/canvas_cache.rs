//! flight-compiler: target-native

//! Render caches: a subtree baked into an offscreen canvas target the screen state owns, then
//! composited in place of the subtree.

// flight-lint: allow-file(contract-vocabulary) D17 render caches own canvas targets and caller-owned proxy stores
// flight-lint: allow-file(f64) target sizes and scene geometry are f64 canvas coordinates

use flight_entity::{Ref, get_entity_id};
use flight_geometry::{create_matrix, create_rectangle};
use flight_host::HostImageSource;
use flight_node::{NodeRef, compute_node_root_local_bounds_rectangle};
use flight_render::{
    NodeRenderer, RenderCache, RenderCacheRefreshOptions, RenderProxies2D, RenderProxy2D,
    RenderState, RenderTargetPadding, RenderTargetSize, compute_render_cache_bake_alpha,
    compute_render_cache_transform, compute_render_target_size,
    compute_scene_2d_render_target_transform, copy_all_renderers_from_render_state,
    copy_render_state_registrations, destroy_render_state, get_render_proxy_cache,
    noop_renderer_data, prepare_scene_2d_render, register_render_cache_node_renderer,
};
use flight_surface::get_surface_handle;

use crate::canvas_node2d::render_canvas_scene2d;
use crate::canvas_render_pass::{begin_canvas_render_pass, end_canvas_render_pass};
use crate::canvas_render_state::{
    create_canvas_render_state, register_canvas_render_state_teardown, set_canvas_global_alpha,
};
use crate::canvas_render_surface::get_canvas_host;
use crate::canvas_render_target::{
    create_canvas_texture_render_target, destroy_canvas_texture_render_target,
    resize_canvas_texture_render_target,
};
use crate::canvas_render_texture::destroy_canvas_render_textures;
use crate::canvas_texture_resolver::{
    lock_canvas_texture_resolver, set_canvas_texture_resolver_miss,
};
use crate::canvas_transform::set_canvas_transform;
use crate::types::{CanvasRenderState, CanvasRenderStateOptions, CanvasRenderTarget};

/// The render-cache renderer (TS `canvasRenderCacheRenderer`): composites the cache target the
/// state owns for the proxy's cache.
pub static CANVAS_RENDER_CACHE_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<CanvasRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_render_cache,
};

/// An offscreen state for baking the caches `owner_state` composites (TS
/// `createCanvasCacheState`). It snapshots the owner's renderers, clip hooks and registrations
/// and carries its rendering policy (pixel ratio, rounding, sync policy, smoothing, blend modes,
/// material renderers, effect runners), so a baked subtree looks as it would on screen, but keeps
/// its own proxies and passes. It shares the owner's resolver set, whose misses still report through the owner.
/// The caller owns the returned state and destroys it with `destroy_canvas_cache_state`.
pub fn create_canvas_cache_state(owner_state: &CanvasRenderState) -> CanvasRenderState {
    let owner = &owner_state.canvas_runtime;
    let options = CanvasRenderStateOptions {
        blend_mode_application: owner_state.apply_blend_mode,
        canvas_host: owner.canvas_host.clone(),
        canvas_texture_resolvers: Some(owner.canvas_texture_resolvers.clone()),
        effects: Some(owner.effects.clone()),
        image_smoothing_enabled: Some(owner.image_smoothing_enabled),
        image_smoothing_quality: Some(owner.image_smoothing_quality.clone()),
        material_renderers: owner.material_renderers.clone(),
        pixel_ratio: Some(owner_state.render.pixel_ratio),
        round_pixels: Some(owner_state.render.round_pixels),
        scene_graph_sync_policy: Some(owner_state.render.scene_graph_sync_policy),
        ..CanvasRenderStateOptions::default()
    };
    let mut cache_state = create_canvas_render_state(Some(&options));
    copy_all_renderers_from_render_state(&mut cache_state, owner_state);
    copy_render_state_registrations(&mut cache_state, owner_state);
    let pending = owner.pending_texture_misses.clone();
    set_canvas_texture_resolver_miss(
        &owner.canvas_texture_resolvers,
        Some(std::sync::Arc::new(move |registry, kind| {
            lock_canvas_texture_resolver(&pending).push((registry, kind));
        })),
    );
    return cache_state;
}

/// Destroys a state from `create_canvas_cache_state`: runs its teardowns, tears down its proxies'
/// renderer data and returns its own render textures' surfaces. Unlike
/// `destroy_canvas_render_state` it leaves the resolver set alone, since the owner still resolves
/// through it. A second call does nothing.
pub fn destroy_canvas_cache_state(
    cache_state: &mut CanvasRenderState,
    proxies: &mut RenderProxies2D<CanvasRenderState>,
) {
    if cache_state.canvas_runtime.destroyed {
        return;
    }
    cache_state.canvas_runtime.destroyed = true;
    let teardowns = std::mem::take(&mut cache_state.canvas_runtime.teardowns);
    for teardown in teardowns {
        teardown(cache_state);
    }
    destroy_render_state(cache_state, proxies);
    destroy_canvas_render_textures(cache_state);
}

/// Returns the surface backing `cache`'s target on `state` to its host and forgets the target (TS
/// `destroyCanvasRenderCacheTarget`); the target is invalid afterwards. A cache with no target
/// does nothing.
pub fn destroy_canvas_render_cache_target(state: &mut CanvasRenderState, cache: &RenderCache) {
    release_canvas_render_cache(state, cache);
}

fn destroy_owned_canvas_render_cache_targets(state: &mut CanvasRenderState) {
    let Some(targets) = state.canvas_runtime.render_cache_targets.take() else {
        return;
    };
    for target in targets.values() {
        destroy_canvas_texture_render_target(&mut target.write().unwrap());
    }
}

// The proxy transform already carries the cache placement (folded in by the cache adapter), so
// the target composites at the origin, under the proxy's alpha and blend mode.
fn draw_canvas_render_cache(
    state: &mut CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) {
    let Some(cache) = get_render_proxy_cache(state, &render_proxy.source) else {
        return;
    };
    let Some(target) = get_canvas_render_cache_target(state, &cache.read().unwrap()) else {
        return;
    };
    let Some(context) = state.context.clone() else {
        return;
    };
    let image = {
        let target = target.read().unwrap();
        let surface = target.surface.read().unwrap();
        let Some(handle) = get_surface_handle(&*surface) else {
            return;
        };
        HostImageSource {
            provider: handle.provider,
            handle: handle.handle,
        }
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, render_proxy.proxy.blend_mode.as_deref());
    }
    set_canvas_global_alpha(state, render_proxy.proxy.alpha);
    set_canvas_transform(state, &*context.handle, &render_proxy.transform_2d);
    context.handle.draw_image(&image, 0.0, 0.0);
}

/// Registers the render-cache renderer for the render-cache kind (TS `enableCanvasRenderCache`).
pub fn enable_canvas_render_cache(state: &mut CanvasRenderState) {
    register_render_cache_node_renderer(state, &CANVAS_RENDER_CACHE_RENDERER);
}

/// Allocates or resizes the target `state` composites for `cache` (TS
/// `ensureCanvasRenderCacheTarget`), returning it so a caller can draw custom content into its
/// context directly. For engine-baked content prefer `refresh_canvas_render_cache`. The state owns
/// the target, keyed by the cache, so one cache can be composited by several states.
pub fn ensure_canvas_render_cache_target(
    state: &mut CanvasRenderState,
    cache: &RenderCache,
    width: f64,
    height: f64,
) -> Ref<CanvasRenderTarget> {
    if let Some(target) = get_canvas_render_cache_target(state, cache) {
        resize_canvas_texture_render_target(&mut target.write().unwrap(), width, height);
        return target;
    }
    let target = create_canvas_texture_render_target(get_canvas_host(state), width, height);
    if state.canvas_runtime.render_cache_targets.is_none() {
        register_canvas_render_state_teardown(
            state,
            Box::new(destroy_owned_canvas_render_cache_targets),
        );
    }
    state
        .canvas_runtime
        .render_cache_targets
        .get_or_insert_with(Default::default)
        .insert(get_entity_id(cache), target.clone());
    return target;
}

/// The target `state` composites for `cache`, if one is allocated (TS
/// `getCanvasRenderCacheTarget`).
pub fn get_canvas_render_cache_target(
    state: &CanvasRenderState,
    cache: &RenderCache,
) -> Option<Ref<CanvasRenderTarget>> {
    return state
        .canvas_runtime
        .render_cache_targets
        .as_ref()?
        .get(&get_entity_id(cache))
        .cloned();
}

/// Bakes `source`'s subtree into `cache`'s target on `owner_state` through the offscreen
/// `cache_state`, then records on the cache the transform that places the result back in scene
/// space (TS `refreshCanvasRenderCache`). Returns whether a bake happened: the offscreen state's
/// own dirtiness decides it, honoring its sync policy, and a resized target always redraws since
/// a resize discards its pixels. It is cheap to call every frame.
// flight-lint: allow(conform-params) D17 the offscreen state's caller-owned proxy store is an explicit argument
pub fn refresh_canvas_render_cache(
    owner_state: &mut CanvasRenderState,
    cache_state: &mut CanvasRenderState,
    cache_proxies: &mut RenderProxies2D<CanvasRenderState>,
    cache: &Ref<RenderCache>,
    source: &NodeRef,
    options: Option<&RenderCacheRefreshOptions>,
) -> bool {
    let padding = options.and_then(|value| value.padding).unwrap_or(0.0);
    let min_width = options.and_then(|value| value.min_width).unwrap_or(1.0);
    let min_height = options.and_then(|value| value.min_height).unwrap_or(1.0);

    let mut bounds = create_rectangle(0.0, 0.0, 0.0, 0.0);
    compute_node_root_local_bounds_rectangle(&mut bounds, source);
    let mut size = RenderTargetSize {
        width: 0.0,
        height: 0.0,
    };
    compute_render_target_size(
        &mut size,
        &bounds,
        Some(RenderTargetPadding::Uniform(padding)),
        Some(min_width),
        Some(min_height),
    );
    let (target, resized) = {
        let cache = cache.read().unwrap();
        let existing = get_canvas_render_cache_target(owner_state, &cache);
        let resized = existing.as_ref().is_none_or(|existing| {
            let existing = existing.read().unwrap();
            f64::from(existing.width) != size.width.ceil().max(1.0)
                || f64::from(existing.height) != size.height.ceil().max(1.0)
        });
        let target = match existing {
            Some(existing) if !resized => existing,
            _ => ensure_canvas_render_cache_target(owner_state, &cache, size.width, size.height),
        };
        (target, resized)
    };

    let mut render_transform = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    compute_scene_2d_render_target_transform(
        &mut render_transform,
        source,
        &bounds,
        Some(padding),
        Some(padding),
    );
    compute_render_cache_transform(
        &mut cache.write().unwrap().transform,
        &bounds,
        Some(padding),
        Some(padding),
    );

    // An ordinary pass into the cache target that keeps its pixels: the bake clears only when it
    // redraws, so an unchanged subtree keeps its retained content.
    // The bake leaves out the node's own alpha; the composite applies it once, as group opacity.
    cache_state.render_state_mut().render_alpha = compute_render_cache_bake_alpha(source);
    let pass = begin_canvas_render_pass(cache_state, &target, None);
    let dirty = prepare_scene_2d_render(cache_state, cache_proxies, source);
    if dirty || resized {
        pass.context.handle.clear_rect(
            0.0,
            0.0,
            f64::from(pass.viewport.width),
            f64::from(pass.viewport.height),
        );
        render_canvas_scene2d(
            cache_state,
            cache_proxies,
            &pass,
            source,
            Some(&render_transform),
        );
    }
    end_canvas_render_pass(cache_state, pass);
    return dirty || resized;
}

/// Returns the surface backing `cache`'s target on `state` to its host and forgets the target (TS
/// `releaseCanvasRenderCache`). A cache with no target does nothing.
pub fn release_canvas_render_cache(state: &mut CanvasRenderState, cache: &RenderCache) {
    let target = state
        .canvas_runtime
        .render_cache_targets
        .as_mut()
        .and_then(|targets| targets.remove(&get_entity_id(cache)));
    if let Some(target) = target {
        destroy_canvas_texture_render_target(&mut target.write().unwrap());
    }
}
