//! The WGPU caller resources a custom draw binds, lowered from flight-render-wgpu's public Rust.
//!
//! The Rust API takes and returns native `wgpu` values (buffers, shader modules, samplers, texture
//! views) and Flight's own custom-draw values (bind group layouts, bind groups, render pipelines
//! and their descriptors). None of them has a C layout, so each crosses C as a registry token of
//! one family, never a pointer: a wrapper resolves the token against the live registry and checks
//! the value's exact type before use, so a NULL, freed, forged or wrong-kind handle returns the
//! wrapper's failure value without being read. A shared parameter clones the value out (wgpu and
//! Flight values are reference-counted), so freeing a handle never invalidates a value already
//! captured by a resource or a recorded command. A mutable parameter (a descriptor being built)
//! is taken out for the call and put back under the same token when the call returns.
//!
//! The C names, handle types and free functions are the ones the hand-written glue published, so
//! the C and Haxe surface is unchanged. wgpu enums cross as the agreed integer codes.

/// (Rust type as the public signature spells it, C handle type, C free function, what it is).
pub const CARRIERS: &[(&str, &str, &str, &str)] = &[
    (
        "wgpu::Buffer",
        "FfiWgpuBuffer",
        "flight_free_wgpu_buffer",
        "buffer",
    ),
    (
        "wgpu::ShaderModule",
        "FfiWgpuShaderModule",
        "flight_free_wgpu_shader_module",
        "compiled WGSL module",
    ),
    (
        "wgpu::Sampler",
        "FfiWgpuSampler",
        "flight_free_wgpu_sampler",
        "sampler",
    ),
    (
        "wgpu::TextureView",
        "FfiWgpuTextureView",
        "flight_free_wgpu_texture_view",
        "view of a native texture",
    ),
    (
        "WgpuCustomBindGroupLayout",
        "FfiWgpuBindGroupLayout",
        "flight_free_wgpu_bind_group_layout",
        "bind group layout",
    ),
    (
        "WgpuCustomBindGroup",
        "FfiWgpuBindGroup",
        "flight_free_wgpu_bind_group",
        "bind group",
    ),
    (
        "WgpuCustomRenderPipeline",
        "FfiWgpuRenderPipeline",
        "flight_free_wgpu_render_pipeline",
        "render pipeline built for one custom draw target shape",
    ),
    (
        "WgpuCustomBindGroupLayoutDescriptor",
        "FfiWgpuBindGroupLayoutDescriptor",
        "flight_free_wgpu_bind_group_layout_descriptor",
        "bind group layout descriptor",
    ),
    (
        "WgpuCustomBindGroupDescriptor",
        "FfiWgpuBindGroupDescriptor",
        "flight_free_wgpu_bind_group_descriptor",
        "bind group descriptor",
    ),
    (
        "WgpuCustomRenderTarget",
        "FfiWgpuCustomRenderTarget",
        "flight_free_wgpu_custom_render_target",
        "set of caller-owned attachments a custom draw renders into",
    ),
    (
        "WgpuCustomRenderPipelineDescriptor",
        "FfiWgpuRenderPipelineDescriptor",
        "flight_free_wgpu_render_pipeline_descriptor",
        "render pipeline descriptor",
    ),
    (
        "WgpuCustomSamplerDescriptor",
        "FfiWgpuSamplerDescriptor",
        "flight_free_wgpu_sampler_descriptor",
        "sampler descriptor",
    ),
    (
        "WgpuCustomTextureDescriptor",
        "FfiWgpuTextureDescriptor",
        "flight_free_wgpu_texture_descriptor",
        "texture descriptor",
    ),
];

/// Native textures cross as the texture handle family every other texture consumer already
/// accepts (`FfiWgpuTextureHandle`, defined with its registry beside the render-target glue), not as
/// a caller-value token: (Rust type, C handle type, C free function).
const NATIVE_TEXTURE: (&str, &str, &str) = (
    "wgpu::Texture",
    "FfiWgpuTextureHandle",
    "flight_free_wgpu_texture_handle",
);

