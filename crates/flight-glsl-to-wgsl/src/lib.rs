//! flight-compiler: target-native
//!
//! Source-to-source translation through Naga's Vulkan-style GLSL frontend.
//! It accepts GLSL 450 and 460 and has partial support for 440. Use explicit Vulkan
//! bindings for shader resources. GLSL ES, legacy desktop GLSL, and dialect rewriting
//! are outside this interface. Translation uses the validator's default capabilities.
//! A TypeScript translator is deferred to a separate Wasm package.

mod translate_glsl_to_wgsl;
#[cfg(feature = "wgpu-effects")]
mod wgpu_custom_shader_gl_source;

pub use translate_glsl_to_wgsl::GlslShaderStage;
pub use translate_glsl_to_wgsl::explain_glsl_to_wgsl;
#[cfg(feature = "wgpu-effects")]
pub use translate_glsl_to_wgsl::register_wgpu_custom_shader_glsl_source;
pub use translate_glsl_to_wgsl::translate_glsl_to_wgsl;
#[cfg(feature = "wgpu-effects")]
pub use wgpu_custom_shader_gl_source::{
    explain_wgpu_custom_shader_gl_source, get_wgpu_custom_shader_gl_bindings,
    register_wgpu_custom_shader_gl_source,
};
