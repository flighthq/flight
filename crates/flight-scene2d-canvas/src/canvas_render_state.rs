//! flight-compiler: target-native

//! The canvas renderer's state: how to draw — the registries, the texture resolver set, the
//! smoothing policy — while where to draw is a target bound by a render pass.

// flight-lint: allow-file(contract-vocabulary) D17 the canvas state owns host Canvas 2D context handles, boxed teardown callbacks and the shared resolver set its miss seam closes over

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use flight_registry::KindMap;
use flight_render::{
    RenderProxies2D, RenderRegistries, RenderStateFields, RenderStateRuntime, destroy_render_state,
    emit_render_registry_miss,
};
use flight_texture::TextureFilter;

use crate::canvas_render_texture::destroy_canvas_render_textures;
use crate::canvas_texture_resolver::{
    create_canvas_texture_resolvers, destroy_canvas_texture_resolvers,
    lock_canvas_texture_resolver, set_canvas_texture_resolver_miss,
};
use crate::canvas_texture_view::is_canvas_texture_filter_nearest;
use crate::types::{
    CanvasRenderState, CanvasRenderStateOptions, CanvasRenderStateRuntime,
    CanvasRenderStateTeardown, CanvasTextureResolvers,
};

/// A canvas render state (TS `createCanvasRenderState`). It takes no context: the target a pass
/// binds supplies one, so one state draws to several canvases. It shares the options' resolver set
/// or creates its own over the options' canvas host, and points that set's miss seam at the
/// state's registry-miss signal. Smoothing defaults on at `high` quality.
pub fn create_canvas_render_state(options: Option<&CanvasRenderStateOptions>) -> CanvasRenderState {
    let defaults = CanvasRenderStateOptions::default();
    let options = options.unwrap_or(&defaults);
    let resolvers = match (&options.canvas_texture_resolvers, &options.canvas_host) {
        (Some(resolvers), _) => resolvers.clone(),
        (None, Some(canvas_host)) => create_canvas_texture_resolvers(canvas_host.clone()),
        (None, None) => flight_entity::throw_type_error(
            "createCanvasRenderState: pass canvasTextureResolvers or a canvasHost to create them",
        ),
    };
    let mut render = RenderStateFields::default();
    render.pixel_ratio = options.pixel_ratio.unwrap_or(1.0);
    render.round_pixels = options.round_pixels.unwrap_or(false);
    render.scene_graph_sync_policy = options.scene_graph_sync_policy.unwrap_or_default();
    let runtime = create_canvas_render_state_runtime(resolvers);
    let pending = runtime.pending_texture_misses.clone();
    set_canvas_texture_resolver_miss(
        &runtime.canvas_texture_resolvers,
        Some(Arc::new(move |registry, kind| {
            lock_canvas_texture_resolver(&pending).push((registry, kind));
        })),
    );
    let mut state = CanvasRenderState {
        render,
        runtime: RenderStateRuntime::default(),
        registries: build_canvas_render_registries(options),
        apply_blend_mode: options.blend_mode_application,
        canvas_runtime: runtime,
        context: None,
        css_filter_resolver: None,
    };
    state.canvas_runtime.canvas_host = options.canvas_host.clone();
    state.canvas_runtime.image_smoothing_enabled = options.image_smoothing_enabled.unwrap_or(true);
    state.canvas_runtime.image_smoothing_quality = options
        .image_smoothing_quality
        .clone()
        .unwrap_or_else(|| "high".to_string());
    state.canvas_runtime.material_renderers = options.material_renderers.clone();
    if let Some(effects) = &options.effects {
        state.canvas_runtime.effects = effects.clone();
    }
    return state;
}

/// The canvas machinery for a state over `canvas_texture_resolvers` (TS
/// `createCanvasRenderStateRuntime`): no pass open, nothing composited yet, smoothing on.
pub fn create_canvas_render_state_runtime(
    canvas_texture_resolvers: Arc<CanvasTextureResolvers>,
) -> CanvasRenderStateRuntime {
    return CanvasRenderStateRuntime {
        canvas_blend_effect_backdrops: None,
        canvas_host: None,
        canvas_texture_resolvers,
        current_alpha: f32::NAN,
        current_blend_mode: None,
        current_render_target: None,
        css_filters: HashMap::new(),
        destroyed: false,
        effects: KindMap {
            entries: HashMap::new(),
            key_order: Vec::new(),
        },
        image_smoothing_enabled: true,
        image_smoothing_quality: "high".to_string(),
        material_renderers: None,
        next_pass_id: 0,
        pass_stack: Vec::new(),
        pending_texture_misses: Arc::new(Mutex::new(Vec::new())),
        render_cache_targets: None,
        render_textures: Arc::new(Mutex::new(HashMap::new())),
        teardowns: Vec::new(),
    };
}

