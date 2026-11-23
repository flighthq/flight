//! flight-compiler: target-native

use flight_materials::anisotropy_pbr_extension::create_anisotropy_pbr_extension;
use flight_materials::pbr_extension::*;
use flight_materials::*;

mod anisotropy_pbr_extension_kind {
    use super::*;

    #[test]
    fn returns_the_exact_extension_kind() {
        assert_eq!(anisotropy_pbr_extension_kind(), "AnisotropyPbrExtension");
    }
}

mod clearcoat_pbr_extension_kind {
    use super::*;

    #[test]
    fn returns_the_exact_extension_kind() {
        assert_eq!(clearcoat_pbr_extension_kind(), "ClearcoatPbrExtension");
    }
}

mod iridescence_pbr_extension_kind {
    use super::*;

    #[test]
    fn returns_the_exact_extension_kind() {
        assert_eq!(iridescence_pbr_extension_kind(), "IridescencePbrExtension");
    }
}

mod is_valid_pbr_uv_set {
    use super::*;

    #[test]
    fn valid_values() {
        assert!(is_valid_pbr_uv_set(0));
        assert!(is_valid_pbr_uv_set(1));
    }

    #[test]
    fn invalid_values() {
        assert!(!is_valid_pbr_uv_set(2));
        assert!(!is_valid_pbr_uv_set(99));
    }
}

mod pbr_extension_kind {
    use super::*;

    #[test]
    fn returns_the_kind_of_the_wrapped_extension() {
        let ext = PbrExtension::Anisotropy(create_anisotropy_pbr_extension());
        assert_eq!(ext.kind(), ANISOTROPY_PBR_EXTENSION_KIND);
    }
}

mod sheen_pbr_extension_kind {
    use super::*;

    #[test]
    fn returns_the_exact_extension_kind() {
        assert_eq!(sheen_pbr_extension_kind(), "SheenPbrExtension");
    }
}

mod specular_pbr_extension_kind {
    use super::*;

    #[test]
    fn returns_the_exact_extension_kind() {
        assert_eq!(specular_pbr_extension_kind(), "SpecularPbrExtension");
    }
}

mod transmission_volume_pbr_extension_kind {
    use super::*;

    #[test]
    fn returns_the_exact_extension_kind() {
        assert_eq!(
            transmission_volume_pbr_extension_kind(),
            "TransmissionVolumePbrExtension"
        );
    }
}

mod wrapped_diffuse_pbr_extension_kind {
    use super::*;

    #[test]
    fn returns_the_exact_extension_kind() {
        assert_eq!(
            wrapped_diffuse_pbr_extension_kind(),
            "WrappedDiffusePbrExtension"
        );
    }
}