/// (wgpu enum type as the signature spells it, converter, codes in order). A code outside the
/// table refuses the call.
const ENUMS: &[(&str, &str, &[&str])] = &[
    (
        "wgpu::BlendFactor",
        "ffi_wgpu_blend_factor",
        // The C codes agreed with the GL twin; the dual-source factors have none.
        &[
            "Zero",
            "One",
            "Src",
            "OneMinusSrc",
            "SrcAlpha",
            "OneMinusSrcAlpha",
            "Dst",
            "OneMinusDst",
            "DstAlpha",
            "OneMinusDstAlpha",
            "SrcAlphaSaturated",
            "Constant",
            "OneMinusConstant",
        ],
    ),
    (
        "wgpu::BlendOperation",
        "ffi_wgpu_blend_operation",
        &["Add", "Subtract", "ReverseSubtract", "Min", "Max"],
    ),
    (
        "wgpu::AddressMode",
        "ffi_wgpu_address_mode",
        &["ClampToEdge", "Repeat", "MirrorRepeat"],
    ),
    (
        "wgpu::CompareFunction",
        "ffi_wgpu_compare_function",
        &[
            "Always",
            "Less",
            "LessEqual",
            "Greater",
            "GreaterEqual",
            "Equal",
            "NotEqual",
            "Never",
        ],
    ),
    (
        "wgpu::FilterMode",
        "ffi_wgpu_filter_mode",
        &["Nearest", "Linear"],
    ),
    ("wgpu::FrontFace", "ffi_wgpu_front_face", &["Ccw", "Cw"]),
    (
        "wgpu::IndexFormat",
        "ffi_wgpu_index_format",
        &["Uint16", "Uint32"],
    ),
    (
        "wgpu::MipmapFilterMode",
        "ffi_wgpu_mipmap_filter_mode",
        &["Nearest", "Linear"],
    ),
    (
        "wgpu::PrimitiveTopology",
        "ffi_wgpu_primitive_topology",
        &[
            "TriangleList",
            "TriangleStrip",
            "LineList",
            "LineStrip",
            "PointList",
        ],
    ),
    (
        "wgpu::TextureFormat",
        "ffi_wgpu_caller_texture_format",
        // The C codes agreed with the GL twin: the eight color formats (0 to 7), the WebGPU
        // block-compressed set in WebGPU order (BC 8 to 21, ETC2 and EAC 22 to 31, ASTC 32 to 59),
        // then the depth and stencil formats a caller-owned target attaches (60 to 65).
        &[
            "Rgba8Unorm",
            "Rgba8UnormSrgb",
            "Bgra8Unorm",
            "Bgra8UnormSrgb",
            "Rgba16Float",
            "Rgba32Float",
            "R8Unorm",
            "Rg8Unorm",
            "Bc1RgbaUnorm",
            "Bc1RgbaUnormSrgb",
            "Bc2RgbaUnorm",
            "Bc2RgbaUnormSrgb",
            "Bc3RgbaUnorm",
            "Bc3RgbaUnormSrgb",
            "Bc4RUnorm",
            "Bc4RSnorm",
            "Bc5RgUnorm",
            "Bc5RgSnorm",
            "Bc6hRgbUfloat",
            "Bc6hRgbFloat",
            "Bc7RgbaUnorm",
            "Bc7RgbaUnormSrgb",
            "Etc2Rgb8Unorm",
            "Etc2Rgb8UnormSrgb",
            "Etc2Rgb8A1Unorm",
            "Etc2Rgb8A1UnormSrgb",
            "Etc2Rgba8Unorm",
            "Etc2Rgba8UnormSrgb",
            "EacR11Unorm",
            "EacR11Snorm",
            "EacRg11Unorm",
            "EacRg11Snorm",
            "Astc { block: wgpu::AstcBlock::B4x4, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B4x4, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B5x4, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B5x4, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B5x5, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B5x5, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B6x5, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B6x5, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B6x6, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B6x6, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B8x5, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B8x5, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B8x6, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B8x6, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B8x8, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B8x8, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B10x5, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B10x5, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B10x6, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B10x6, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B10x8, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B10x8, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B10x10, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B10x10, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B12x10, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B12x10, channel: wgpu::AstcChannel::UnormSrgb }",
            "Astc { block: wgpu::AstcBlock::B12x12, channel: wgpu::AstcChannel::Unorm }",
            "Astc { block: wgpu::AstcBlock::B12x12, channel: wgpu::AstcChannel::UnormSrgb }",
            "Depth16Unorm",
            "Depth24Plus",
            "Depth24PlusStencil8",
            "Depth32Float",
            "Depth32FloatStencil8",
            "Stencil8",
        ],
    ),
    (
        "wgpu::StencilOperation",
        "ffi_wgpu_stencil_operation",
        // The C codes agreed with the GL twin.
        &[
            "Keep",
            "Zero",
            "Replace",
            "Invert",
            "IncrementClamp",
            "DecrementClamp",
            "IncrementWrap",
            "DecrementWrap",
        ],
    ),
    (
        "WgpuCustomStencilFace",
        "ffi_wgpu_custom_stencil_face",
        // The C codes agreed with the GL twin.
        &["Front", "Back", "Both"],
    ),
    (
        "wgpu::TextureViewDimension",
        "ffi_wgpu_texture_view_dimension",
        &["D2", "D2Array", "Cube", "CubeArray", "D3"],
    ),
    (
        "wgpu::VertexFormat",
        "ffi_wgpu_vertex_format",
        // The C codes agreed with the GL twin: the first six predate N2 and keep their codes, the
        // 8- and 16-bit families follow, then the remaining 32-bit integer widths.
        &[
            "Float32",
            "Float32x2",
            "Float32x3",
            "Float32x4",
            "Unorm8x4",
            "Uint32",
            "Uint8",
            "Uint8x2",
            "Uint8x4",
            "Sint8",
            "Sint8x2",
            "Sint8x4",
            "Unorm8",
            "Unorm8x2",
            "Snorm8",
            "Snorm8x2",
            "Snorm8x4",
            "Uint16",
            "Uint16x2",
            "Uint16x4",
            "Sint16",
            "Sint16x2",
            "Sint16x4",
            "Unorm16",
            "Unorm16x2",
            "Unorm16x4",
            "Snorm16",
            "Snorm16x2",
            "Snorm16x4",
            "Float16",
            "Float16x2",
            "Float16x4",
            "Uint32x2",
            "Uint32x3",
            "Uint32x4",
            "Sint32",
            "Sint32x2",
            "Sint32x3",
            "Sint32x4",
        ],
    ),
    (
        "wgpu::VertexStepMode",
        "ffi_wgpu_vertex_step_mode",
        &["Vertex", "Instance"],
    ),
];

