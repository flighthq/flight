//! flight-compiler: target-native

//! One custom effect source for both backends: the GLSL ES 3.00 fragment shader the GL runner
//! compiles is adapted to the translator's Vulkan-style GLSL, translated, and its uniform and bitmap
//! layout is reflected from the source instead of being stated by the caller.
//!
//! The adapted source keeps the GL runner's names. `v_texCoord` reads the WGSL effect UV at location
//! 0 and `o_color` writes location 0. `u_texture0` is the input texture and sampler at group 1
//! bindings 0 and 1; every other `uniform sampler2D` is a named bitmap input on the next pair, in
//! declaration order. Every numeric `uniform` joins one std140 block at group 0 binding 0, in
//! declaration order, so the effect's `uniforms` bag fills it by name exactly as it does on GL.

use flight_effects_wgpu::{WgpuCustomShaderEffectBindings, register_wgpu_custom_shader_source};
use flight_render_wgpu::{WgpuCustomShaderEffectUniformBinding, WgpuRenderState};

use crate::translate_glsl_to_wgsl::{GlslShaderStage, translate_glsl_to_wgsl_module};

// The source rewritten for the translator and its named bitmap inputs in declaration order.
struct AdaptedGlEffectSource {
    bitmap_inputs: Vec<String>,
    glsl: String,
}

// Rewrites the GL runner's GLSL ES 3.00 declarations into Vulkan-style GLSL 450: the version line,
// located `in` and `out` variables, separate texture and sampler bindings behind a macro that
// keeps each sampler's name, and the numeric uniforms gathered into one std140 block. Function
// bodies and every other declaration pass through unchanged.
fn adapt_gl_effect_source(source: &str) -> Result<AdaptedGlEffectSource, String> {
    let source = strip_glsl_comments(source);
    let mut statements = split_glsl_top_level(&source).into_iter();
    let Some(version) = statements.next() else {
        return Err("the GL effect source is empty".to_string());
    };
    if version.split_whitespace().collect::<Vec<_>>() != ["#version", "300", "es"] {
        return Err(
            "the GL effect source must begin with `#version 300 es`, the dialect the GL runner compiles"
                .to_string(),
        );
    }
    let mut body = String::from("#version 450\n");
    let mut inputs = 0;
    let mut members = Vec::new();
    let mut samplers: Vec<String> = Vec::new();
    let mut uniforms_at = None;
    for statement in statements {
        let words = get_glsl_declaration_words(&statement);
        match words.first().map(String::as_str) {
            Some("precision") => {}
            Some("in") => {
                body.push_str(&format!(
                    "layout(location = {inputs}) {}\n",
                    statement.trim()
                ));
                inputs += 1;
            }
            Some("out") => body.push_str(&format!("layout(location = 0) {}\n", statement.trim())),
            Some("uniform") => {
                uniforms_at.get_or_insert(body.len());
                let (kind, names) = parse_glsl_uniform_declaration(&words)?;
                for name in names {
                    if kind == "sampler2D" {
                        if samplers.contains(&name) {
                            return Err(format!("the sampler {name} is declared twice"));
                        }
                        samplers.push(name);
                    } else {
                        members.push(format!("    {kind} {name};\n"));
                    }
                }
            }
            _ => {
                body.push_str(&statement);
                body.push('\n');
            }
        }
    }
    let bitmap_inputs: Vec<String> = samplers
        .iter()
        .filter(|name| name.as_str() != PRIMARY_SAMPLER)
        .cloned()
        .collect();
    let mut declarations = String::new();
    let primary = samplers.iter().any(|name| name == PRIMARY_SAMPLER);
    let pairs = primary
        .then_some(PRIMARY_SAMPLER)
        .into_iter()
        .chain(bitmap_inputs.iter().map(String::as_str));
    for (index, name) in pairs.enumerate() {
        let pair = if name == PRIMARY_SAMPLER {
            0
        } else {
            index + usize::from(!primary)
        };
        declarations.push_str(&format!(
            "layout(set = 1, binding = {}) uniform texture2D flight_texture_{name};\n\
             layout(set = 1, binding = {}) uniform sampler flight_sampler_{name};\n\
             #define {name} sampler2D(flight_texture_{name}, flight_sampler_{name})\n",
            2 * pair,
            2 * pair + 1
        ));
    }
    if !members.is_empty() {
        declarations
            .push_str("layout(std140, set = 0, binding = 0) uniform FlightEffectUniforms {\n");
        for member in &members {
            declarations.push_str(member);
        }
        declarations.push_str("};\n");
    }
    if let Some(at) = uniforms_at {
        body.insert_str(at, &declarations);
    }
    return Ok(AdaptedGlEffectSource {
        bitmap_inputs,
        glsl: body,
    });
}

