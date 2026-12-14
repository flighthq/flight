use flight_glsl_to_wgsl::{GlslShaderStage, translate_glsl_to_wgsl};

#[test]
fn translates_vulkan_glsl_fragment_bindings() {
    for version in [450, 460] {
        let source = format!(
            "#version {version}\n{}",
            r#"
layout(location = 0) in vec2 uv;
layout(location = 0) out vec4 color;
layout(set = 1, binding = 0) uniform texture2D source_image;
layout(set = 1, binding = 1) uniform sampler source_sampler;
void main() { color = texture(sampler2D(source_image, source_sampler), uv); }
"#
        );
        let wgsl = translate_glsl_to_wgsl(&source, GlslShaderStage::Fragment).unwrap();
        let module = naga::front::wgsl::parse_str(&wgsl).unwrap();
        assert_eq!(module.entry_points[0].stage, naga::ShaderStage::Fragment);
        let mut bindings: Vec<_> = module
            .global_variables
            .iter()
            .filter_map(|(_, variable)| variable.binding.as_ref())
            .map(|binding| (binding.group, binding.binding))
            .collect();
        bindings.sort_unstable();
        assert_eq!(bindings, [(1, 0), (1, 1)]);
    }
}

#[test]
fn rejects_legacy_glsl_and_invalid_source() {
    for source in [
        "#version 300 es\nvoid main() {}",
        "#version 450\nvoid main(",
    ] {
        let diagnostic = translate_glsl_to_wgsl(source, GlslShaderStage::Fragment).unwrap_err();
        assert!(!diagnostic.is_empty());
    }
}