/// The C handle type of a carrier, by its Rust spelling.
pub fn get_marker(rust: &str) -> Option<&'static str> {
    if rust == NATIVE_TEXTURE.0 {
        return Some(NATIVE_TEXTURE.1);
    }
    return CARRIERS
        .iter()
        .find(|(ty, ..)| *ty == rust)
        .map(|(_, marker, ..)| *marker);
}

/// The Flight custom-draw types that never cross C except inside a token: the carriers and the
/// values that only live inside them.
const TOKEN_ONLY_TYPES: &[&str] = &[
    "WgpuCustomBindGroup",
    "WgpuCustomBindGroupDescriptor",
    "WgpuCustomBindGroupLayout",
    "WgpuCustomBindGroupLayoutDescriptor",
    "WgpuCustomBindGroupLayoutEntry",
    "WgpuCustomBindingKind",
    "WgpuCustomBindingResource",
    "WgpuCustomDrawRange",
    "WgpuCustomDrawRecorder",
    "WgpuCustomIndexedDrawRange",
    "WgpuCustomRenderPipeline",
    "WgpuCustomRenderPipelineDescriptor",
    "WgpuCustomSamplerDescriptor",
    "WgpuCustomTextureDescriptor",
    "WgpuCustomVertexBufferLayout",
];

/// Drops every generated wrapper whose signature names a token-only type by pointer: the
/// generator's default constructors, frees, field and list accessors for those types would hand C
/// a raw pointer the token wrappers never accept. Returns the remaining source and the names
/// dropped.
pub fn drop_raw_token_only_wrappers(generated: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(generated.len());
    let mut dropped = Vec::new();
    let mut pending = String::new();
    let mut skipping = false;
    for line in generated.split_inclusive('\n') {
        if skipping {
            skipping = line != "}\n";
            continue;
        }
        if line.starts_with("#[") {
            pending.push_str(line);
            continue;
        }
        let signature = line.starts_with("pub unsafe extern \"C\" fn ")
            || line.starts_with("pub extern \"C\" fn ");
        if signature && names_token_only_type(line) {
            let name = line
                .split(" fn ")
                .nth(1)
                .and_then(|rest| rest.split('(').next())
                .unwrap_or_default();
            dropped.push(name.to_string());
            pending.clear();
            skipping = !line.trim_end().ends_with('}');
            continue;
        }
        out.push_str(&pending);
        pending.clear();
        out.push_str(line);
    }
    out.push_str(&pending);
    return (out, dropped);
}

