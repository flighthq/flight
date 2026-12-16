use flight_glsl_to_wgsl::{GlslShaderStage, explain_glsl_to_wgsl, translate_glsl_to_wgsl};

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
        assert_eq!(
            explain_glsl_to_wgsl(&source, GlslShaderStage::Fragment),
            None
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
        assert_eq!(
            explain_glsl_to_wgsl(source, GlslShaderStage::Fragment),
            Some(diagnostic)
        );
    }
}

// std140 pads arrays of scalars and two-component vectors to a 16-byte stride, which WGSL cannot
// state. The translation must still validate and keep every uniform member at its std140 offset.
#[test]
fn keeps_std140_padded_uniform_arrays_valid_at_their_offsets() {
    let source = r#"#version 450
layout(set = 0, binding = 0) uniform Params { vec2 offsets[4]; float gains[3]; float tail; } params;
layout(location = 0) out vec4 color;
void main() { color = vec4(params.offsets[1] + params.offsets[3], params.gains[2], params.tail); }
"#;
    let wgsl = translate_glsl_to_wgsl(source, GlslShaderStage::Fragment).unwrap();
    let module = naga::front::wgsl::parse_str(&wgsl).unwrap();
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    let params = module
        .types
        .iter()
        .find(|(_, ty)| ty.name.as_deref() == Some("Params"))
        .unwrap()
        .1;
    let naga::TypeInner::Struct { members, .. } = &params.inner else {
        panic!("Params is a struct");
    };
    let offsets: Vec<u32> = members.iter().map(|member| member.offset).collect();
    assert_eq!(offsets, [0, 64, 112]);
}

// A padded array inside a nested struct is a layout the rewrite does not cover: it is refused with a
// reason, never returned as invalid WGSL.
#[test]
fn refuses_a_uniform_layout_it_cannot_express() {
    let source = r#"#version 450
struct Frame { vec2 corners[2]; };
layout(set = 0, binding = 0) uniform Params { Frame frame; } params;
layout(location = 0) out vec4 color;
void main() { color = vec4(params.frame.corners[1], 0.0, 1.0); }
"#;
    let error = translate_glsl_to_wgsl(source, GlslShaderStage::Fragment).unwrap_err();
    assert!(error.contains("not supported"), "{error}");
}
