//! flight-compiler: target-native

//! Block-compressed levels smaller than one block on a real adapter. An 8x8 BC1 texture's levels
//! 2 and 3 are 2x2 and 1x1 texels but one whole 4x4 block each; a region reaching the level's edge
//! moves at that physical size. Skips when the adapter offers no BC compression.

use flight_render_wgpu::*;

use crate::support::*;

// Distinct BC1 blocks: two RGB565 endpoints then 2-bit indices.
const RED: [u8; 8] = [0x00, 0xf8, 0x00, 0xf8, 0, 0, 0, 0];
const BLUE: [u8; 8] = [0x1f, 0x00, 0x1f, 0x00, 0x55, 0x55, 0x55, 0x55];

fn bc1_texture(state: &WgpuRenderState) -> Option<wgpu::Texture> {
    let mut descriptor = create_wgpu_texture_descriptor(8, 8).unwrap();
    set_wgpu_texture_descriptor_format(&mut descriptor, Some(wgpu::TextureFormat::Bc1RgbaUnorm));
    set_wgpu_texture_descriptor_mip_level_count(&mut descriptor, 4);
    if explain_wgpu_texture(state, &descriptor).status != WgpuCustomTextureStatus::Creatable {
        eprintln!("SKIPPED: the adapter offers no BC texture compression");
        return None;
    }
    return create_wgpu_texture(state, &descriptor);
}

// The one block of a sub-block level, copied out through the device at its physical 4x4 size.
fn read_block(state: &WgpuRenderState, texture: &wgpu::Texture, mip_level: u32) -> Vec<u8> {
    let native = get_wgpu_render_state_native_device(state);
    let buffer = native.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 8,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = native
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(1),
            },
        },
        wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
    );
    native.queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    native
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let bytes = slice.get_mapped_range().unwrap().to_vec();
    return bytes;
}

mod copy_wgpu_texture_to_texture {
    use super::*;

    #[test]
    fn copies_a_2x2_and_a_1x1_compressed_level_as_one_whole_block() {
        let Some(host) =
            create_test_headless_host("copies_a_2x2_and_a_1x1_compressed_level_as_one_whole_block")
        else {
            return;
        };
        let state = create_wgpu_render_state(
            flight_host_headless::get_headless_host_wgpu_device(&host).unwrap(),
            None,
        );
        let Some(source) = bc1_texture(&state) else {
            return;
        };
        let destination = bc1_texture(&state).unwrap();
        assert!(write_wgpu_texture(
            &state, &source, 2, 0, 0, 0, 2, 2, 1, &RED, 8, 1
        ));
        assert!(write_wgpu_texture(
            &state, &source, 3, 0, 0, 0, 1, 1, 1, &BLUE, 8, 1
        ));
        assert!(copy_wgpu_texture_to_texture(
            &state,
            &source,
            2,
            0,
            0,
            0,
            &destination,
            2,
            0,
            0,
            0,
            2,
            2,
            1
        ));
        assert!(copy_wgpu_texture_to_texture(
            &state,
            &source,
            3,
            0,
            0,
            0,
            &destination,
            3,
            0,
            0,
            0,
            1,
            1,
            1
        ));
        assert_eq!(read_block(&state, &destination, 2), RED);
        assert_eq!(read_block(&state, &destination, 3), BLUE);
        // Inside a level of whole blocks, a region that stops short of an edge is still refused.
        assert!(!copy_wgpu_texture_to_texture(
            &state,
            &source,
            1,
            0,
            0,
            0,
            &destination,
            1,
            0,
            0,
            0,
            2,
            2,
            1
        ));
    }
}

mod write_wgpu_texture {
    use super::*;

    #[test]
    fn writes_a_2x2_and_a_1x1_compressed_level_as_one_whole_block() {
        let Some(host) =
            create_test_headless_host("writes_a_2x2_and_a_1x1_compressed_level_as_one_whole_block")
        else {
            return;
        };
        let state = create_wgpu_render_state(
            flight_host_headless::get_headless_host_wgpu_device(&host).unwrap(),
            None,
        );
        let Some(texture) = bc1_texture(&state) else {
            return;
        };
        assert!(write_wgpu_texture(
            &state, &texture, 2, 0, 0, 0, 2, 2, 1, &RED, 8, 1
        ));
        assert!(write_wgpu_texture(
            &state, &texture, 3, 0, 0, 0, 1, 1, 1, &BLUE, 8, 1
        ));
        assert_eq!(read_block(&state, &texture, 2), RED);
        assert_eq!(read_block(&state, &texture, 3), BLUE);
        // A level of whole blocks still refuses a region that stops short of its edge.
        assert!(!write_wgpu_texture(
            &state, &texture, 1, 0, 0, 0, 2, 2, 1, &RED, 8, 1
        ));
    }
}