/// Whether `name` (bare) is a custom-draw type that crosses C only inside a token.
pub fn is_token_only_type(name: &str) -> bool {
    return TOKEN_ONLY_TYPES.contains(&name);
}

fn names_token_only_type(signature: &str) -> bool {
    return TOKEN_ONLY_TYPES.iter().any(|ty| {
        let needle = format!("flight_sdk::{ty}");
        return signature.match_indices(&needle).any(|(at, _)| {
            let next = signature[at + needle.len()..].chars().next();
            return !next.is_some_and(|c| c.is_alphanumeric() || c == '_');
        });
    });
}

/// The C free function of a carrier's handle type.
pub fn get_free(marker: &str) -> Option<&'static str> {
    if marker == NATIVE_TEXTURE.1 {
        return Some(NATIVE_TEXTURE.2);
    }
    return CARRIERS
        .iter()
        .find(|(_, handle, ..)| *handle == marker)
        .map(|(_, _, free, _)| *free);
}

/// Whether `qualified` (`flight_sdk::X`) is a Flight carrier type that crosses only as a token, so
/// the generator emits no box, free or field accessors for it.
pub fn is_token_carrier(qualified: &str) -> bool {
    let bare = qualified.trim_start_matches("flight_sdk::");
    return CARRIERS.iter().any(|(ty, ..)| *ty == bare);
}

/// Lowers one parameter: a carrier reference to its token, a wgpu enum to its code, shader stages
/// to their bits. Returns (C parameters, bindings, call expression); `invalid` is the wrapper's
/// failure statement placeholder.
/// The name bindings know a WGPU code table by: Flight's own enums by their name, wgpu's own as
/// `CallerWgpu<Name>`. Flight already has `Wgpu*` enums of its own (`WgpuBlendFactor`) with other
/// values, so wgpu's tables take a prefix no Flight type uses.
pub fn get_code_enum_name(ty: &str) -> Option<String> {
    let (enum_ty, ..) = ENUMS.iter().find(|(enum_ty, ..)| *enum_ty == ty)?;
    return Some(match enum_ty.strip_prefix("wgpu::") {
        Some(name) => format!("CallerWgpu{name}"),
        None => enum_ty.to_string(),
    });
}

