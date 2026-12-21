//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 GL effect recipes draw native glow targets and return Result diagnostics
//! Runs a user-authored fragment shader as a fullscreen post-process pass. The descriptor carries a
//! `shader_key` — a reference into the per-state custom-shader registry populated by
//! `register_gl_custom_shader_source` — plus a flat `uniforms` bag. The referenced fragment source
//! reads the input as `u_texture0` and writes `o_color`. If the key is unregistered the pass copies
//! the input through unchanged, so a missing shader degrades to identity.

use std::sync::Arc;

use flight_effects::{
    CustomShaderEffect, CustomShaderUniformValue, Effect, resolve_custom_shader_effect_bitmap_input,
};
use flight_registry::with_kind_map_entry;
use flight_render_gl::{
    GlRenderState, GlTextureRenderTarget, bind_gl_bitmap_texture, draw_gl_fullscreen_pass,
};
use flight_texture::TextureColorSpace;
use glow::HasContext;

use crate::contract::{
    GlCustomShaderSourceGuard, GlEffectContext, get_gl_effect_program,
    get_gl_effect_uniform_location, register_gl_effect,
};
use crate::gl_effect_support::{
    set_uniform_1f, set_uniform_1fv, set_uniform_2fv, set_uniform_3fv, set_uniform_4fv,
    with_gl_effect_state_runtime,
};

// The drivers keep named destinations leased until the chain finishes.
pub(crate) struct GlChainInputs {
    step_views: std::collections::HashMap<String, glow::NativeTexture>,
}

struct GlInputSampler {
    gl: std::rc::Rc<glow::Context>,
    unit: u32,
    previous: Option<glow::NativeSampler>,
    sampler: glow::NativeSampler,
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
    let mut names = vec![""];
    let mut inputs = vec![source.texture];
    let mut bitmap_uploads = Vec::new();
    if let Some(bitmap_inputs) = &effect.bitmap_inputs {
        for (name, bitmap) in bitmap_inputs {
            let Some(location) = get_gl_effect_uniform_location(state, &program, name) else {
                continue;
            };
            let texture = bind_gl_bitmap_texture(
                state,
                &resolve_custom_shader_effect_bitmap_input(effect, name, bitmap)
                    .read()
                    .unwrap(),
                None,
                None,
                false,
                TextureColorSpace::Linear,
            )?;
            let unit = inputs.len() as i32;
            names.push(name.as_str());
            inputs.push(texture);
            bitmap_uploads.push((location, unit));
        }
    }
    for (name, texture) in chain {
        if let Some(location) = get_gl_effect_uniform_location(state, &program, name) {
            bitmap_uploads.push((location, inputs.len() as i32));
            names.push(name.as_str());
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
    // Separate sampler objects let two inputs read the same texture with different policies.
    let mut overrides = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let filter = effect
            .input_filters
            .iter()
            .flatten()
            .find(|(key, _)| key == name);
        let mode = effect
            .input_address_modes
            .iter()
            .flatten()
            .find(|(key, _)| key == name);
        if filter.is_none() && mode.is_none() {
            continue;
        }
        let filter = if filter.is_some_and(|(_, v)| v == "nearest") {
            glow::NEAREST
        } else {
            glow::LINEAR
        };
        let wrap = match mode.map(|(_, v)| v.as_str()) {
            Some("repeat") => glow::REPEAT,
            Some("mirror-repeat") => glow::MIRRORED_REPEAT,
            _ => glow::CLAMP_TO_EDGE,
        };
        overrides.push(GlInputSampler::bind(
            state.gl.clone(),
            index as u32,
            filter,
            wrap,
        )?);
    }
    return draw_gl_fullscreen_pass(state, &program, &inputs, Some(dest), |gl, _p| {
        let blend = crate::gl_effect_support::set_blend_func;
        match effect.blend_preset.as_deref() {
            Some("replace") => blend(gl, glow::ONE, glow::ZERO),
            Some("straight-alpha") => {
                // SAFETY: the fullscreen pass owns blend state and restores it after the draw.
                unsafe {
                    gl.blend_func_separate(
                        glow::SRC_ALPHA,
                        glow::ONE_MINUS_SRC_ALPHA,
                        glow::ONE,
                        glow::ONE_MINUS_SRC_ALPHA,
                    );
                }
            }
            Some("multiply") => blend(gl, glow::DST_COLOR, glow::ONE_MINUS_SRC_ALPHA),
            Some("screen") => blend(gl, glow::ONE, glow::ONE_MINUS_SRC_COLOR),
            Some(preset @ ("darken" | "lighten" | "subtract")) => {
                blend(gl, glow::ONE, glow::ONE);
                // SAFETY: the fullscreen pass owns blend state and restores it after the draw.
                unsafe {
                    gl.blend_equation(match preset {
                        "darken" => glow::MIN,
                        "lighten" => glow::MAX,
                        _ => glow::FUNC_REVERSE_SUBTRACT,
                    });
                }
            }
            Some("normal" | "premul" | "premultiplied-alpha") => {
                blend(gl, glow::ONE, glow::ONE_MINUS_SRC_ALPHA)
            }
            Some("add") => blend(gl, glow::ONE, glow::ONE),
            Some("erase") => blend(gl, glow::ZERO, glow::ONE_MINUS_SRC_ALPHA),
            _ => {}
        }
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
            self.step_views.insert(name.clone(), ctx.dest.texture);
        }
        Ok(())
    }
}

// flight-lint: allow(sugar-delegates) Native sampler scope restores GL state even if a draw fails.
impl GlInputSampler {
    fn bind(
        gl: std::rc::Rc<glow::Context>,
        unit: u32,
        filter: u32,
        wrap: u32,
    ) -> Result<Self, String> {
        // SAFETY: the current render context owns the sampler and all units in this pass.
        unsafe {
            let sampler = gl.create_sampler()?;
            gl.sampler_parameter_i32(sampler, glow::TEXTURE_MIN_FILTER, filter as i32);
            gl.sampler_parameter_i32(sampler, glow::TEXTURE_MAG_FILTER, filter as i32);
            gl.sampler_parameter_i32(sampler, glow::TEXTURE_WRAP_S, wrap as i32);
            gl.sampler_parameter_i32(sampler, glow::TEXTURE_WRAP_T, wrap as i32);
            let active = gl.get_parameter_i32(glow::ACTIVE_TEXTURE);
            gl.active_texture(glow::TEXTURE0 + unit);
            let previous = gl.get_parameter_sampler(glow::SAMPLER_BINDING);
            gl.active_texture(active as u32);
            gl.bind_sampler(unit, Some(sampler));
            Ok(Self {
                gl,
                unit,
                previous,
                sampler,
            })
        }
    }
}

impl Drop for GlInputSampler {
    // flight-lint: allow(sugar-delegates) Drop restores the GL unit and deletes this draw-local sampler.
    fn drop(&mut self) {
        // SAFETY: this draw-local guard drops on the same thread with the same context current.
        unsafe {
            self.gl.bind_sampler(self.unit, self.previous);
            self.gl.delete_sampler(self.sampler);
        }
    }
}
