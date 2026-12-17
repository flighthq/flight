//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 GL effect recipes draw native glow targets and return Result diagnostics
//! Runs a user-authored fragment shader as a fullscreen post-process pass. The descriptor carries a
//! `shader_key` — a reference into the per-state custom-shader registry populated by
//! `register_gl_custom_shader_source` — plus a flat `uniforms` bag. The referenced fragment source
//! reads the input as `u_texture0` and writes `o_color`. If the key is unregistered the pass copies
//! the input through unchanged, so a missing shader degrades to identity.

use std::sync::Arc;

use flight_effects::{CustomShaderEffect, CustomShaderUniformValue, Effect};
use flight_registry::with_kind_map_entry;
use flight_render_gl::{
    GlRenderState, GlTextureRenderTarget, bind_gl_bitmap_texture, draw_gl_fullscreen_pass,
};
use flight_texture::TextureColorSpace;

use crate::contract::{
    GlCustomShaderSourceGuard, GlEffectContext, get_gl_effect_program,
    get_gl_effect_uniform_location, register_gl_effect,
};
use crate::gl_effect_support::{
    set_uniform_1f, set_uniform_1fv, set_uniform_2fv, set_uniform_3fv, set_uniform_4fv,
    with_gl_effect_state_runtime,
};

// Only named outputs require a copy. The alternating destinations remain available to
// subsequent passes, without letting a later write change an earlier named result.
pub(crate) struct GlChainInputs {
    step_views: std::collections::HashMap<String, glow::NativeTexture>,
    retained: Vec<GlTextureRenderTarget>,
}

const PASSTHROUGH_FRAGMENT_SRC: &str = r#"#version 300 es
precision highp float;
in vec2 v_texCoord;
uniform sampler2D u_texture0;
out vec4 o_color;
void main() {
  o_color = texture(u_texture0, v_texCoord);
}"#;

pub(crate) fn create_gl_chain_inputs(original: glow::NativeTexture) -> GlChainInputs {
    GlChainInputs {
        step_views: [(String::new(), original)].into(),
        retained: Vec::new(),
    }
}

// flight-lint: allow(hashmap-iteration) each named uniform of the bag is written exactly once (names are sorted first); upload order is unobservable
// flight-lint: allow(conform-params) The TS runner passes its scoped texture map explicitly, Rust keeps it in the native effect runtime.
pub fn apply_custom_shader_effect_to_gl(
    state: &mut GlRenderState,
    source: &GlTextureRenderTarget,
    dest: &GlTextureRenderTarget,
    effect: &CustomShaderEffect,
) -> Result<(), String> {
    let chain = with_gl_effect_state_runtime(state, |runtime| {
        effect
            .chain_inputs
            .iter()
            .flatten()
            .map(|(name, step)| {
                runtime
                    .bound_steps
                    .get(step)
                    .copied()
                    .map(|texture| (name, texture))
            })
            .collect::<Option<Vec<_>>>()
    });
    let (Some(fragment_source), Some(chain)) = (
        get_gl_custom_shader_source(state, &effect.shader_key),
        chain,
    ) else {
        let passthrough =
            get_gl_effect_program(state, "custom.passthrough", PASSTHROUGH_FRAGMENT_SRC)?;
        return draw_gl_fullscreen_pass(
            state,
            &passthrough,
            &[source.texture],
            Some(dest),
            |_gl, _p| {},
        );
    };

    let program = get_gl_effect_program(
        state,
        &format!("custom.{}", effect.shader_key),
        &fragment_source,
    )?;
    let mut inputs = vec![source.texture];
    let mut bitmap_uploads = Vec::new();
    if let Some(bitmap_inputs) = &effect.bitmap_inputs {
        for (name, bitmap) in bitmap_inputs {
            let Some(location) = get_gl_effect_uniform_location(state, &program, name) else {
                continue;
            };
            let texture = bind_gl_bitmap_texture(
                state,
                &bitmap.read().unwrap(),
                None,
                None,
                false,
                TextureColorSpace::Linear,
            )?;
            let unit = inputs.len() as i32;
            inputs.push(texture);
            bitmap_uploads.push((location, unit));
        }
    }
    for (name, texture) in chain {
        if let Some(location) = get_gl_effect_uniform_location(state, &program, name) {
            bitmap_uploads.push((location, inputs.len() as i32));
            inputs.push(texture);
        }
    }
    // Uniform locations resolve through the per-program cache before the draw borrows the state.
    // The bag is a HashMap; each name is written once, so upload order is unobservable.
    let mut uploads = Vec::new();
    if let Some(uniforms) = &effect.uniforms {
        let mut names: Vec<&String> = Vec::new();
        for name in uniforms.keys() {
            names.push(name);
        }
        names.sort();
        for name in names {
            let Some(location) = get_gl_effect_uniform_location(state, &program, name) else {
                continue;
            };
            uploads.push((location, uniforms[name].clone()));
        }
    }
    return draw_gl_fullscreen_pass(state, &program, &inputs, Some(dest), |gl, _p| {
        for (location, value) in &uploads {
            match value {
                CustomShaderUniformValue::Number(value) => {
                    set_uniform_1f(gl, Some(location), *value)
                }
                // Vector uniforms by component count; any other length uploads as a float array.
                // Matrix uniforms are intentionally out of scope for this dynamic path.
                CustomShaderUniformValue::NumberList(values) => match values.len() {
                    1 => set_uniform_1f(gl, Some(location), values[0]),
                    2 => set_uniform_2fv(gl, Some(location), values),
                    3 => set_uniform_3fv(gl, Some(location), values),
                    4 => set_uniform_4fv(gl, Some(location), values),
                    _ => set_uniform_1fv(gl, Some(location), values),
                },
            }
        }
        for (location, unit) in &bitmap_uploads {
            crate::gl_effect_support::set_uniform_1i(gl, Some(location), *unit);
        }
    });
}

