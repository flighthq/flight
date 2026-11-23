//! flight-compiler: target-native

use crate::{
    ANISOTROPY_PBR_EXTENSION_KIND, CLEARCOAT_PBR_EXTENSION_KIND, IRIDESCENCE_PBR_EXTENSION_KIND,
    PbrExtension, SHEEN_PBR_EXTENSION_KIND, SPECULAR_PBR_EXTENSION_KIND,
    TRANSMISSION_VOLUME_PBR_EXTENSION_KIND, WRAPPED_DIFFUSE_PBR_EXTENSION_KIND,
};

/// Returns the Anisotropy PBR extension kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn anisotropy_pbr_extension_kind() -> &'static str {
    return ANISOTROPY_PBR_EXTENSION_KIND;
}

/// Returns the Clearcoat PBR extension kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn clearcoat_pbr_extension_kind() -> &'static str {
    return CLEARCOAT_PBR_EXTENSION_KIND;
}

pub(crate) fn get_pbr_extension_kind(extension: &PbrExtension) -> &str {
    return match extension {
        PbrExtension::Anisotropy(e) => &e.kind,
        PbrExtension::Clearcoat(e) => &e.kind,
        PbrExtension::Iridescence(e) => &e.kind,
        PbrExtension::Sheen(e) => &e.kind,
        PbrExtension::Specular(e) => &e.kind,
        PbrExtension::TransmissionVolume(e) => &e.kind,
        PbrExtension::WrappedDiffuse(e) => &e.kind,
    };
}

/// Returns the Iridescence PBR extension kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn iridescence_pbr_extension_kind() -> &'static str {
    return IRIDESCENCE_PBR_EXTENSION_KIND;
}

pub fn is_valid_pbr_uv_set(value: u32) -> bool {
    return value == 0 || value == 1;
}

/// Returns the Sheen PBR extension kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn sheen_pbr_extension_kind() -> &'static str {
    return SHEEN_PBR_EXTENSION_KIND;
}

/// Returns the Specular PBR extension kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn specular_pbr_extension_kind() -> &'static str {
    return SPECULAR_PBR_EXTENSION_KIND;
}

/// Returns the TransmissionVolume PBR extension kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn transmission_volume_pbr_extension_kind() -> &'static str {
    return TRANSMISSION_VOLUME_PBR_EXTENSION_KIND;
}

/// Returns the WrappedDiffuse PBR extension kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn wrapped_diffuse_pbr_extension_kind() -> &'static str {
    return WRAPPED_DIFFUSE_PBR_EXTENSION_KIND;
}
