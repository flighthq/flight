//! flight-compiler: target-native

use flight_entity::allocate_entity;

use crate::{
    BLEND_MODE_NORMAL, DEPTH_MATERIAL_KIND, DepthMaterial, EMISSIVE_MATERIAL_KIND,
    EmissiveMaterial, MATCAP_MATERIAL_KIND, MatcapMaterial, MaterialAlphaMode,
    NORMAL_MATERIAL_KIND, NormalMaterial, TOON_MATERIAL_KIND, ToonMaterial, UNLIT_MATERIAL_KIND,
    UnlitMaterial, VERTEX_COLOR_MATERIAL_KIND, VertexColorMaterial, WIREFRAME_MATERIAL_KIND,
    WireframeMaterial,
};

// flight-lint: allow(conform-params) D23 (B) zero-field create (Principal 3139d09f): assign fields after create
pub fn create_depth_material() -> DepthMaterial {
    let mut out: DepthMaterial = allocate_entity();
    initialize_depth_material(&mut out);
    return out;
}

// flight-lint: allow(conform-params) D23 (B) zero-field create (Principal 3139d09f): assign fields after create
pub fn create_emissive_material() -> EmissiveMaterial {
    let mut out: EmissiveMaterial = allocate_entity();
    initialize_emissive_material(&mut out);
    return out;
}

// flight-lint: allow(conform-params) D23 (B) zero-field create (Principal 3139d09f): assign fields after create
pub fn create_matcap_material() -> MatcapMaterial {
    let mut out: MatcapMaterial = allocate_entity();
    initialize_matcap_material(&mut out);
    return out;
}

// flight-lint: allow(conform-params) D23 (B) zero-field create (Principal 3139d09f): assign fields after create
pub fn create_normal_material() -> NormalMaterial {
    let mut out: NormalMaterial = allocate_entity();
    initialize_normal_material(&mut out);
    return out;
}

// flight-lint: allow(conform-params) D23 (B) zero-field create (Principal 3139d09f): assign fields after create
pub fn create_toon_material() -> ToonMaterial {
    let mut out: ToonMaterial = allocate_entity();
    initialize_toon_material(&mut out);
    return out;
}

// flight-lint: allow(conform-params) D23 (B) zero-field create (Principal 3139d09f): assign fields after create
pub fn create_unlit_material() -> UnlitMaterial {
    let mut out: UnlitMaterial = allocate_entity();
    initialize_unlit_material(&mut out);
    return out;
}

// flight-lint: allow(conform-params) D23 (B) zero-field create (Principal 3139d09f): assign fields after create
pub fn create_vertex_color_material() -> VertexColorMaterial {
    let mut out: VertexColorMaterial = allocate_entity();
    initialize_vertex_color_material(&mut out);
    return out;
}

// flight-lint: allow(conform-params) D23 (B) zero-field create (Principal 3139d09f): assign fields after create
pub fn create_wireframe_material() -> WireframeMaterial {
    let mut out: WireframeMaterial = allocate_entity();
    initialize_wireframe_material(&mut out);
    return out;
}

// flight-lint: allow(conform-extra) D23 (I): the public initialize seam of the source create
pub fn initialize_depth_material(out: &mut DepthMaterial) {
    out.kind = DEPTH_MATERIAL_KIND.to_string();
    out.name = None;
    out.alpha_cutoff = 0.5;
    out.alpha_mode = MaterialAlphaMode::Opaque;
    out.blend_mode = BLEND_MODE_NORMAL.to_string();
    out.double_sided = false;
    out.far = 1.0;
    out.near = 0.0;
}

// flight-lint: allow(conform-extra) D23 (I): the public initialize seam of the source create
pub fn initialize_emissive_material(out: &mut EmissiveMaterial) {
    out.kind = EMISSIVE_MATERIAL_KIND.to_string();
    out.name = None;
    out.alpha_cutoff = 0.5;
    out.alpha_mode = MaterialAlphaMode::Opaque;
    out.blend_mode = BLEND_MODE_NORMAL.to_string();
    out.double_sided = false;
    out.emissive = 0xffffffff;
    out.emissive_map = None;
    out.emissive_strength = 1.0;
}