/// Returns the fragment source registered under `shader_key` for this state, or `None`.
pub fn get_gl_custom_shader_source(state: &GlRenderState, shader_key: &str) -> Option<String> {
    return state
        .gl_registries
        .custom_effect_shaders
        .entries
        .get(shader_key)
        .cloned();
}

pub fn gl_custom_shader_effect_runner(
    ctx: &mut GlEffectContext<'_>,
    effect: &dyn Effect,
) -> Result<(), String> {
    let Some(effect) = effect.as_any().downcast_ref::<CustomShaderEffect>() else {
        return Ok(());
    };
    return apply_custom_shader_effect_to_gl(ctx.state, ctx.source, ctx.dest, effect);
}

/// Whether this CustomShaderEffect names a shaderKey that has source registered for the state. An
/// effect that does not still RUNS — it copies the input through unchanged.
pub fn is_gl_custom_shader_effect_resolvable(
    state: &mut GlRenderState,
    effect: &dyn Effect,
) -> bool {
    let shader_key = match effect.as_any().downcast_ref::<CustomShaderEffect>() {
        Some(effect) => effect.shader_key.clone(),
        None => match effect.get_effect_field("shaderKey") {
            Some(flight_effects::EffectValue::Text(key)) => key,
            _ => return false,
        },
    };
    return get_gl_custom_shader_source(state, &shader_key).is_some();
}

pub fn register_gl_custom_shader_effect(state: &mut GlRenderState) {
    // The resolver is what makes the identity-passthrough fallback visible.
    register_gl_effect(
        state,
        "CustomShaderEffect",
        gl_custom_shader_effect_runner,
        Some(is_gl_custom_shader_effect_resolvable),
    );
}

/// Registers a fragment shader source under `shader_key` for this state. Last write wins for the
/// source lookup, while the compiled program is cached by key — so the two disagree after a
/// re-registration of DIFFERENT source; the guard reports that divergence.
pub fn register_gl_custom_shader_source(
    state: &mut GlRenderState,
    shader_key: &str,
    fragment_source: &str,
) {
    if let Some(previous_source) = get_gl_custom_shader_source(state, shader_key)
        && previous_source != fragment_source
    {
        let guard = with_gl_effect_state_runtime(state, |runtime| {
            return runtime.custom_shader_source_guard.clone();
        });
        if let Some(guard) = guard {
            guard(state, shader_key, &previous_source, fragment_source);
        }
    }
    state.gl_registries.custom_effect_shaders = Arc::new(with_kind_map_entry(
        &state.gl_registries.custom_effect_shaders,
        shader_key.to_string(),
        fragment_source.to_string(),
    ));
}
pub(crate) fn release_gl_chain_inputs(
    chain: GlChainInputs,
    pool: &mut flight_render_gl::GlTextureRenderTargetPool,
) {
    for target in chain.retained {
        flight_render_gl::release_gl_texture_render_target(pool, target);
    }
}

/// Installs (or clears, with `None`) the re-registration guard for this state.
pub fn set_gl_custom_shader_source_guard(
    state: &GlRenderState,
    guard: Option<GlCustomShaderSourceGuard>,
) {
    with_gl_effect_state_runtime(state, |runtime| runtime.custom_shader_source_guard = guard);
}

impl GlChainInputs {
    pub(crate) fn run(
        &mut self,
        ctx: &mut GlEffectContext<'_>,
        effect: &dyn Effect,
        runner: crate::GlEffectRunner,
    ) -> Result<(), String> {
        if effect.as_any().is::<CustomShaderEffect>() {
            let swap = |state: &GlRenderState, views: &mut _| {
                with_gl_effect_state_runtime(state, |rt| std::mem::swap(&mut rt.bound_steps, views))
            };
            swap(ctx.state, &mut self.step_views);
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| runner(ctx, effect)));
            swap(ctx.state, &mut self.step_views);
            result.unwrap_or_else(|error| std::panic::resume_unwind(error))?;
        } else {
            runner(ctx, effect)?;
        }
        if let Some(name) = &effect.effect_fields().step_name {
            let pass =
                get_gl_effect_program(ctx.state, "custom.passthrough", PASSTHROUGH_FRAGMENT_SRC)?;
            let target =
                crate::gl_effect_support::acquire_gl_effect_target(ctx.state, ctx.pool, ctx.dest)?;
            flight_render_gl::clear_gl_render_target(
                &target,
                &flight_render::RenderTargetClear {
                    color: Some([0.; 4]),
                    ..Default::default()
                },
            );
            self.step_views.insert(name.clone(), target.texture);
            self.retained.push(target);
            draw_gl_fullscreen_pass(
                ctx.state,
                &pass,
                &[ctx.dest.texture],
                Some(self.retained.last().unwrap()),
                |_, _| {},
            )?;
        }
        Ok(())
    }
}
