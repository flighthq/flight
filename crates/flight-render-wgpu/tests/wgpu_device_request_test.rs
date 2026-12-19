//! flight-compiler: target-native

use flight_render_wgpu::*;

use crate::support::*;

const COMPRESSION: wgpu::Features = wgpu::Features::TEXTURE_COMPRESSION_BC
    .union(wgpu::Features::TEXTURE_COMPRESSION_ETC2)
    .union(wgpu::Features::TEXTURE_COMPRESSION_ASTC);

mod get_wgpu_requested_features {
    use super::*;

    #[test]
    fn requests_every_offered_optional_feature_and_nothing_else() {
        let offered = COMPRESSION | wgpu::Features::IMMEDIATES | wgpu::Features::TIMESTAMP_QUERY;
        let adapter = create_test_adapter(offered, None);
        assert_eq!(
            get_wgpu_requested_features(&adapter),
            COMPRESSION | wgpu::Features::IMMEDIATES
        );
    }

    #[test]
    fn requests_only_what_the_adapter_offers() {
        let adapter = create_test_adapter(wgpu::Features::TEXTURE_COMPRESSION_ETC2, None);
        assert_eq!(
            get_wgpu_requested_features(&adapter),
            wgpu::Features::TEXTURE_COMPRESSION_ETC2
        );
        let bare = create_test_adapter(wgpu::Features::empty(), None);
        assert_eq!(get_wgpu_requested_features(&bare), wgpu::Features::empty());
    }
}

mod get_wgpu_requested_limits {
    use super::*;

    #[test]
    fn raises_the_immediate_size_to_the_adapter_s_when_immediates_are_offered() {
        let offered = wgpu::Limits {
            max_immediate_size: 128,
            ..test_default()
        };
        let adapter = create_test_adapter(wgpu::Features::IMMEDIATES, Some(offered));
        let limits = get_wgpu_requested_limits(&adapter, wgpu::Limits::downlevel_defaults());
        assert_eq!(limits.max_immediate_size, 128);
        assert_eq!(
            limits.max_texture_dimension_2d,
            wgpu::Limits::downlevel_defaults().max_texture_dimension_2d
        );
    }

    #[test]
    fn keeps_the_given_immediate_size_without_immediates() {
        let offered = wgpu::Limits {
            max_immediate_size: 128,
            ..test_default()
        };
        let adapter = create_test_adapter(wgpu::Features::empty(), Some(offered));
        let limits = get_wgpu_requested_limits(&adapter, wgpu::Limits::downlevel_defaults());
        assert_eq!(limits.max_immediate_size, 0);
    }
}
