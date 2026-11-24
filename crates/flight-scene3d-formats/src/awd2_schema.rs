//! flight-compiler: target-native

// flight-lint: allow-file(f64) Task Q format numbers: glTF JSON, COLLADA, MD5 and OBJ text numbers are JS Numbers held in f64, and binary AWD2/3DS/MD2/STL/glTF f32 fields widen exactly at decode; vertex, material, color and diagnostic lanes stay f32

pub const AWD2_MAGIC_0: u8 = 0x41;
pub const AWD2_MAGIC_1: u8 = 0x57;
pub const AWD2_MAGIC_2: u8 = 0x44;
pub const AWD2_HEADER_BYTES: usize = 12;
pub const AWD2_VERSION_MAJOR_OFFSET: usize = 3;
pub const AWD2_FORMAT_VERSION: u8 = 2;
pub const AWD2_BLOCK_HEADER_BYTES: usize = 11;
pub const AWD2_NAMESPACE_CORE: u8 = 0;
pub const AWD2_BLOCK_TRIANGLE_GEOMETRY: u8 = 1;
pub const AWD2_BLOCK_CONTAINER: u8 = 22;
pub const AWD2_BLOCK_MESH_INSTANCE: u8 = 23;
pub const AWD2_BLOCK_LIGHT: u8 = 41;
pub const AWD2_BLOCK_CAMERA: u8 = 42;
pub const AWD2_BLOCK_LIGHT_PICKER: u8 = 51;
pub const AWD2_BLOCK_MATERIAL: u8 = 81;
pub const AWD2_BLOCK_TEXTURE: u8 = 82;
pub const AWD2_BLOCK_SKELETON: u8 = 101;
pub const AWD2_BLOCK_SKELETON_POSE: u8 = 102;
pub const AWD2_BLOCK_SKELETON_ANIMATION: u8 = 103;
pub const AWD2_BLOCK_SKELETON_CLIP_NODE: u8 = 113;
pub const AWD2_BLOCK_ANIMATION_SET: u8 = 122;
pub const AWD2_MATERIAL_TYPE_COLOR: u8 = 1;
pub const AWD2_MATERIAL_TYPE_TEXTURE: u8 = 2;
pub const AWD2_TEXTURE_TYPE_EXTERNAL: u8 = 0;
pub const AWD2_TEXTURE_TYPE_EMBEDDED: u8 = 1;
pub const AWD2_MATERIAL_PROP_COLOR: u16 = 1;
pub const AWD2_MATERIAL_PROP_DIFFUSE_TEXTURE: u16 = 2;
pub const AWD2_MATERIAL_PROP_NORMAL_TEXTURE: u16 = 3;
pub const AWD2_MATERIAL_PROP_ALPHA: u16 = 10;
pub const AWD2_MATERIAL_PROP_SPECULAR_STRENGTH: u16 = 18;
pub const AWD2_MATERIAL_PROP_GLOSS: u16 = 19;
pub const AWD2_MATERIAL_PROP_SPECULAR_COLOR: u16 = 20;
pub const AWD2_MATERIAL_PROP_SPECULAR_TEXTURE: u16 = 21;
pub const AWD2_MATERIAL_DEFAULT_SPECULAR_STRENGTH: f64 = 1.0;
pub const AWD2_MATERIAL_DEFAULT_GLOSS: f64 = 50.0;
pub const AWD2_MATERIAL_DEFAULT_SPECULAR_RGB: u32 = 0xffffff;
pub const AWD2_CAMERA_PROJECTION_PERSPECTIVE: i16 = 5001;
pub const AWD2_CAMERA_PROJECTION_ORTHOGRAPHIC: i16 = 5002;
pub const AWD2_CAMERA_PROJECTION_ORTHOGRAPHIC_OFFCENTER: i16 = 5003;
pub const AWD2_CAMERA_PROP_FOV: u16 = 101;
pub const AWD2_CAMERA_PROP_ORTHO_LEFT: u16 = 101;
pub const AWD2_CAMERA_PROP_ORTHO_RIGHT: u16 = 102;
pub const AWD2_CAMERA_PROP_ORTHO_BOTTOM: u16 = 103;
pub const AWD2_CAMERA_PROP_ORTHO_TOP: u16 = 104;
pub const AWD2_LIGHT_TYPE_POINT: u8 = 1;
pub const AWD2_LIGHT_TYPE_DIRECTIONAL: u8 = 2;
pub const AWD2_LIGHT_PROP_RADIUS: u16 = 1;
pub const AWD2_LIGHT_PROP_FALLOFF: u16 = 2;
pub const AWD2_LIGHT_PROP_COLOR: u16 = 3;
pub const AWD2_LIGHT_PROP_SPECULAR: u16 = 4;
pub const AWD2_LIGHT_PROP_DIFFUSE: u16 = 5;
pub const AWD2_LIGHT_PROP_AMBIENT_COLOR: u16 = 7;
pub const AWD2_LIGHT_PROP_AMBIENT: u16 = 8;
pub const AWD2_LIGHT_PROP_SHADOW_MAPPER: u16 = 9;
pub const AWD2_LIGHT_PROP_DIRECTION_X: u16 = 21;
pub const AWD2_LIGHT_PROP_DIRECTION_Y: u16 = 22;
pub const AWD2_LIGHT_PROP_DIRECTION_Z: u16 = 23;
pub const AWD2_LIGHT_DEFAULT_RADIUS: f64 = 90000.0;
pub const AWD2_LIGHT_DEFAULT_FALLOFF: f64 = 100000.0;
pub const AWD2_LIGHT_DEFAULT_RGB: u32 = 0xffffff;
pub const AWD2_LIGHT_DEFAULT_SPECULAR: f64 = 1.0;
pub const AWD2_LIGHT_DEFAULT_DIFFUSE: f64 = 1.0;
pub const AWD2_LIGHT_DEFAULT_AMBIENT: f64 = 0.0;
pub const AWD2_BUILD_PHASE_MATERIALS: u8 = 0;
pub const AWD2_BUILD_PHASE_SKELETON: u8 = 1;
pub const AWD2_BUILD_PHASE_SKELETON_ANIMATION: u8 = 2;
pub const AWD2_BUILD_PHASE_SCENE_STRUCTURE: u8 = 3;
pub const AWD2_BUILD_PHASE_LIGHTING: u8 = 4;
pub const AWD2_BUILD_PHASE_CAMERA: u8 = 5;
pub const AWD2_COMPRESSION_NONE: u8 = 0;
pub const AWD2_COMPRESSION_DEFLATE: u8 = 1;
pub const AWD2_COMPRESSION_LZMA: u8 = 2;
pub const AWD2_STREAM_POSITIONS: u8 = 1;
pub const AWD2_STREAM_INDICES: u8 = 2;
pub const AWD2_STREAM_UVS: u8 = 3;
pub const AWD2_STREAM_NORMALS: u8 = 4;
pub const AWD2_STREAM_TANGENTS: u8 = 5;
pub const AWD2_STREAM_JOINT_INDICES: u8 = 6;
pub const AWD2_STREAM_JOINT_WEIGHTS: u8 = 7;
pub const AWD2_ROOT_JOINT_PARENT: u16 = 0xffff;
pub const AWD2_DATA_INT8: u8 = 1;
pub const AWD2_DATA_INT16: u8 = 2;
pub const AWD2_DATA_INT32: u8 = 3;
pub const AWD2_DATA_UINT8: u8 = 4;
pub const AWD2_DATA_UINT16: u8 = 5;
pub const AWD2_DATA_UINT32: u8 = 6;
pub const AWD2_DATA_FLOAT32: u8 = 7;
pub const AWD2_DATA_FLOAT64: u8 = 8;

/// Returns the `AWD2_BLOCK_HEADER_BYTES` value: the byte length of an AWD2 block header.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn awd2_block_header_bytes() -> usize {
    return AWD2_BLOCK_HEADER_BYTES;
}

/// Returns the `AWD2_COMPRESSION_DEFLATE` value: the header compression byte for a deflate body.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn awd2_compression_deflate() -> u8 {
    return AWD2_COMPRESSION_DEFLATE;
}

/// Returns the `AWD2_COMPRESSION_LZMA` value: the header compression byte for an LZMA body.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn awd2_compression_lzma() -> u8 {
    return AWD2_COMPRESSION_LZMA;
}

/// Returns the `AWD2_COMPRESSION_NONE` value: the header compression byte for an uncompressed body.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn awd2_compression_none() -> u8 {
    return AWD2_COMPRESSION_NONE;
}

/// Returns the `AWD2_HEADER_BYTES` value: the byte length of the AWD2 file header.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn awd2_header_bytes() -> usize {
    return AWD2_HEADER_BYTES;
}
