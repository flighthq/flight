//! flight-compiler: target-native

use std::sync::Arc;

use flight_entity::Kind;
use flight_node::{NodeRef, RendererDataRef};

use crate::{NodeRenderer, RenderProxy2D, RenderState, RetainedNodeSubmit};

pub fn copy_all_renderers_from_render_state<S: RenderState>(target: &mut S, source: &S) {
    copy_renderers_from_render_state(target, source);
    if let Some(hooks) = source.render_registries().clip_hooks {
        target.render_registries_mut().clip_hooks = Some(hooks);
    }
}

pub fn copy_render_state_registrations<S: RenderState>(target: &mut S, source: &S) {
    let source_registries = source.render_registries();
    let canvas_shape_commands = source_registries.canvas_shape_commands.clone();
    let color_adjustments = source_registries.color_adjustments;
    let color_adjustment_unsupported_guard = source_registries.color_adjustment_unsupported_guard;
    let effect_padding_resolvers = source_registries.effect_padding_resolvers.clone();
    let render_root_guard = source_registries.render_root_guard;
    let stroke_tessellator = source_registries.stroke_tessellator;
    let target_registries = target.render_registries_mut();
    target_registries.canvas_shape_commands = canvas_shape_commands;
    target_registries.color_adjustments = color_adjustments;
    target_registries.color_adjustment_unsupported_guard = color_adjustment_unsupported_guard;
    target_registries.effect_padding_resolvers = effect_padding_resolvers;
    target_registries.render_root_guard = render_root_guard;
    target_registries.stroke_tessellator = stroke_tessellator;
}

pub fn copy_renderers_from_render_state<S: RenderState>(target: &mut S, source: &S) {
    let source_table = source.render_registries().node_renderers.clone();
    let source_submits = source.render_registries().retained_node_submits.clone();
    if target.render_registries().node_renderers.entries.is_empty() {
        if source_table.entries.is_empty() {
            return;
        }
        let count = source_table.entries.len() as u32;
        target.render_registries_mut().node_renderers = source_table;
        target.render_registries_mut().retained_node_submits = source_submits;
        target.render_runtime_mut().renderer_map_id =
            target.render_runtime().renderer_map_id.wrapping_add(count);
        return;
    }

    for kind in &source_table.key_order {
        let Some(renderer) = source_table.entries.get(kind) else {
            continue;
        };
        set_node_renderer(
            target,
            kind.clone(),
            *renderer,
            source_submits.get(kind).cloned(),
        );
    }
}

pub fn noop_renderer_data<S: RenderState>(
    _state: &mut S,
    _source: &NodeRef,
) -> Option<RendererDataRef> {
    return None;
}

pub fn register_node_renderer<S: RenderState>(
    state: &mut S,
    kind: Kind,
    renderer: &'static NodeRenderer<S>,
) {
    set_node_renderer(state, kind, renderer, None);
}

pub fn register_node_renderers<S: RenderState>(
    state: &mut S,
    entries: &[(Kind, &'static NodeRenderer<S>)],
) {
    for (kind, renderer) in entries {
        register_node_renderer(state, kind.clone(), *renderer);
    }
}

/// Installs a custom submission under an existing kind. The state and any policy snapshots own
/// the callback. A replacement releases the old callback when its last reference is gone.
// flight-lint: allow(conform-extra) TS node renderers already own their closure context
pub fn register_retained_node_renderer<S: RenderState>(
    state: &mut S,
    kind: Kind,
    submit: RetainedNodeSubmit<S>,
) {
    set_node_renderer(
        state,
        kind,
        &NodeRenderer {
            format: None,
            create_data: noop_renderer_data::<S>,
            destroy_data: None,
            is_dirty: None,
            submit: submit_retained_node_renderer::<S>,
        },
        Some(submit),
    );
}

fn set_node_renderer<S: RenderState>(
    state: &mut S,
    kind: Kind,
    renderer: &'static NodeRenderer<S>,
    retained: Option<RetainedNodeSubmit<S>>,
) {
    let registries = state.render_registries_mut();
    let same_retained = match (
        registries.retained_node_submits.get(&kind),
        retained.as_ref(),
    ) {
        (None, None) => true,
        (Some(current), Some(next)) => Arc::ptr_eq(current, next),
        _ => false,
    };
    if same_retained
        && registries
            .node_renderers
            .entries
            .get(&kind)
            .is_some_and(|current| std::ptr::eq(*current, renderer))
    {
        return;
    }
    let old_submit = match retained {
        Some(submit) => {
            Arc::make_mut(&mut registries.retained_node_submits).insert(kind.clone(), submit)
        }
        None if registries.retained_node_submits.contains_key(&kind) => {
            Arc::make_mut(&mut registries.retained_node_submits).remove(&kind)
        }
        None => None,
    };
    let table = Arc::make_mut(&mut registries.node_renderers);
    if !table.entries.contains_key(&kind) {
        table.key_order.push(kind.clone());
    }
    table.entries.insert(kind, renderer);
    state.render_runtime_mut().renderer_map_id =
        state.render_runtime().renderer_map_id.wrapping_add(1);
    drop(old_submit);
}

fn submit_retained_node_renderer<S: RenderState>(state: &mut S, proxy: &RenderProxy2D<S>) {
    let submit = state
        .render_registries()
        .retained_node_submits
        .get(&proxy.proxy.kind)
        .cloned();
    if let Some(submit) = submit {
        submit(state, proxy);
    }
}
// flight-lint: allow-file(contract-vocabulary) D12/D17 approved generic RenderState and backend-typed callback families are IR dispatch contracts
