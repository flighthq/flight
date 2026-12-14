//! flight-compiler: target-native
//!
//! Source-to-source translation through Naga's Vulkan-style GLSL frontend.
//! It accepts GLSL 450 and 460 and has partial support for 440. Use explicit Vulkan
//! bindings for shader resources. GLSL ES, legacy desktop GLSL, and dialect rewriting
//! are outside this interface. Translation uses the validator's default capabilities.
//! A TypeScript translator is deferred to a separate Wasm package.

/// The WebGPU shader stage supplied to the GLSL frontend.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum GlslShaderStage {
    Compute,
    Fragment,
    Vertex,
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
