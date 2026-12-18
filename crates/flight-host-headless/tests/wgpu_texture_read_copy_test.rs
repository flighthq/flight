//! flight-compiler: target-native

//! Caller texture read-back and texture-to-texture copies on a real adapter. The noop device the
//! render-wgpu tests use maps buffers without contents, so only a real one shows the bytes.

use flight_host_headless::*;
use flight_render_wgpu::*;

use crate::support::*;

fn rgba_texture(state: &WgpuRenderState, levels: u32) -> wgpu::Texture {
    let mut descriptor = create_wgpu_texture_descriptor(8, 8).unwrap();
    set_wgpu_texture_descriptor_format(&mut descriptor, Some(wgpu::TextureFormat::Rgba8Unorm));
    set_wgpu_texture_descriptor_mip_level_count(&mut descriptor, levels);
    return create_wgpu_texture(state, &descriptor).unwrap();
}

// A 3x2 region of distinct texels: 24 tightly packed bytes.
fn region_bytes() -> Vec<u8> {
    return (0..24u8).map(|byte| byte * 10 + 1).collect();
}

mod copy_wgpu_texture_to_texture {
    use super::*;

    #[test]
    fn copies_a_region_into_another_texture_s_level() {
        let Some(host) = create_test_headless_host("copies_a_region_into_another_texture_s_level")
        else {
            return;
        };
        let state = create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let source = rgba_texture(&state, 1);
        let destination = rgba_texture(&state, 2);
        let bytes = region_bytes();
        assert!(write_wgpu_texture(
            &state, &source, 0, 2, 3, 0, 3, 2, 1, &bytes, 12, 2
        ));
        assert!(copy_wgpu_texture_to_texture(
            &state,
            &source,
            0,
            2,
            3,
            0,
            &destination,
            1,
            1,
            1,
            0,
            3,
            2,
            1
        ));
        let mut out = vec![0u8; 24];
        assert!(read_wgpu_texture(
            &state,
            &destination,
            1,
            1,
            1,
            0,
            3,
            2,
            1,
            &mut out
        ));
        assert_eq!(out, bytes);
    }
}

mod read_wgpu_texture {
    use super::*;

    #[test]
    fn reads_back_what_a_write_put_in_tightly_packed_rows() {
        let Some(host) =
            create_test_headless_host("reads_back_what_a_write_put_in_tightly_packed_rows")
        else {
            return;
        };
        let state = create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let texture = rgba_texture(&state, 1);
        let bytes = region_bytes();
        // Rows of 3 texels are 12 bytes; the staging copy pads each to 256 and the read packs them.
        assert!(write_wgpu_texture(
            &state, &texture, 0, 5, 6, 0, 3, 2, 1, &bytes, 12, 2
        ));
        let mut out = vec![0u8; 24];
        assert!(read_wgpu_texture(
            &state, &texture, 0, 5, 6, 0, 3, 2, 1, &mut out
        ));
        assert_eq!(out, bytes);
        let mut texel = [0u8; 4];
        assert!(read_wgpu_texture(
            &state, &texture, 0, 6, 7, 0, 1, 1, 1, &mut texel
        ));
        assert_eq!(texel, [161, 171, 181, 191]);
    }
}
