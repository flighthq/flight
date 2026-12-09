//! flight-compiler: target-native

//! The opt-in custom-shaded batch guard (TS `enableWgpuCustomShaderBatchGuards.ts`): when a
//! QuadBatch's or TriangleBatch's CustomShaderMaterial draws nothing, the draw reaches this guard
//! through its optional registry slot and warns once per shader key and reason.

use std::collections::HashMap;

use flight_log::{LogData, LogDataOrProvider, LogLevel, LogStateRef, LogValue, log_once};
use flight_render_wgpu::{
    WgpuRenderState, get_wgpu_render_state_runtime, get_wgpu_render_state_runtime_mut,
};

/// Whether the custom-shaded batch guard is installed on `state` (TS
/// `areWgpuCustomShaderBatchGuardsEnabled`).
pub fn are_wgpu_custom_shader_batch_guards_enabled(state: &WgpuRenderState) -> bool {
    return get_wgpu_render_state_runtime(state)
        .registries
        .custom_batch_shader_guard
        .is_some();
}

fn describe_wgpu_custom_shader_batch_status(status: &str) -> &'static str {
    return match status {
        "empty-key" => "the material has no shaderKey.",
        "missing-source" => {
            "no batch source is registered for the key on this state; call registerWgpuCustomBatchShader."
        }
        "too-many-attributes" => "the batch carries more than 5 attribute streams.",
        "invalid-attribute" => {
            "an attribute stream has a name that is not a WGSL identifier, components outside 1-4, or too few values."
        }
        "invalid-uniform" => {
            "a material uniform has more than four values or a name that is not a WGSL identifier."
        }
        "too-many-textures" => "the material names more than 2 textures.",
        _ => "a material texture name is not a WGSL identifier.",
    };
}

/// Installs the shakeable guard for custom-shaded batch draws on `state` (TS
/// `enableWgpuCustomShaderBatchGuards`): a batch whose CustomShaderMaterial draws nothing warns once
/// per shader key and reason to `log_state`, naming the fix. Idempotent.
// flight-lint: allow(conform-params) D5 caller-owned LogState replaces the TS logging singleton
pub fn enable_wgpu_custom_shader_batch_guards(
    state: &mut WgpuRenderState,
    log_state: Option<LogStateRef>,
) {
    let runtime = get_wgpu_render_state_runtime_mut(state);
    runtime.custom_batch_shader_guard_log = log_state;
    runtime.registries.custom_batch_shader_guard = Some(warn_wgpu_custom_shader_batch);
}

fn warn_wgpu_custom_shader_batch(state: &WgpuRenderState, shader_key: &str, status: &str) {
    let Some(log_state) = get_wgpu_render_state_runtime(state)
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
            describe_wgpu_custom_shader_batch_status(status)
        )),
    );
    log_once(
        &log_state,
        0.0,
        &format!("scene2d-wgpu:custom-shader-batch:{shader_key}:{status}"),
        LogLevel::Warn,
        LogDataOrProvider::Data(LogData::Record(data)),
        Some("scene2d-wgpu".to_string()),
    );
}
