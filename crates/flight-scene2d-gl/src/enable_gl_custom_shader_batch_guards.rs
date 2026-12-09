//! flight-compiler: target-native

//! The opt-in custom-shaded batch guard (TS `enableGlCustomShaderBatchGuards.ts`): when a QuadBatch's
//! or TriangleBatch's CustomShaderMaterial draws nothing, the draw reaches this guard through its
//! optional registry slot and warns once per shader key and reason.

use std::collections::HashMap;

use flight_log::{LogData, LogDataOrProvider, LogLevel, LogStateRef, LogValue, log_once};
use flight_render_gl::GlRenderState;

/// Whether the custom-shaded batch guard is installed on `state` (TS
/// `areGlCustomShaderBatchGuardsEnabled`).
pub fn are_gl_custom_shader_batch_guards_enabled(state: &GlRenderState) -> bool {
    return state.gl_registries.custom_batch_shader_guard.is_some();
}

fn describe_gl_custom_shader_batch_status(status: &str) -> &'static str {
    return match status {
        "empty-key" => "the material has no shaderKey.",
        "missing-source" => {
            "no batch source is registered for the key on this state; call registerGlCustomBatchShader."
        }
        "compile-failed" => {
            "the composed batch program did not compile or link; check the hook source."
        }
        "too-many-attributes" => "the batch carries more than 13 attribute streams.",
        "invalid-attribute" => {
            "an attribute stream has a name that is not a GLSL identifier, components outside 1-4, or too few values."
        }
        "too-many-textures" => "the material names more than 8 textures.",
        _ => "a material texture name is not a GLSL identifier.",
    };
}

/// Installs the shakeable guard for custom-shaded batch draws on `state` (TS
/// `enableGlCustomShaderBatchGuards`): a batch whose CustomShaderMaterial draws nothing warns once per
/// shader key and reason to `log_state`, naming the fix. Idempotent.
// flight-lint: allow(conform-params) D5 caller-owned LogState replaces the TS logging singleton
pub fn enable_gl_custom_shader_batch_guards(
    state: &mut GlRenderState,
    log_state: Option<LogStateRef>,
) {
    state.gl_runtime.borrow_mut().custom_batch_shader_guard_log = log_state;
    state.gl_registries.custom_batch_shader_guard = Some(warn_gl_custom_shader_batch);
}

fn warn_gl_custom_shader_batch(state: &GlRenderState, shader_key: &str, status: &str) {
    let Some(log_state) = state
        .gl_runtime
        .borrow()
        .custom_batch_shader_guard_log
        .clone()
    else {
        return;
    };
    let mut data = HashMap::new();
    data.insert(
        "message".to_string(),
        LogValue::Str(format!(
            "CustomShaderMaterial batch with shader key \"{shader_key}\" drew nothing: {}",
            describe_gl_custom_shader_batch_status(status)
        )),
    );
    log_once(
        &log_state,
        0.0,
        &format!("scene2d-gl:custom-shader-batch:{shader_key}:{status}"),
        LogLevel::Warn,
        LogDataOrProvider::Data(LogData::Record(data)),
        Some("scene2d-gl".to_string()),
    );
}
