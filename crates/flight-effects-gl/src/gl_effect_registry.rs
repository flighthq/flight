//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 GL effect registry dispatches over the open Effect family through the render-gl registration slot
//! Per-state registry mapping an effect `kind` string to its GL runner — the material-renderer
//! pattern one tier up. Registration is opt-in and dispatch is a map lookup, so there is no
//! monolithic switch. Register an alternative runner under the same key to swap algorithms. A
//! built-in `register_gl_<kind>_effect` wrapper is pure ergonomics: it calls `register_gl_effect`
//! with the literal kind and public default runner.
//!
//! The registrations live in render-gl's `GlRenderRegistries.effects` table (TS
//! `registries.effects`), which render-gl holds opaquely: the value type is owned here.

use std::sync::Arc;

use flight_effects::Effect;
use flight_registry::with_kind_map_entry;
use flight_render_gl::GlRenderState;

use crate::contract::{GlEffectRegistration, GlEffectResolver, GlEffectRunner};

/// Applies a registered effect synchronously using a temporary target pool. Both targets
/// and any scene attachments must belong to the current context. Restores the drawing
/// state and releases intermediate textures on errors and runner panics.
// flight-lint: allow(conform-extra) Native dispatch scopes raw GL scene textures and temporary targets to one synchronous runner call
pub fn apply_registered_gl_effect(
    state: &mut GlRenderState,
    kind: &str,
    source: &flight_render_gl::GlTextureRenderTarget,
    destination: &flight_render_gl::GlTextureRenderTarget,
    effect: &dyn Effect,
    scene_depth_texture: Option<glow::NativeTexture>,
    scene_velocity_texture: Option<glow::NativeTexture>,
) -> bool {
    use flight_render_gl::{
        create_gl_texture_render_target_pool, destroy_gl_texture_render_target_pool,
        with_gl_render_state,
    };
    use glow::HasContext;
    let Some(runner) = get_gl_effect_runner(state, kind) else {
        return false;
    };
    if source.destroyed
        || destination.destroyed
        || source.texture == destination.texture
        || scene_depth_texture == Some(destination.texture)
        || scene_velocity_texture == Some(destination.texture)
        || state.gl_runtime.borrow().current_pass.is_some()
    {
        return false;
    }
    if !std::rc::Rc::ptr_eq(&state.gl, &source.gl)
        || !std::rc::Rc::ptr_eq(&state.gl, &destination.gl)
    {
        return false;
    }
    // SAFETY: the caller has made the owning context current for this synchronous operation.
    for _ in 0..8 {
        if unsafe { state.gl.get_error() } == glow::NO_ERROR {
            break;
        }
    }
    let mut pool = create_gl_texture_render_target_pool();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        with_gl_render_state(state, |state| {
            let mut context = crate::GlEffectContext {
                state,
                source,
                dest: destination,
                pool: &mut pool,
                scene_depth_texture,
                scene_velocity_texture,
            };
            return runner(&mut context, effect);
        })
    }));
    destroy_gl_texture_render_target_pool(&mut pool);
    // SAFETY: the same context remains current after the state bracket exits.
    let clean = unsafe { state.gl.get_error() } == glow::NO_ERROR;
    return matches!(result, Ok(Ok(()))) && clean;
}

fn get_gl_effect_registration(state: &GlRenderState, kind: &str) -> Option<GlEffectRegistration> {
    return state
        .gl_registries
        .effects
        .entries
        .get(kind)
        .and_then(|value| value.downcast_ref::<GlEffectRegistration>())
        .copied();
}

pub fn get_gl_effect_runner(state: &GlRenderState, kind: &str) -> Option<GlEffectRunner> {
    return get_gl_effect_registration(state, kind).map(|entry| entry.runner);
}

/// Returns true if a runner is registered for the given kind in this state. Use to validate an
/// effect chain before dispatching — the pipeline silently skips unregistered kinds.
pub fn has_gl_effect_runner(state: &GlRenderState, kind: &str) -> bool {
    return get_gl_effect_registration(state, kind).is_some();
}

/// Whether this specific effect INSTANCE can resolve into a real pass — a separate axis from
/// whether its kind has a runner. A kind registered without a resolver is always resolvable; an
/// unregistered kind is not resolvable because there is nothing to resolve it with.
pub fn is_gl_effect_resolvable(state: &mut GlRenderState, effect: &dyn Effect) -> bool {
    let Some(entry) = get_gl_effect_registration(state, &effect.effect_fields().kind) else {
        return false;
    };
    return match entry.is_resolvable {
        None => true,
        Some(is_resolvable) => is_resolvable(state, effect),
    };
}

/// Registers `runner` (and the optional per-instance `is_resolvable` query) under `kind`. The
/// registration table is replaced, never mutated, so a state derived earlier keeps its snapshot.
pub fn register_gl_effect(
    state: &mut GlRenderState,
    kind: &str,
    runner: GlEffectRunner,
    is_resolvable: Option<GlEffectResolver>,
) {
    let registration: flight_entity::UnknownValue = Arc::new(GlEffectRegistration {
        is_resolvable,
        runner,
    });
    state.gl_registries.effects = Arc::new(with_kind_map_entry(
        &state.gl_registries.effects,
        kind.to_string(),
        registration,
    ));
}
