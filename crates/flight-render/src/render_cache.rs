//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_entity::{EntityRuntimeSlot, Ref, allocate_entity};
use flight_geometry::{Matrix, create_matrix, inverse_matrix, multiply_matrix};
use flight_node::NodeRef;
use flight_signals::{create_signal, emit_signal};

use crate::{
    NodeRenderer, RENDER_CACHE_KIND, RenderCache, RenderCacheAdapterSignals, RenderProxy2D,
    RenderProxyAdapter, RenderState, get_render_proxy_adapter, register_node_renderer,
    set_render_proxy_adapter,
};

pub use crate::RENDER_CACHE_KIND as RenderCacheKind;

pub fn create_render_cache() -> RenderCache {
    let mut out: RenderCache = allocate_entity();
    initialize_render_cache(&mut out);
    return out;
}

pub fn create_render_cache_adapter<S: RenderState>(
    cache: Option<Ref<RenderCache>>,
) -> Ref<RenderProxyAdapter<S>> {
    let mut adapter = RenderProxyAdapter {
        runtime: EntityRuntimeSlot::default(),
        adapt: adapt_render_cache::<S>,
        cache: None,
        signals: None,
        is_cache_adapter: false,
    };
    initialize_render_cache_adapter(&mut adapter, cache);
    return Arc::new(RwLock::new(adapter));
}

/// Moves an owned render cache into the shared handle retained by render adapters.
// flight-lint: allow(conform-extra) D5: native callers must promote the source-owned cache before a render state retains it
// flight-ffi: root-state-seam
pub fn create_shared_render_cache(cache: RenderCache) -> Ref<RenderCache> {
    return Arc::new(RwLock::new(cache));
}

pub fn initialize_render_cache(out: &mut RenderCache) {
    out.kind = RENDER_CACHE_KIND.to_string();
    out.transform = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
}

pub fn initialize_render_cache_adapter<S: RenderState>(
    adapter: &mut RenderProxyAdapter<S>,
    cache: Option<Ref<RenderCache>>,
) {
    adapter.cache = cache;
    adapter.signals = None;
    adapter.adapt = adapt_render_cache::<S>;
    adapter.is_cache_adapter = true;
}

fn adapt_render_cache<S: RenderState>(
    adapter: &mut RenderProxyAdapter<S>,
    _state: &mut S,
    _source: &NodeRef,
    node: &mut RenderProxy2D<S>,
) -> Option<bool> {
    if let Some(signals) = &adapter.signals {
        emit_signal(&signals.on_prepare, &());
    }
    let cache_ref = adapter.cache.as_ref()?;
    let cache = cache_ref.read().unwrap();
    node.kind = RENDER_CACHE_KIND.to_string();
    let current = node.transform_2d.clone();
    multiply_matrix(&mut node.transform_2d, &current, &cache.transform);
    return Some(false);
}

/// The render alpha a cache state bakes `source` at, so the bake leaves out the source's own alpha:
/// the cache holds the subtree at full opacity and the composite applies the node's alpha once, as
/// group opacity. Write it to the cache state's `render_alpha` before preparing the bake. A source
/// with no positive alpha bakes at 1; it composites invisibly anyway.
pub fn compute_render_cache_bake_alpha(source: &NodeRef) -> f32 {
    let alpha = source
        .read()
        .unwrap()
        .as_appearance_node()
        .map(|value| return *value.appearance().alpha)
        .unwrap_or(1.0);
    if alpha > 0.0 {
        return 1.0 / alpha;
    }
    return 1.0;
}

pub fn enable_render_cache_adapter_signals<S: RenderState>(adapter: &Ref<RenderProxyAdapter<S>>) {
    let mut adapter = adapter.write().unwrap();
    if adapter.signals.is_none() {
        adapter.signals = Some(RenderCacheAdapterSignals {
            on_prepare: create_signal(),
        });
    }
}

pub fn get_render_proxy_cache<S: RenderState>(
    state: &S,
    source: &NodeRef,
) -> Option<Ref<RenderCache>> {
    let adapter = get_render_proxy_adapter(state, source)?;
    let adapter = adapter.read().unwrap();
    if !is_render_cache_adapter(&adapter) {
        return None;
    }
    return adapter.cache.clone();
}

pub fn is_render_cache(source: &RenderCache) -> bool {
    return source.kind == RENDER_CACHE_KIND;
}

pub fn is_render_cache_adapter<S: RenderState>(value: &RenderProxyAdapter<S>) -> bool {
    return value.is_cache_adapter;
}

pub fn register_render_cache_node_renderer<S: RenderState>(
    state: &mut S,
    renderer: &'static NodeRenderer<S>,
) {
    register_node_renderer(state, RENDER_CACHE_KIND.to_string(), renderer);
}

/// The transform a node's own clip maps through. A cached node's transform carries its cache
/// placement (the bake origin, folded in by the cache adapter so the composite lands in place), but
/// its clip is authored in the node's own space, so the placement is undone first; otherwise a
/// nonzero cache origin shifts the clip by that origin mapped through the node's world transform.
/// Any other node returns its transform.
pub fn resolve_render_proxy_clip_transform<S: RenderState>(
    state: &S,
    data: &RenderProxy2D<S>,
    source: &NodeRef,
) -> Matrix {
    if data.kind != RENDER_CACHE_KIND {
        return data.transform_2d.clone();
    }
    let Some(cache) = get_render_proxy_cache(state, source) else {
        return data.transform_2d.clone();
    };
    let mut inverse = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    inverse_matrix(&mut inverse, &cache.read().unwrap().transform);
    let mut out = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    multiply_matrix(&mut out, &data.transform_2d, &inverse);
    return out;
}

pub fn use_render_cache<S: RenderState>(
    state: &mut S,
    source: &NodeRef,
    cache: Ref<RenderCache>,
) -> Ref<RenderProxyAdapter<S>> {
    if let Some(existing) = get_render_proxy_adapter(state, source)
        && existing.read().unwrap().is_cache_adapter
    {
        existing.write().unwrap().cache = Some(cache);
        return existing;
    }
    let adapter = create_render_cache_adapter(Some(cache));
    set_render_proxy_adapter(state, source, Some(adapter.clone()));
    return adapter;
}
// flight-lint: allow-file(contract-vocabulary) D12/D17 approved generic RenderState and backend-typed callback families are IR dispatch contracts
