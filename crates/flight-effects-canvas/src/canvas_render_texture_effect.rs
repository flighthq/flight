//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 render-texture effect application writes scene2d-canvas render-texture targets and dispatches the open Effect family

//! Applying registered canvas effect runners from one completed render texture into another.

use std::any::Any;
use std::sync::PoisonError;

use flight_effects::EffectRef;
use flight_entity::{Ref, get_entity_id, throw_error};
use flight_render::{RenderTarget, RenderTexture};
use flight_scene2d_canvas::{
    CanvasRenderState, CanvasRenderTarget, CanvasRenderTexturePool,
    get_canvas_render_texture_target, write_canvas_render_texture_target,
};

use crate::canvas_effect_registry::get_canvas_effect_runner;
use crate::types::{CanvasEffectContext, CanvasEffectRunner};

/// Runs the registered canvas runners for `effects` from `source` into `dest` (TS
/// `applyCanvasEffectsToRenderTexture`). `owner_state` owns the render textures; runners are looked
/// up and run on `effect_state`, or on `owner_state` when `None`. `scratch` is the one distinct
/// lease the chain ping-pongs through, chosen by parity so the last registered effect writes `dest`.
/// Returns `false`, writing nothing, when the source has no ready target or no effect has a runner.
/// Source, destination and scratch must be distinct render textures.
// flight-lint: allow(conform-params) D17 Rust names the effect state optionally because one state cannot be borrowed as both owner and runner state
pub fn apply_canvas_effects_to_render_texture(
    owner_state: &mut CanvasRenderState,
    effect_state: Option<&CanvasRenderState>,
    pool: &mut CanvasRenderTexturePool,
    source: &RenderTexture,
    dest: &mut RenderTexture,
    scratch: &mut RenderTexture,
    effects: &[EffectRef],
) -> bool {
    let source_id = get_canvas_render_texture_target_id(source);
    let dest_id = get_canvas_render_texture_target_id(dest);
    let scratch_id = get_canvas_render_texture_target_id(scratch);
    if (source_id.is_some() && (source_id == dest_id || source_id == scratch_id))
        || (dest_id.is_some() && dest_id == scratch_id)
    {
        throw_error(
            "applyCanvasEffectsToRenderTexture: source, destination, and scratch must be distinct",
        );
    }
    let Some(source_target) = get_canvas_render_texture_target(owner_state, source) else {
        return false;
    };
    let lookup_state: &CanvasRenderState = effect_state.unwrap_or(owner_state);
    let mut operations: Vec<(EffectRef, CanvasEffectRunner)> = Vec::new();
    for effect in effects {
        let kind = effect
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .effect_fields()
            .kind
            .clone();
        if let Some(runner) = get_canvas_effect_runner(lookup_state, &kind) {
            operations.push((effect.clone(), runner));
        }
    }
    if operations.is_empty() {
        return false;
    }

    let mut current: Ref<CanvasRenderTarget> = source_target;
    let count = operations.len();
    for (index, (effect, runner)) in operations.iter().enumerate() {
        let output: &mut RenderTexture = if (count - index) % 2 == 1 {
            &mut *dest
        } else {
            &mut *scratch
        };
        let input = current.clone();
        write_canvas_render_texture_target(owner_state, output, |state, target| {
            let effect = effect.read().unwrap_or_else(PoisonError::into_inner);
            let mut context = CanvasEffectContext {
                state: effect_state.unwrap_or(state),
                source: &input,
                dest: target,
                pool: &mut pool.effect_targets,
            };
            runner(&mut context, &*effect);
        });
        let Some(next) = get_canvas_render_texture_target(owner_state, output) else {
            return false;
        };
        current = next;
    }
    return true;
}

// A render texture's identity is its render target source, which every handle on the same pixels
// shares; `None` for a texture with no render target behind it.
fn get_canvas_render_texture_target_id(render_texture: &RenderTexture) -> Option<u64> {
    let source = render_texture.source.as_ref()?;
    let source = source.read().unwrap_or_else(PoisonError::into_inner);
    let target = (&*source as &dyn Any).downcast_ref::<RenderTarget>()?;
    return Some(get_entity_id(target));
}
