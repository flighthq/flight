//! flight-compiler: target-native

use crate::contract::{CustomShaderUniformValue, initialize_effect};
use flight_bitmap::Bitmap;
use flight_entity::{Ref, allocate_entity};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone, Debug, Default)]
pub struct CustomShaderEffect {
    fields: crate::contract::EffectFields,
    pub bitmap_inputs: Option<Vec<(String, Ref<Bitmap>)>>,
    /// Sampler name to prior step name. The empty step names the chain's original source.
    pub chain_inputs: Option<Vec<(String, String)>>,
    pub shader_key: String,
    pub uniforms: Option<HashMap<String, CustomShaderUniformValue>>,
}

crate::impl_effect!(
    CustomShaderEffect,
    "bitmapInputs" => bitmap_inputs,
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