/// Each code table for one of wgpu's own enums, as (name bindings use, converter, variants in code
/// order). Flight's own enums print their compiled discriminants with every other enum.
pub fn get_wgpu_code_enums() -> Vec<(String, &'static str, &'static [&'static str])> {
    return ENUMS
        .iter()
        .filter(|(enum_ty, ..)| enum_ty.starts_with("wgpu::"))
        .map(|(enum_ty, converter, variants)| {
            (get_code_enum_name(enum_ty).unwrap(), *converter, *variants)
        })
        .collect();
}

pub fn map_param(
    name: &str,
    ty: &str,
    invalid: &str,
) -> Option<(Vec<(String, String)>, Vec<String>, String)> {
    let ty = ty.trim();
    let clean = name.trim_start_matches('_');
    if let Some(inner) = ty.strip_prefix("&mut ") {
        let inner = inner.trim();
        let marker = get_marker(inner)?;
        let rust = get_rust_path(inner);
        return Some((
            vec![(name.to_string(), format!("*mut {marker}"))],
            vec![format!(
                "    let Some(mut ffi_taken_{clean}) = ffi_take_wgpu_caller_value::<{rust}>({name}.addr()) else {{ {invalid} }};"
            )],
            format!("ffi_taken_{clean}.get_mut()"),
        ));
    }
    if let Some(inner) = ty.strip_prefix('&') {
        let inner = inner.trim();
        let marker = get_marker(inner)?;
        if marker == NATIVE_TEXTURE.1 {
            return Some((
                vec![(name.to_string(), format!("*const {marker}"))],
                vec![format!(
                    "    let Some(ffi_value_{clean}) = ffi_resolve_wgpu_texture_handle({name}).filter(|entry| {TEXTURE_DEVICE_CHECK}).map(|entry| entry.texture) else {{ {invalid} }};"
                )],
                format!("&ffi_value_{clean}"),
            ));
        }
        let rust = get_rust_path(inner);
        return Some((
            vec![(name.to_string(), format!("*const {marker}"))],
            vec![format!(
                "    let Some(ffi_value_{clean}) = ffi_resolve_wgpu_caller_value::<{rust}>({name}.addr()) else {{ {invalid} }};"
            )],
            format!("&ffi_value_{clean}"),
        ));
    }
    if ty == "Option<&wgpu::Texture>" {
        // NULL is `None`; any other handle must resolve, or the call is refused.
        return Some((
            vec![(name.to_string(), format!("*const {}", NATIVE_TEXTURE.1))],
            vec![format!(
                "    let ffi_value_{clean} = if {name}.is_null() {{ None }} else {{ let Some(texture) = ffi_resolve_wgpu_texture_handle({name}).filter(|entry| {TEXTURE_DEVICE_CHECK}).map(|entry| entry.texture) else {{ {invalid} }}; Some(texture) }};"
            )],
            format!("ffi_value_{clean}.as_ref()"),
        ));
    }
    if ty == "wgpu::ShaderStages" {
        return Some((
            vec![(name.to_string(), "u32".to_string())],
            vec![format!(
                "    let Some(ffi_stages_{clean}) = wgpu::ShaderStages::from_bits({name}) else {{ {invalid} }};"
            )],
            format!("ffi_stages_{clean}"),
        ));
    }
    if ty == "Option<wgpu::Face>" {
        return Some((
            vec![(name.to_string(), "i32".to_string())],
            vec![format!(
                "    let ffi_face_{clean} = match {name} {{ 0 => None, 1 => Some(wgpu::Face::Front), 2 => Some(wgpu::Face::Back), _ => {{ {invalid} }} }};"
            )],
            format!("ffi_face_{clean}"),
        ));
    }
    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let (_, converter, _) = ENUMS
            .iter()
            .find(|(enum_ty, ..)| *enum_ty == inner.trim())?;
        return Some((
            vec![(name.to_string(), "i32".to_string())],
            vec![format!(
                "    let ffi_code_{clean} = if {name} == -1 {{ None }} else {{ let Some(code) = {converter}({name}) else {{ {invalid} }}; Some(code) }};"
            )],
            format!("ffi_code_{clean}"),
        ));
    }
    let (_, converter, _) = ENUMS.iter().find(|(enum_ty, ..)| *enum_ty == ty)?;
    return Some((
        vec![(name.to_string(), "i32".to_string())],
        vec![format!(
            "    let Some(ffi_code_{clean}) = {converter}({name}) else {{ {invalid} }};"
        )],
        format!("ffi_code_{clean}"),
    ));
}

/// Adds, to a wrapper that takes a WGPU caller value, a refusal of every NULL slice that claims a
/// length: these wrappers return their failure value for a missing argument rather than abort, as
/// the hand-written glue they replace did.
pub fn refuse_null_slices(ffi_params: &[String], bindings: &mut Vec<String>, invalid: &str) {
    let takes_caller_value = bindings.iter().any(|binding| {
        return binding.contains("ffi_resolve_wgpu_")
            || binding.contains("ffi_take_wgpu_caller_value");
    });
    if !takes_caller_value {
        return;
    }
    let names: Vec<&str> = ffi_params
        .iter()
        .filter_map(|param| param.split(':').next())
        .map(str::trim)
        .collect();
    for pointer in &names {
        let Some(base) = pointer.strip_suffix("_ptr") else {
            continue;
        };
        let length = format!("{base}_len");
        if names.contains(&length.as_str()) {
            bindings.push(format!(
                "    if {pointer}.is_null() && {length} != 0 {{ {invalid} }}"
            ));
        }
    }
}

/// Where a texture parameter's binding checks the texture's device; see `bind_texture_device`.
const TEXTURE_DEVICE_CHECK: &str = "FFI_WGPU_TEXTURE_DEVICE_CHECK";