/// Returns the diagnostic a registration of this GL effect source would refuse with, or `None`
/// when it adapts, translates and reflects.
pub fn explain_wgpu_custom_shader_gl_source(fragment_source: &str) -> Option<String> {
    return reflect_wgpu_custom_shader_gl_source(fragment_source).err();
}

// The words of a declaration with precision qualifiers dropped and array brackets kept on their
// name: `uniform highp float taps[3]` reads as `uniform`, `float`, `taps[3]`.
fn get_glsl_declaration_words(statement: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for word in statement.trim().trim_end_matches(';').split_whitespace() {
        if matches!(word, "lowp" | "mediump" | "highp") {
            continue;
        }
        match words.last_mut() {
            Some(last) if word.starts_with('[') || last.ends_with('[') => last.push_str(word),
            _ => words.push(word.to_string()),
        }
    }
    return words;
}

/// The bindings a registration of this GL effect source reflects: its named bitmap inputs in
/// declaration order, the std140 uniform block's size, and each float, vec2, vec3, vec4 or float
/// array uniform at its std140 offset (arrays on their 16-byte stride).
pub fn get_wgpu_custom_shader_gl_bindings(
    fragment_source: &str,
) -> Result<WgpuCustomShaderEffectBindings, String> {
    return reflect_wgpu_custom_shader_gl_source(fragment_source).map(|(_, bindings)| bindings);
}

// Whether text that just closed a brace began a struct definition, which still owes its `;`.
fn is_struct_head(text: &str) -> bool {
    return text.trim_start().starts_with("struct");
}

// The uniform's type and declared names (with any array size) from `uniform <type> a, b[2]`.
// Numeric uniforms are the floats and float vectors the GL runner uploads by name; matrices,
// integers and booleans have no upload on either runner.
fn parse_glsl_uniform_declaration(words: &[String]) -> Result<(String, Vec<String>), String> {
    let (Some(kind), Some(_)) = (words.get(1), words.get(2)) else {
        return Err(format!(
            "unreadable uniform declaration `{}`",
            words.join(" ")
        ));
    };
    if !matches!(
        kind.as_str(),
        "float" | "vec2" | "vec3" | "vec4" | "sampler2D"
    ) {
        return Err(format!(
            "the uniform type {kind} is not supported; effect uniforms are float, vec2, vec3, vec4, float arrays and sampler2D"
        ));
    }
    let names: Vec<String> = words[2..]
        .join(" ")
        .split(',')
        .map(|name| name.split_whitespace().collect::<String>())
        .collect();
    for name in &names {
        let is_array = name.contains('[');
        if name.is_empty() || (is_array && kind != "float") {
            return Err(format!(
                "the uniform {kind} {name} is not supported; only float uniforms may be arrays"
            ));
        }
    }
    return Ok((kind.clone(), names));
}