// flight-lint: allow(conform-extra) D23 (I): the public initialize seam of the source create
pub fn initialize_matcap_material(out: &mut MatcapMaterial) {
    out.kind = MATCAP_MATERIAL_KIND.to_string();
    out.name = None;
    out.alpha_cutoff = 0.5;
    out.alpha_mode = MaterialAlphaMode::Opaque;
    out.blend_mode = BLEND_MODE_NORMAL.to_string();
    out.double_sided = false;
    out.matcap = None;
    out.tint = 0xffffffff;
}

// flight-lint: allow(conform-extra) D23 (I): the public initialize seam of the source create
pub fn initialize_normal_material(out: &mut NormalMaterial) {
    out.kind = NORMAL_MATERIAL_KIND.to_string();
    out.name = None;
    out.alpha_cutoff = 0.5;
    out.alpha_mode = MaterialAlphaMode::Opaque;
    out.blend_mode = BLEND_MODE_NORMAL.to_string();
    out.double_sided = false;
    out.normal_map = None;
    out.normal_scale = 1.0;
}

// flight-lint: allow(conform-extra) D23 (I): the public initialize seam of the source create
pub fn initialize_toon_material(out: &mut ToonMaterial) {
    out.kind = TOON_MATERIAL_KIND.to_string();
    out.name = None;
    out.alpha_cutoff = 0.5;
    out.alpha_mode = MaterialAlphaMode::Opaque;
    out.blend_mode = BLEND_MODE_NORMAL.to_string();
    out.double_sided = false;
    out.base_color = 0xffffffff;
    out.base_color_map = None;
    out.ramp = None;
    out.steps = 3;
}

// flight-lint: allow(conform-extra) D23 (I): the public initialize seam of the source create
pub fn initialize_unlit_material(out: &mut UnlitMaterial) {
    out.kind = UNLIT_MATERIAL_KIND.to_string();
    out.name = None;
    out.alpha_cutoff = 0.5;
    out.alpha_mode = MaterialAlphaMode::Opaque;
    out.blend_mode = BLEND_MODE_NORMAL.to_string();
    out.double_sided = false;
    out.base_color = 0xffffffff;
    out.base_color_map = None;
}

// flight-lint: allow(conform-extra) D23 (I): the public initialize seam of the source create
pub fn initialize_vertex_color_material(out: &mut VertexColorMaterial) {
    out.kind = VERTEX_COLOR_MATERIAL_KIND.to_string();
    out.name = None;
    out.alpha_cutoff = 0.5;
    out.alpha_mode = MaterialAlphaMode::Opaque;
    out.blend_mode = BLEND_MODE_NORMAL.to_string();
    out.double_sided = false;
    out.tint = 0xffffffff;
}

// flight-lint: allow(conform-extra) D23 (I): the public initialize seam of the source create
pub fn initialize_wireframe_material(out: &mut WireframeMaterial) {
    out.kind = WIREFRAME_MATERIAL_KIND.to_string();
    out.name = None;
    out.alpha_cutoff = 0.5;
    out.alpha_mode = MaterialAlphaMode::Opaque;
    out.blend_mode = BLEND_MODE_NORMAL.to_string();
    out.double_sided = false;
    out.color = 0xffffffff;
    out.thickness = 1.0;
}

/// Returns the `DepthMaterial` kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn depth_material_kind() -> &'static str {
    return DEPTH_MATERIAL_KIND;
}

/// Returns the `EmissiveMaterial` kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn emissive_material_kind() -> &'static str {
    return EMISSIVE_MATERIAL_KIND;
}

/// Returns the `MatcapMaterial` kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn matcap_material_kind() -> &'static str {
    return MATCAP_MATERIAL_KIND;
}

/// Returns the `NormalMaterial` kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn normal_material_kind() -> &'static str {
    return NORMAL_MATERIAL_KIND;
}

/// Returns the `ToonMaterial` kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn toon_material_kind() -> &'static str {
    return TOON_MATERIAL_KIND;
}

/// Returns the `UnlitMaterial` kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn unlit_material_kind() -> &'static str {
    return UNLIT_MATERIAL_KIND;
}

/// Returns the `VertexColorMaterial` kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn vertex_color_material_kind() -> &'static str {
    return VERTEX_COLOR_MATERIAL_KIND;
}

/// Returns the `WireframeMaterial` kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn wireframe_material_kind() -> &'static str {
    return WIREFRAME_MATERIAL_KIND;
}
