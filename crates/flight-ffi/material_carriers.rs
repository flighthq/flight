//! The 2D material inputs C builds: a CustomShaderMaterial's named uniforms and textures, and the
//! shared `Ref<dyn Material2D>` a node holds.
//!
//! `flight_create_custom_shader_material` returns a caller-owned record. Its uniform and texture
//! bags are open string-keyed maps that generated accessors cannot reach, so C writes them one name
//! at a time here; publishing then moves the record into the shared handle
//! `flight_set_node2d_material` takes, the identity TypeScript keeps in `node.material`.

pub const SOURCE: &str = r#"#[doc = "flight-ffi contract|Moves a CustomShaderMaterial from flight_create_custom_shader_material into a caller-owned shared 2D material handle for flight_set_node2d_material; record is consumed. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_material2_d_ref|flight_sdk::Ref<dyn flight_sdk::Material2D>"]
#[doc = "ffi-param record: ownership transferred; do not use or free after call"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_publish_custom_shader_material(record: *mut flight_sdk::CustomShaderMaterial) -> *mut flight_sdk::Ref<dyn flight_sdk::Material2D> {
    if record.is_null() {
        return std::ptr::null_mut();
    }
    let record = unsafe { *Box::from_raw(record) };
    let shared: flight_sdk::Ref<dyn flight_sdk::Material2D> = std::sync::Arc::new(std::sync::RwLock::new(record));
    Box::into_raw(Box::new(shared))
}
#[doc = "flight-ffi contract|Sets the uniform named name on a CustomShaderMaterial record: len 1 stores a scalar, a larger len an array of len floats, and NULL values with len 0 removes it. A NULL record or name, a name that is not UTF-8, or NULL values with a non-zero len returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_custom_shader_material_uniform(material: *mut flight_sdk::CustomShaderMaterial, name: *const std::ffi::c_char, values: *const f32, len: usize) -> bool {
    if material.is_null() {
        return false;
    }
    let Some(name) = (unsafe { ffi_c_str(name) }) else { return false; };
    let material = unsafe { &mut *material };
    if values.is_null() {
        if len != 0 {
            return false;
        }
        if let Some(uniforms) = material.uniforms.as_mut() {
            uniforms.remove(name);
        }
        return true;
    }
    if len == 0 {
        return false;
    }
    let values = unsafe { std::slice::from_raw_parts(values, len) };
    let value = if len == 1 { flight_sdk::UniformValue::Scalar(values[0]) } else { flight_sdk::UniformValue::Array(values.to_vec()) };
    material.uniforms.get_or_insert_with(std::collections::HashMap::new).insert(name.to_string(), value);
    true
}
#[doc = "flight-ffi contract|Binds the texture handle to the name on a CustomShaderMaterial record, replacing a texture of that name in place or appending a new one; the handle is shared, so the caller keeps and still frees it. NULL texture removes the name. A NULL record or name, or a name that is not UTF-8, returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_custom_shader_material_texture(material: *mut flight_sdk::CustomShaderMaterial, name: *const std::ffi::c_char, texture: *const std::ffi::c_void) -> bool {
    if material.is_null() {
        return false;
    }
    let Some(name) = (unsafe { ffi_c_str(name) }) else { return false; };
    let material = unsafe { &mut *material };
    if texture.is_null() {
        if let Some(textures) = material.textures.as_mut() {
            textures.retain(|(key, _)| key != name);
        }
        return true;
    }
    let texture = unsafe { &*(texture as *const flight_sdk::Ref<flight_sdk::Texture>) }.clone();
    let textures = material.textures.get_or_insert_with(Vec::new);
    match textures.iter_mut().find(|(key, _)| key == name) {
        Some((_, existing)) => *existing = texture,
        None => textures.push((name.to_string(), texture)),
    }
    true
}
"#;