// The state owns its tables: each is copied out of the options rather than shared with them.
fn build_canvas_render_registries(
    options: &CanvasRenderStateOptions,
) -> RenderRegistries<CanvasRenderState> {
    let source = &options.render_registries;
    return RenderRegistries {
        canvas_shape_commands: source
            .canvas_shape_commands
            .as_ref()
            .map(|value| Arc::new(value.clone())),
        clip_hooks: source.clip_hooks,
        color_adjustments: source.color_adjustments.flatten(),
        color_adjustment_unsupported_guard: source.color_adjustment_unsupported_guard.flatten(),
        effect_padding_resolvers: source
            .effect_padding_resolvers
            .as_ref()
            .map(|value| Arc::new(value.clone())),
        node_renderers: Arc::new(source.node_renderers.clone().unwrap_or_else(|| KindMap {
            entries: HashMap::new(),
            key_order: Vec::new(),
        })),
        retained_node_submits: Arc::default(),
        render_root_guard: source.render_root_guard.flatten(),
        skinned_mesh_bounds_guard: None,
        stroke_tessellator: source.stroke_tessellator.flatten(),
    };
}

/// Runs the state's teardowns, tears down its proxies' renderer data, returns its render textures'
/// surfaces and frees what its resolver set owns (TS `destroyCanvasRenderState`). A second call
/// does nothing.
pub fn destroy_canvas_render_state(
    state: &mut CanvasRenderState,
    proxies: &mut RenderProxies2D<CanvasRenderState>,
) {
    if state.canvas_runtime.destroyed {
        return;
    }
    state.canvas_runtime.destroyed = true;
    let teardowns = std::mem::take(&mut state.canvas_runtime.teardowns);
    for teardown in teardowns {
        teardown(state);
    }
    destroy_render_state(state, proxies);
    destroy_canvas_render_textures(state);
    destroy_canvas_texture_resolvers(&state.canvas_runtime.canvas_texture_resolvers);
}

/// Reports, through the state's registry-miss signal, every texture source kind its resolver set
/// found no resolver for since the last report. `end_canvas_render_pass` reports them; a caller
/// resolving outside a pass reports them here.
pub fn emit_canvas_render_state_texture_misses(state: &mut CanvasRenderState) {
    let misses = std::mem::take(&mut *lock_canvas_texture_resolver(
        &state.canvas_runtime.pending_texture_misses,
    ));
    for (registry, kind) in misses {
        emit_render_registry_miss(state, registry, kind);
    }
}

/// Borrows the canvas runtime that belongs to this render state.
pub fn get_canvas_render_state_runtime(state: &CanvasRenderState) -> &CanvasRenderStateRuntime {
    return &state.canvas_runtime;
}

/// The state's resolver set (TS `getCanvasRenderStateTextureResolvers`), which a shape rasterizer
/// on another backend can share so both resolve one texture through one cache.
pub fn get_canvas_render_state_texture_resolvers(
    state: &CanvasRenderState,
) -> &Arc<CanvasTextureResolvers> {
    return &get_canvas_render_state_runtime(state).canvas_texture_resolvers;
}

/// Adds `teardown` to what `destroy_canvas_render_state` runs (TS
/// `registerCanvasRenderStateTeardown`).
pub fn register_canvas_render_state_teardown(
    state: &mut CanvasRenderState,
    teardown: CanvasRenderStateTeardown,
) {
    state.canvas_runtime.teardowns.push(teardown);
}

/// Whether a texture magnified with `mag_filter` draws smoothed (TS
/// `resolveCanvasTextureSmoothing`): only when the state allows smoothing and the filter is not
/// nearest.
pub fn resolve_canvas_texture_smoothing(
    state: &CanvasRenderState,
    mag_filter: TextureFilter,
) -> bool {
    return state.render.allow_smoothing && !is_canvas_texture_filter_nearest(mag_filter);
}

/// Writes the context's global alpha unless it already holds `alpha` (TS `setCanvasGlobalAlpha`).
pub fn set_canvas_global_alpha(state: &mut CanvasRenderState, alpha: f32) {
    if state.canvas_runtime.current_alpha == alpha {
        return;
    }
    state.canvas_runtime.current_alpha = alpha;
    if let Some(context) = &state.context {
        context.handle.set_global_alpha(alpha);
    }
}

/// Turns the context's image smoothing on or off unless it already is (TS
/// `setCanvasImageSmoothing`).
pub fn set_canvas_image_smoothing(state: &mut CanvasRenderState, enabled: bool) {
    if state.canvas_runtime.image_smoothing_enabled == enabled {
        return;
    }
    state.canvas_runtime.image_smoothing_enabled = enabled;
    if let Some(context) = &state.context {
        context.handle.set_image_smoothing_enabled(enabled);
    }
}
