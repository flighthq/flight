//! flight-compiler: target-native

use crate::contract::{CustomShaderUniformValue, initialize_effect};
use flight_bitmap::Bitmap;
use flight_entity::{Ref, allocate_entity};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone, Debug, Default)]
pub struct CustomShaderEffect {
    fields: crate::contract::EffectFields,
    pub blend_preset: Option<String>,
    pub input_filters: Option<Vec<(String, String)>>,
    pub input_address_modes: Option<Vec<(String, String)>>,
    pub bitmap_inputs: Option<Vec<(String, Ref<Bitmap>)>>,
    /// Sampler name to prior step name. The empty step names the chain's original source.
    pub chain_inputs: Option<Vec<(String, String)>>,
    pub shader_key: String,
    pub uniforms: Option<HashMap<String, CustomShaderUniformValue>>,
}

crate::impl_effect!(
    CustomShaderEffect,
    "bitmapInputs" => bitmap_inputs,
    "blendPreset" => blend_preset,
    "inputFilters" => input_filters,
    "inputAddressModes" => input_address_modes,
    "chainInputs" => chain_inputs,
    "shaderKey" => shader_key,
    "uniforms" => uniforms,
);

// flight-lint: allow(conform-params) D23 entity construction takes no field arguments
pub fn create_custom_shader_effect() -> Ref<CustomShaderEffect> {
    let mut out: CustomShaderEffect = allocate_entity();
    initialize_custom_shader_effect(&mut out);
    return Arc::new(RwLock::new(out));
}

// flight-lint: allow(conform-params) D23 entity construction takes no field arguments
pub fn initialize_custom_shader_effect(out: &mut CustomShaderEffect) {
    initialize_effect(out, "CustomShaderEffect");
}

pub fn set_custom_shader_effect_bitmap_input(
    out: &Ref<CustomShaderEffect>,
    name: &str,
    bitmap: &Ref<Bitmap>,
) {
    let mut out = out.write().unwrap();
    if let Some(inputs) = &mut out.chain_inputs {
        inputs.retain(|(key, _)| key != name);
    }
    let inputs = out.bitmap_inputs.get_or_insert_default();
    for (input_name, input_bitmap) in inputs.iter_mut() {
        if input_name == name {
            *input_bitmap = Arc::clone(bitmap);
            return;
        }
    }
    inputs.push((name.to_string(), Arc::clone(bitmap)));
}

/// Selects replace, premul, add or erase. Empty restores the backend default.
pub fn set_custom_shader_effect_blend(out: &Ref<CustomShaderEffect>, preset: &str) -> bool {
    if !matches!(preset, "" | "replace" | "premul" | "add" | "erase") {
        return false;
    }
    out.write().unwrap().blend_preset = (!preset.is_empty()).then(|| preset.to_string());
    true
}

/// Binds a sampler to the original chain source (empty step) or a named earlier output.
/// Replaces a bitmap or chain binding of the same name.
pub fn set_custom_shader_effect_chain_input(out: &Ref<CustomShaderEffect>, name: &str, step: &str) {
    let mut out = out.write().unwrap();
    if let Some(inputs) = &mut out.bitmap_inputs {
        inputs.retain(|(key, _)| key != name);
    }
    let inputs = out.chain_inputs.get_or_insert_default();
    inputs.retain(|(key, _)| key != name);
    inputs.push((name.to_string(), step.to_string()));
}

/// Overrides the primary input (empty name) or a named sampler. Empty values restore defaults.
pub fn set_custom_shader_effect_input_sampling(
    out: &Ref<CustomShaderEffect>,
    name: &str,
    filter: &str,
    address_mode: &str,
) -> bool {
    if !matches!(filter, "" | "linear" | "nearest")
        || !matches!(
            address_mode,
            "" | "clamp-to-edge" | "repeat" | "mirror-repeat"
        )
    {
        return false;
    }
    let mut out = out.write().unwrap();
    let update = |list: &mut Option<Vec<(String, String)>>, value: &str| {
        let entries = list.get_or_insert_default();
        entries.retain(|(key, _)| key != name);
        if !value.is_empty() {
            entries.push((name.to_string(), value.to_string()));
        }
    };
    update(&mut out.input_filters, filter);
    update(&mut out.input_address_modes, address_mode);
    true
}

/// Sets a named scalar uniform shared by the GL and WGPU effect runners.
// flight-lint: allow(conform-extra) Section E exposes native uniform assignment to C
pub fn set_custom_shader_effect_uniform_number(
    out: &Ref<CustomShaderEffect>,
    name: &str,
    value: f32,
) {
    out.write()
        .unwrap()
        .uniforms
        .get_or_insert_default()
        .insert(name.to_string(), CustomShaderUniformValue::Number(value));
}

/// Copies a named vector or array uniform shared by the GL and WGPU effect runners.
// flight-lint: allow(conform-extra) Section E exposes native uniform assignment to C
pub fn set_custom_shader_effect_uniform_numbers(
    out: &Ref<CustomShaderEffect>,
    name: &str,
    values: &[f32],
) {
    out.write()
        .unwrap()
        .uniforms
        .get_or_insert_default()
        .insert(
            name.to_string(),
            CustomShaderUniformValue::NumberList(values.to_vec()),
        );
}