/// Fills the device check of a texture parameter's binding: a texture passed beside a render state
/// must have been created on that state's device, so a foreign texture is refused before any call;
/// without a state any live texture is accepted.
pub fn bind_texture_device(binding: &str, state: Option<&str>) -> String {
    let check = match state {
        Some(state) => format!("ffi_is_wgpu_texture_on_state(entry, unsafe {{ &*{state} }})"),
        None => "true".to_string(),
    };
    return binding.replace(TEXTURE_DEVICE_CHECK, &check);
}

/// The carrier a return type issues as a token, and whether it is optional.
pub fn map_return(ty: &str) -> Option<(&'static str, bool)> {
    let ty = ty.trim();
    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return get_marker(inner.trim()).map(|marker| (marker, true));
    }
    return get_marker(ty).map(|marker| (marker, false));
}

/// The body that issues a returned carrier as a token: NULL for `None` or an exhausted token
/// sequence.
pub fn emit_return(
    preamble: &str,
    call: &str,
    marker: &str,
    optional: bool,
    device: Option<&str>,
) -> String {
    let issue = match device {
        Some(device) if marker == NATIVE_TEXTURE.1 => {
            format!("ffi_issue_wgpu_texture_handle(v, {device})")
        }
        Some(device) => format!("ffi_issue_wgpu_caller_value_on(v, {device})"),
        None => "ffi_issue_wgpu_caller_value(v)".to_string(),
    };
    if optional {
        return format!(
            "{preamble}    match {call} {{\n        Some(v) => {issue}.cast(),\n        None => std::ptr::null_mut(),\n    }}"
        );
    }
    return format!("{preamble}    let v = {call};\n    return {issue}.cast();");
}

/// The handle types, registry, resolvers, frees and enum converters, emitted
/// once. Render pipelines are produced only by the custom-draw bridge a WGPU host section brings, so
/// their free exists only beside it.
pub fn source(has_wgpu_host: bool) -> String {
    let mut out = String::from(SUPPORT);
    for (rust, marker, free, what) in CARRIERS {
        let path = get_rust_path(rust);
        out.push_str(&format!(
            "/// A caller-owned WGPU {what}. Never allocated: a pointer of this type is a registry token.\n\
pub struct {marker} {{\n    _token_only: [u8; 0],\n}}\n"
        ));
        if !has_wgpu_host && HOST_PRODUCED.contains(marker) {
            continue;
        }
        out.push_str(&format!(
            "\
#[doc = \"flight-ffi contract|Releases a {what} handle. Work already recorded or built from it keeps its own reference. NULL, an unknown, freed or other-kind handle is a no-op.\"]\n\
#[unsafe(no_mangle)]\n\
pub unsafe extern \"C\" fn {free}(handle: *mut {marker}) {{\n    ffi_release_wgpu_caller_value::<{path}>(handle.addr());\n}}\n"
        ));
    }
    for (ty, converter, variants) in ENUMS {
        // Flight's own enums are named through the SDK crate; wgpu's are in scope.
        let ty = if ty.starts_with("wgpu::") {
            ty.to_string()
        } else {
            format!("flight_sdk::{ty}")
        };
        out.push_str(&format!("#[allow(dead_code)]\nfn {converter}(code: i32) -> Option<{ty}> {{\n    return Some(match code {{\n"));
        for (code, variant) in variants.iter().enumerate() {
            out.push_str(&format!("        {code} => {ty}::{variant},\n"));
        }
        out.push_str("        _ => return None,\n    });\n}\n");
    }
    return out;
}

/// Every C symbol `source` defines.
pub fn symbols(has_wgpu_host: bool) -> Vec<&'static str> {
    return CARRIERS
        .iter()
        .filter(|(_, marker, ..)| has_wgpu_host || !HOST_PRODUCED.contains(marker))
        .map(|(_, _, free, _)| *free)
        .collect();
}

/// The handles only the host section's custom-draw bridge produces.
const HOST_PRODUCED: &[&str] = &["FfiWgpuRenderPipeline"];

fn get_rust_path(rust: &str) -> String {
    if rust.starts_with("wgpu::") {
        return rust.to_string();
    }
    return format!("flight_sdk::{rust}");
}

