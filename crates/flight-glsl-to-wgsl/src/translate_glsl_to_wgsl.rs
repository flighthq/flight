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

// A uniform struct member that std140 lays out as an array of scalars or two-component vectors on a
// 16-byte stride. WGSL cannot state an array stride, and its natural stride for these elements is
// smaller, so the member is written as an array of `@size(16)` wrapper structs instead.
struct Std140PaddedArray {
    element: String,
    member: String,
    owner: String,
    wrapper: String,
}

// Appends `.value` after the closing bracket of every `<access>` index expression.
fn append_std140_element_reads(wgsl: &str, access: &str) -> String {
    let mut out = String::with_capacity(wgsl.len());
    let mut rest = wgsl;
    while let Some(found) = rest.find(access) {
        let open = found + access.len();
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let mut depth = 1;
        let mut close = rest.len();
        for (index, character) in rest.char_indices() {
            match character {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        close = index;
                        break;
                    }
                }
                _ => {}
            }
        }
        let end = (close + 1).min(rest.len());
        out.push_str(&rest[..end]);
        out.push_str(".value");
        rest = &rest[end..];
    }
    out.push_str(rest);
    return out;
}

/// Returns the same diagnostic as a refused translation, or `None` for supported source.
/// This runs the full translation, including validation of the generated WGSL.
pub fn explain_glsl_to_wgsl(source: &str, stage: GlslShaderStage) -> Option<String> {
    return translate_glsl_to_wgsl(source, stage).err();
}

fn find_std140_padded_uniform_arrays(module: &naga::Module) -> Vec<Std140PaddedArray> {
    let mut padded = Vec::new();
    for (_, global) in module.global_variables.iter() {
        if global.space != naga::AddressSpace::Uniform {
            continue;
        }
        let owner = &module.types[global.ty];
        let naga::TypeInner::Struct { members, .. } = &owner.inner else {
            continue;
        };
        for member in members {
            let naga::TypeInner::Array {
                base,
                size: naga::ArraySize::Constant(_),
                stride: 16,
            } = module.types[member.ty].inner
            else {
                continue;
            };
            let Some((element, wrapper)) = get_std140_padded_element(&module.types[base].inner)
            else {
                continue;
            };
            let (Some(owner), Some(member)) = (owner.name.clone(), member.name.clone()) else {
                continue;
            };
            padded.push(Std140PaddedArray {
                element,
                member,
                owner,
                wrapper,
            });
        }
    }
    return padded;
}

// The WGSL spelling and wrapper name of an element that std140 pads to 16 bytes but WGSL packs
// tighter: a 32-bit scalar or a two-component vector of one.
fn get_std140_padded_element(inner: &naga::TypeInner) -> Option<(String, String)> {
    let (scalar, vector) = match inner {
        naga::TypeInner::Scalar(scalar) => (*scalar, false),
        naga::TypeInner::Vector {
            size: naga::VectorSize::Bi,
            scalar,
        } => (*scalar, true),
        _ => return None,
    };
    let name = match (scalar.kind, scalar.width) {
        (naga::ScalarKind::Float, 4) => "f32",
        (naga::ScalarKind::Sint, 4) => "i32",
        (naga::ScalarKind::Uint, 4) => "u32",
        _ => return None,
    };
    let title = name.to_ascii_uppercase();
    return Some(if vector {
        (format!("vec2<{name}>"), format!("FlightStd140Vec2{title}"))
    } else {
        (name.to_string(), format!("FlightStd140{title}"))
    });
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

// Declares each wrapper once, retypes the padded members, and reads every element through the
// wrapper's `value` field. Uses the writer's own spelling of the struct and member names.
fn rewrite_std140_padded_uniform_arrays(wgsl: &str, padded: &[Std140PaddedArray]) -> String {
    if padded.is_empty() {
        return wgsl.to_string();
    }
    let mut out = wgsl.to_string();
    let mut wrappers = std::collections::BTreeMap::new();
    for array in padded {
        wrappers.insert(array.wrapper.clone(), array.element.clone());
        let header = format!("struct {} {{", array.owner);
        let Some(start) = out.find(&header) else {
            continue;
        };
        let end = start + out[start..].find("\n}").unwrap_or(0);
        let declaration = format!("{}: array<{}, ", array.member, array.element);
        if let Some(found) = out[start..end].find(&declaration) {
            let at = start + found;
            out.replace_range(
                at..at + declaration.len(),
                &format!("{}: array<{}, ", array.member, array.wrapper),
            );
        }
        out = append_std140_element_reads(&out, &format!(".{}[", array.member));
    }
    let mut prelude = String::new();
    for (wrapper, element) in wrappers {
        prelude.push_str(&format!(
            "struct {wrapper} {{\n    @size(16) value: {element},\n}}\n\n"
        ));
    }
    return prelude + &out;
}

/// Parses and validates one shader stage and returns WGSL or a diagnostic from the failing phase.
pub fn translate_glsl_to_wgsl(source: &str, stage: GlslShaderStage) -> Result<String, String> {
    return translate_glsl_to_wgsl_module(source, stage).map(|(wgsl, _)| wgsl);
}

// The translation and the parsed GLSL module whose uniform layout it verified.
pub(crate) fn translate_glsl_to_wgsl_module(
    source: &str,
    stage: GlslShaderStage,
) -> Result<(String, naga::Module), String> {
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
    let wgsl =
        naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty())
            .map_err(|error| error.to_string())?;
    let padded = find_std140_padded_uniform_arrays(&module);
    let wgsl = rewrite_std140_padded_uniform_arrays(&wgsl, &padded);
    verify_translated_wgsl(&module, &wgsl)?;
    return Ok((wgsl, module));
}

// Re-reads the WGSL the translation produced, refusing it unless it validates and every uniform
// struct keeps the member offsets the GLSL layout gave it, so the host's std140 data still lines up.
fn verify_translated_wgsl(module: &naga::Module, wgsl: &str) -> Result<(), String> {
    let refuse = |reason: String| {
        format!(
            "the translated WGSL is not supported ({reason}); uniform blocks may hold scalars, vectors and arrays of 32-bit scalars or two-component vectors"
        )
    };
    let reparsed = naga::front::wgsl::parse_str(wgsl).map_err(|error| refuse(error.to_string()))?;
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::default(),
    )
    .validate(&reparsed)
    .map_err(|error| refuse(error.to_string()))?;
    let offsets = |module: &naga::Module| {
        let mut offsets = std::collections::BTreeMap::new();
        for (_, global) in module.global_variables.iter() {
            if global.space != naga::AddressSpace::Uniform {
                continue;
            }
            let owner = &module.types[global.ty];
            if let naga::TypeInner::Struct { members, .. } = &owner.inner {
                let member_offsets: Vec<u32> = members.iter().map(|member| member.offset).collect();
                offsets.insert(
                    global
                        .binding
                        .map(|binding| (binding.group, binding.binding)),
                    member_offsets,
                );
            }
        }
        offsets
    };
    if offsets(module) != offsets(&reparsed) {
        return Err(refuse(
            "a uniform block's member offsets changed".to_string(),
        ));
    }
    return Ok(());
}