// Adapts and translates the source, then reads the bindings off the translated module: the bitmap
// inputs from the adapter, and every block member's offset, component count and stride from the
// std140 layout the translator verified.
fn reflect_wgpu_custom_shader_gl_source(
    source: &str,
) -> Result<(String, WgpuCustomShaderEffectBindings), String> {
    let adapted = adapt_gl_effect_source(source)?;
    let (wgsl, module) = translate_glsl_to_wgsl_module(&adapted.glsl, GlslShaderStage::Fragment)?;
    let mut bindings = WgpuCustomShaderEffectBindings {
        bitmap_inputs: adapted.bitmap_inputs,
        ..WgpuCustomShaderEffectBindings::default()
    };
    let block = module.global_variables.iter().find(|(_, global)| {
        return global.space == naga::AddressSpace::Uniform
            && global
                .binding
                .is_some_and(|binding| binding.group == 0 && binding.binding == 0);
    });
    if let Some((_, global)) = block
        && let naga::TypeInner::Struct { members, span } = &module.types[global.ty].inner
    {
        bindings.uniform_byte_size = *span;
        for member in members {
            let (value_count, byte_stride) = match module.types[member.ty].inner {
                naga::TypeInner::Scalar(_) => (1, 4),
                naga::TypeInner::Vector { size, .. } => (size as u32, 4),
                naga::TypeInner::Array {
                    size: naga::ArraySize::Constant(count),
                    stride,
                    ..
                } => (count.get(), stride),
                _ => return Err("an effect uniform has an unsupported layout".to_string()),
            };
            bindings
                .uniforms
                .push(WgpuCustomShaderEffectUniformBinding {
                    byte_offset: member.offset,
                    byte_stride,
                    name: member.name.clone().unwrap_or_default(),
                    value_count,
                });
        }
    }
    return Ok((wgsl, bindings));
}

/// Registers the GLSL ES 3.00 fragment shader the GL runner compiles under `shader_key`, with
/// its bindings reflected from the source, so one effect source serves both backends. An error
/// leaves the existing registration in place.
pub fn register_wgpu_custom_shader_gl_source(
    state: &mut WgpuRenderState,
    shader_key: &str,
    fragment_source: &str,
) -> Result<(), String> {
    let (wgsl, bindings) = reflect_wgpu_custom_shader_gl_source(fragment_source)?;
    return register_wgpu_custom_shader_source(state, shader_key, &wgsl, &bindings);
}

// Splits source at depth 0 into preprocessor lines, `;`-terminated declarations and whole
// function or struct definitions, each without surrounding blank space.
fn split_glsl_top_level(source: &str) -> Vec<String> {
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    let mut braced = false;
    for line in source.lines() {
        if depth == 0 && current.trim().is_empty() && line.trim_start().starts_with('#') {
            statements.push(line.trim().to_string());
            current.clear();
            continue;
        }
        for character in line.chars().chain(std::iter::once('\n')) {
            current.push(character);
            match character {
                '{' => {
                    depth += 1;
                    braced = true;
                }
                '}' => depth = depth.saturating_sub(1),
                ';' if depth == 0 => {}
                _ => continue,
            }
            let closes_definition = character == '}' && depth == 0;
            let ends_declaration = character == ';' && depth == 0 && !braced;
            // A struct definition ends at its `;` after the closing brace.
            let ends_struct = character == ';' && depth == 0 && braced;
            if ends_declaration || ends_struct || (closes_definition && !is_struct_head(&current)) {
                statements.push(current.trim().to_string());
                current.clear();
                braced = false;
            }
        }
    }
    if !current.trim().is_empty() {
        statements.push(current.trim().to_string());
    }
    return statements;
}

// Replaces `//` and `/* */` comments with spaces, keeping line breaks so diagnostics keep lines.
fn strip_glsl_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut characters = source.chars().peekable();
    while let Some(character) = characters.next() {
        match (character, characters.peek()) {
            ('/', Some('/')) => {
                for skipped in characters.by_ref() {
                    if skipped == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            ('/', Some('*')) => {
                characters.next();
                let mut previous = ' ';
                for skipped in characters.by_ref() {
                    if previous == '*' && skipped == '/' {
                        break;
                    }
                    out.push(if skipped == '\n' { '\n' } else { ' ' });
                    previous = skipped;
                }
            }
            _ => out.push(character),
        }
    }
    return out;
}

// The GL runner's input sampler, bound to the effect's source on both backends.
const PRIMARY_SAMPLER: &str = "u_texture0";