const SUPPORT: &str = r#"
// Every live WGPU caller value by token, with the device identity of the state it was created on
// when one is known. A critical section only inserts, removes or clones a reference-counted value;
// no SDK call runs under the lock.
type FfiWgpuCallerEntry = (Option<std::sync::Arc<dyn std::any::Any + Send + Sync>>, Box<dyn std::any::Any + Send>);
type FfiWgpuCallerRegistry = std::collections::BTreeMap<usize, FfiWgpuCallerEntry>;

static FFI_WGPU_CALLER_VALUES: std::sync::Mutex<FfiWgpuCallerRegistry> = std::sync::Mutex::new(std::collections::BTreeMap::new());

fn ffi_wgpu_caller_values() -> std::sync::MutexGuard<'static, FfiWgpuCallerRegistry> {
    return FFI_WGPU_CALLER_VALUES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
}

// Issues a fresh token for `value`, created on no particular device; NULL when the token sequence
// is exhausted.
fn ffi_issue_wgpu_caller_value<T: std::any::Any + Send>(value: T) -> *mut std::ffi::c_void {
    return ffi_issue_wgpu_caller_entry(None, Box::new(value));
}

// Issues a fresh token for `value`, created on `device`.
fn ffi_issue_wgpu_caller_value_on<T: std::any::Any + Send>(value: T, device: std::sync::Arc<dyn std::any::Any + Send + Sync>) -> *mut std::ffi::c_void {
    return ffi_issue_wgpu_caller_entry(Some(device), Box::new(value));
}

fn ffi_issue_wgpu_caller_entry(device: Option<std::sync::Arc<dyn std::any::Any + Send + Sync>>, value: Box<dyn std::any::Any + Send>) -> *mut std::ffi::c_void {
    let Some(token) = ffi_mint_registry_token(FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    ffi_wgpu_caller_values().insert(token, (device, value));
    return std::ptr::without_provenance_mut(token);
}

// A clone of the live `T` a token names; None for NULL, freed, forged or other-kind tokens.
fn ffi_resolve_wgpu_caller_value<T: std::any::Any + Send + Clone>(token: usize) -> Option<T> {
    return ffi_resolve_wgpu_caller_owned::<T>(token).map(|(_, value)| value);
}

// The device a live `T` was created on, when known, and a clone of it.
fn ffi_resolve_wgpu_caller_owned<T: std::any::Any + Send + Clone>(token: usize) -> Option<(Option<std::sync::Arc<dyn std::any::Any + Send + Sync>>, T)> {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return None;
    }
    let values = ffi_wgpu_caller_values();
    let (device, value) = values.get(&token)?;
    return Some((device.clone(), value.downcast_ref::<T>()?.clone()));
}

// Releases the one `T` a token names; anything else is left alone.
fn ffi_release_wgpu_caller_value<T: std::any::Any + Send>(token: usize) {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return;
    }
    let mut values = ffi_wgpu_caller_values();
    if values.get(&token).is_some_and(|(_, value)| value.is::<T>()) {
        values.remove(&token);
    }
}

// A value taken out of the registry for one call that mutates it, put back under its token when
// the call returns. While it is out, other calls on the token are refused.
struct FfiWgpuCallerTaken<T: std::any::Any + Send> {
    token: usize,
    device: Option<std::sync::Arc<dyn std::any::Any + Send + Sync>>,
    value: Option<T>,
}

impl<T: std::any::Any + Send> FfiWgpuCallerTaken<T> {
    fn get_mut(&mut self) -> &mut T {
        return self.value.as_mut().expect("a taken value stays out until the call returns");
    }
}

impl<T: std::any::Any + Send> Drop for FfiWgpuCallerTaken<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            ffi_wgpu_caller_values().insert(self.token, (self.device.take(), Box::new(value)));
        }
    }
}

// Takes the live `T` a token names out of the registry for one mutating call; None for NULL,
// freed, forged, other-kind or already-taken tokens.
fn ffi_take_wgpu_caller_value<T: std::any::Any + Send>(token: usize) -> Option<FfiWgpuCallerTaken<T>> {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return None;
    }
    let mut values = ffi_wgpu_caller_values();
    if !values.get(&token).is_some_and(|(_, value)| value.is::<T>()) {
        return None;
    }
    let (device, value) = values.remove(&token)?;
    let value = value.downcast::<T>().ok()?;
    return Some(FfiWgpuCallerTaken { token, device, value: Some(*value) });
}
"#;
