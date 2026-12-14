//! flight-compiler: target-native

#[cfg(feature = "wgpu-effects")]
use flight_effects_wgpu::{WgpuCustomShaderEffectBindings, register_wgpu_custom_shader_source};
#[cfg(feature = "wgpu-effects")]
use flight_render_wgpu::WgpuRenderState;

/// The WebGPU shader stage supplied to the GLSL frontend.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum GlslShaderStage {
    Compute,
    Fragment,
    Vertex,
}

/// Translates and registers a Vulkan-style fragment shader using the same bindings as a native
/// WGSL effect. Resources use separate `texture2D` and `sampler` bindings. An error leaves the
/// existing registration in place. Available with the `wgpu-effects` feature.
#[cfg(feature = "wgpu-effects")]
pub fn register_wgpu_custom_shader_glsl_source(
    state: &mut WgpuRenderState,
    shader_key: &str,
    fragment_source: &str,
    bindings: &WgpuCustomShaderEffectBindings,
) -> Result<(), String> {
    let wgsl = translate_glsl_to_wgsl(fragment_source, GlslShaderStage::Fragment)?;
    return register_wgpu_custom_shader_source(state, shader_key, &wgsl, bindings);
}

/// Parses and validates one shader stage and returns WGSL or a diagnostic from the failing phase.
pub fn translate_glsl_to_wgsl(source: &str, stage: GlslShaderStage) -> Result<String, String> {
    let stage = match stage {
        GlslShaderStage::Compute => naga::ShaderStage::Compute,
        GlslShaderStage::Fragment => naga::ShaderStage::Fragment,
        GlslShaderStage::Vertex => naga::ShaderStage::Vertex,
    };
    let module = naga::front::glsl::Frontend::default()
        .parse(&stage.into(), source)
        .map_err(|error| error.emit_to_string(source))?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::default(),
    )
    .validate(&module)
    .map_err(|error| error.to_string())?;
    return naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty())
        .map_err(|error| error.to_string());
}
