use std::ptr::{null, null_mut};

use flight_host_headless::{create_headless_host, get_headless_host_wgpu_device};
use flight_sdk::render_wgpu::contract::{
    create_wgpu_render_state, get_wgpu_render_state_native_device,
};

use crate::*;

mod flight_create_wgpu_texture_descriptor {
    use super::*;

    #[test]
    fn refuses_an_empty_extent() {
        assert!(unsafe { flight_create_wgpu_texture_descriptor(0, 4) }.is_null());
        assert!(unsafe { flight_create_wgpu_texture_descriptor(4, 0) }.is_null());
        let descriptor = unsafe { flight_create_wgpu_texture_descriptor(4, 4) };
        assert!(!descriptor.is_null());
        unsafe { flight_free_wgpu_texture_descriptor(descriptor) };
    }
}

mod flight_create_wgpu_texture_handle {
    use super::*;

    #[test]
    fn forwards_to_a_one_level_2d_descriptor_texture() {
        let state = create_state();
        let handle = unsafe { flight_create_wgpu_texture_handle(state, 3, 5, 0) };
        let entry = ffi_resolve_wgpu_texture_handle(handle).expect("a texture");
        assert_eq!(
            (
                entry.texture.width(),
                entry.texture.height(),
                entry.texture.depth_or_array_layers(),
                entry.texture.mip_level_count(),
                entry.texture.format(),
            ),
            (3, 5, 1, 1, wgpu::TextureFormat::Rgba8Unorm)
        );
        assert!(unsafe { flight_create_wgpu_texture_handle(state, 3, 5, 6) }.is_null());
        assert!(unsafe { flight_create_wgpu_texture_handle(state, 0, 5, 0) }.is_null());
        unsafe { flight_free_wgpu_texture_handle(handle) };
        free_state(state);
    }
}

mod flight_create_wgpu_texture_handle_from_descriptor {
    use super::*;

    #[test]
    fn creates_layered_cube_and_volume_textures_with_their_chains() {
        let state = create_state();
        let cube = create_texture(state, 8, 8, 2, 6, 0, 0);
        let entry = ffi_resolve_wgpu_texture_handle(cube).expect("a cube");
        assert_eq!(entry.texture.depth_or_array_layers(), 6);
        assert_eq!(entry.texture.mip_level_count(), 4);
        assert_eq!(entry.texture.dimension(), wgpu::TextureDimension::D2);
        let volume = create_texture(state, 4, 2, 4, 8, 0, 6);
        let entry = ffi_resolve_wgpu_texture_handle(volume).expect("a volume");
        assert_eq!(entry.texture.dimension(), wgpu::TextureDimension::D3);
        // A volume's chain follows its largest extent, depth included.
        assert_eq!(entry.texture.mip_level_count(), 4);
        assert_eq!(entry.texture.format(), wgpu::TextureFormat::R8Unorm);
        assert!(
            !entry
                .texture
                .usage()
                .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
        );
        let array = create_texture(state, 4, 4, 1, 3, 2, 7);
        let entry = ffi_resolve_wgpu_texture_handle(array).expect("an array");
        assert_eq!(
            (
                entry.texture.depth_or_array_layers(),
                entry.texture.mip_level_count()
            ),
            (3, 2)
        );
        for handle in [cube, volume, array] {
            unsafe { flight_free_wgpu_texture_handle(handle) };
        }
        free_state(state);
    }

    #[test]
    fn refuses_descriptors_the_dimension_or_device_cannot_hold() {
        let state = create_state();
        // A cube needs 6 square layers, a cube array a multiple of 6, a 2D texture 1 layer.
        assert!(create_texture(state, 8, 4, 2, 6, 1, -1).is_null());
        assert!(create_texture(state, 8, 8, 2, 5, 1, -1).is_null());
        assert!(create_texture(state, 8, 8, 3, 7, 1, -1).is_null());
        assert!(create_texture(state, 8, 8, 0, 2, 1, -1).is_null());
        // A 4x4 chain has 3 levels.
        assert!(create_texture(state, 4, 4, 0, 1, 4, -1).is_null());
        let limit = get_wgpu_render_state_native_device(unsafe { &*state })
            .device
            .limits()
            .max_texture_dimension_2d;
        assert!(create_texture(state, limit + 1, 1, 0, 1, 1, -1).is_null());
        assert!(
            unsafe { flight_create_wgpu_texture_handle_from_descriptor(state, null()) }.is_null()
        );
        let descriptor = unsafe { flight_create_wgpu_texture_descriptor(4, 4) };
        assert!(
            unsafe { flight_create_wgpu_texture_handle_from_descriptor(null(), descriptor) }
                .is_null()
        );
        unsafe { flight_free_wgpu_texture_descriptor(descriptor) };
        free_state(state);
    }
}

mod flight_free_wgpu_texture_descriptor {
    use super::*;

    #[test]
    fn ignores_null() {
        unsafe { flight_free_wgpu_texture_descriptor(null_mut()) };
    }
}

mod flight_generate_wgpu_texture_handle_mipmaps {
    use super::*;

    #[test]
    fn downsamples_each_layer_from_its_own_level_above() {
        let state = create_state();
        let texture = create_texture(state, 4, 4, 1, 2, 0, 0);
        // Layer 0 holds one green 2x2 quadrant; layer 1 is solid red.
        let green = [0u8, 255, 0, 255].repeat(4);
        assert!(write(state, texture, 0, 2, 2, 0, 2, 2, 1, &green, 8, 2));
        let red = [255u8, 0, 0, 255].repeat(16);
        assert!(write(state, texture, 0, 0, 0, 1, 4, 4, 1, &red, 16, 4));
        assert!(unsafe { flight_generate_wgpu_texture_handle_mipmaps(state, texture) });
        let level1 = read_texel_rows(state, texture, 1, 0);
        assert_eq!(&level1[12..16], &[0, 255, 0, 255]);
        assert_eq!(&level1[0..4], &[0, 0, 0, 0]);
        let corner = read_texel_rows(state, texture, 2, 0);
        for (channel, expected) in corner[0..4].iter().zip([0u8, 64, 0, 64]) {
            assert!(channel.abs_diff(expected) <= 1, "{corner:?}");
        }
        assert_eq!(
            &read_texel_rows(state, texture, 2, 1)[0..4],
            &[255, 0, 0, 255]
        );
        unsafe { flight_free_wgpu_texture_handle(texture) };
        free_state(state);
    }

    #[test]
    fn refuses_partial_chains_volumes_unfilterable_and_foreign_textures() {
        let state = create_state();
        let other = create_state();
        let partial = create_texture(state, 4, 4, 0, 1, 2, 0);
        let volume = create_texture(state, 4, 4, 4, 4, 0, 0);
        let float = create_texture(state, 4, 4, 0, 1, 0, 5);
        let foreign = create_texture(other, 4, 4, 0, 1, 0, 0);
        for texture in [partial, volume, float, foreign] {
            assert!(!texture.is_null());
            assert!(!unsafe { flight_generate_wgpu_texture_handle_mipmaps(state, texture) });
        }
        let single = create_texture(state, 1, 1, 0, 1, 1, 0);
        assert!(unsafe { flight_generate_wgpu_texture_handle_mipmaps(state, single) });
        unsafe { flight_free_wgpu_texture_handle(single) };
        assert!(!unsafe { flight_generate_wgpu_texture_handle_mipmaps(state, single) });
        for texture in [partial, volume, float, foreign] {
            unsafe { flight_free_wgpu_texture_handle(texture) };
        }
        free_state(other);
        free_state(state);
    }
}

mod flight_set_wgpu_texture_descriptor_dimension {
    use super::*;

    #[test]
    fn refuses_unknown_codes_and_null() {
        let descriptor = unsafe { flight_create_wgpu_texture_descriptor(4, 4) };
        assert!(unsafe { flight_set_wgpu_texture_descriptor_dimension(descriptor, 4) });
        assert!(!unsafe { flight_set_wgpu_texture_descriptor_dimension(descriptor, 5) });
        assert!(!unsafe { flight_set_wgpu_texture_descriptor_dimension(descriptor, -1) });
        assert!(!unsafe { flight_set_wgpu_texture_descriptor_dimension(null_mut(), 0) });
        unsafe { flight_free_wgpu_texture_descriptor(descriptor) };
    }
}

mod flight_set_wgpu_texture_descriptor_depth_or_array_layers {
    use super::*;

    #[test]
    fn refuses_zero_and_null() {
        let descriptor = unsafe { flight_create_wgpu_texture_descriptor(4, 4) };
        assert!(unsafe { flight_set_wgpu_texture_descriptor_depth_or_array_layers(descriptor, 2) });
        assert!(!unsafe {
            flight_set_wgpu_texture_descriptor_depth_or_array_layers(descriptor, 0)
        });
        assert!(!unsafe {
            flight_set_wgpu_texture_descriptor_depth_or_array_layers(null_mut(), 1)
        });
        unsafe { flight_free_wgpu_texture_descriptor(descriptor) };
    }
}

mod flight_set_wgpu_texture_descriptor_format {
    use super::*;

    #[test]
    fn accepts_the_extended_codes_and_refuses_unknown_ones() {
        let descriptor = unsafe { flight_create_wgpu_texture_descriptor(4, 4) };
        for code in -1..=7 {
            assert!(unsafe { flight_set_wgpu_texture_descriptor_format(descriptor, code) });
        }
        assert!(!unsafe { flight_set_wgpu_texture_descriptor_format(descriptor, 8) });
        assert!(!unsafe { flight_set_wgpu_texture_descriptor_format(descriptor, -2) });
        assert!(!unsafe { flight_set_wgpu_texture_descriptor_format(null_mut(), 0) });
        unsafe { flight_free_wgpu_texture_descriptor(descriptor) };
    }
}

mod flight_set_wgpu_texture_descriptor_mip_level_count {
    use super::*;

    #[test]
    fn refuses_null() {
        assert!(!unsafe { flight_set_wgpu_texture_descriptor_mip_level_count(null_mut(), 1) });
    }
}

mod flight_write_wgpu_texture_handle {
    use super::*;

    #[test]
    fn refuses_a_texture_from_another_wgpu_instance_whose_ids_collide() {
        // Each headless host owns its own wgpu instance, so both first textures carry the same
        // per-instance id and the devices compare equal; only the device handle tells them apart.
        let state = create_state();
        let other = create_state();
        let texture = create_texture(state, 2, 2, 0, 1, 1, 0);
        let bystander = create_texture(other, 2, 2, 0, 1, 1, 0);
        let red = [255u8, 0, 0, 255].repeat(4);
        assert!(!write(other, texture, 0, 0, 0, 0, 2, 2, 1, &red, 8, 2));
        assert!(
            read_texel_rows(other, bystander, 0, 0)
                .iter()
                .all(|byte| *byte == 0)
        );
        assert!(!unsafe { flight_generate_wgpu_texture_handle_mipmaps(other, texture) });
        unsafe { flight_free_wgpu_texture_handle(bystander) };
        unsafe { flight_free_wgpu_texture_handle(texture) };
        free_state(other);
        free_state(state);
    }

    #[test]
    fn writes_one_region_of_one_layer_and_level() {
        let state = create_state();
        let texture = create_texture(state, 4, 4, 1, 2, 0, 0);
        // Rows are padded to 12 bytes to prove bytes_per_row is honoured.
        let mut bytes = Vec::new();
        for row in 0..2u8 {
            bytes.extend_from_slice(&[10 + row, 20, 30, 40, 50 + row, 60, 70, 80, 0, 0, 0, 0]);
        }
        assert!(write(
            state,
            texture,
            0,
            1,
            2,
            1,
            2,
            2,
            1,
            &bytes[..20],
            12,
            2
        ));
        let layer1 = read_texel_rows(state, texture, 0, 1);
        let texel = |x: usize, y: usize| &layer1[(y * 4 + x) * 4..(y * 4 + x) * 4 + 4];
        assert_eq!(texel(1, 2), &[10, 20, 30, 40]);
        assert_eq!(texel(2, 3), &[51, 60, 70, 80]);
        assert_eq!(texel(0, 2), &[0, 0, 0, 0]);
        assert!(
            read_texel_rows(state, texture, 0, 0)
                .iter()
                .all(|byte| *byte == 0)
        );
        unsafe { flight_free_wgpu_texture_handle(texture) };
        free_state(state);
    }

    #[test]
    fn refuses_regions_layouts_and_levels_outside_the_texture() {
        let state = create_state();
        let texture = create_texture(state, 4, 4, 1, 2, 2, 0);
        let bytes = [0u8; 256];
        assert!(write(state, texture, 1, 0, 0, 0, 2, 2, 1, &bytes, 8, 2));
        // Level 1 is 2x2, there is no level 2, and there are only 2 layers.
        assert!(!write(state, texture, 1, 1, 0, 0, 2, 2, 1, &bytes, 8, 2));
        assert!(!write(state, texture, 2, 0, 0, 0, 1, 1, 1, &bytes, 4, 1));
        assert!(!write(state, texture, 0, 0, 0, 1, 1, 1, 2, &bytes, 4, 1));
        assert!(!write(
            state,
            texture,
            0,
            u32::MAX,
            0,
            0,
            2,
            1,
            1,
            &bytes,
            8,
            1
        ));
        // A short row, a short image, a short buffer and an empty region.
        assert!(!write(state, texture, 0, 0, 0, 0, 2, 2, 1, &bytes, 7, 2));
        assert!(!write(state, texture, 0, 0, 0, 0, 2, 2, 1, &bytes, 8, 1));
        assert!(!write(
            state,
            texture,
            0,
            0,
            0,
            0,
            2,
            2,
            1,
            &bytes[..15],
            8,
            2
        ));
        assert!(!write(state, texture, 0, 0, 0, 0, 0, 2, 1, &bytes, 8, 2));
        assert!(!unsafe {
            flight_write_wgpu_texture_handle(state, texture, 0, 0, 0, 0, 1, 1, 1, null(), 4, 4, 1)
        });
        let other = create_state();
        assert!(!write(other, texture, 0, 0, 0, 0, 1, 1, 1, &bytes, 4, 1));
        unsafe { flight_free_wgpu_texture_handle(texture) };
        assert!(!write(state, texture, 0, 0, 0, 0, 1, 1, 1, &bytes, 4, 1));
        free_state(other);
        free_state(state);
    }
}

fn create_state() -> *mut flight_sdk::WgpuRenderState {
    let host = create_headless_host(None).expect("a headless host");
    let device = get_headless_host_wgpu_device(&host)
        .expect("a headless device")
        .clone();
    // The host only lends its device; the state keeps its own reference to it.
    return Box::into_raw(Box::new(create_wgpu_render_state(&device, None)));
}

fn create_texture(
    state: *mut flight_sdk::WgpuRenderState,
    width: u32,
    height: u32,
    dimension: i32,
    layers: u32,
    mips: u32,
    format: i32,
) -> *mut FfiWgpuTextureHandle {
    let descriptor = unsafe { flight_create_wgpu_texture_descriptor(width.max(1), height) };
    unsafe {
        assert!(flight_set_wgpu_texture_descriptor_dimension(
            descriptor, dimension
        ));
        assert!(flight_set_wgpu_texture_descriptor_depth_or_array_layers(
            descriptor, layers
        ));
        assert!(flight_set_wgpu_texture_descriptor_mip_level_count(
            descriptor, mips
        ));
        assert!(flight_set_wgpu_texture_descriptor_format(
            descriptor, format
        ));
        // An oversized width is set past the constructor to reach the device limit check.
        (*descriptor).width = width;
    }
    let texture = unsafe { flight_create_wgpu_texture_handle_from_descriptor(state, descriptor) };
    unsafe { flight_free_wgpu_texture_descriptor(descriptor) };
    return texture;
}

fn free_state(state: *mut flight_sdk::WgpuRenderState) {
    drop(unsafe { Box::from_raw(state) });
}

// Every texel of one level of one layer, tightly packed as 4-byte texels.
fn read_texel_rows(
    state: *mut flight_sdk::WgpuRenderState,
    texture: *mut FfiWgpuTextureHandle,
    level: u32,
    layer: u32,
) -> Vec<u8> {
    let native = get_wgpu_render_state_native_device(unsafe { &*state });
    let texture = ffi_resolve_wgpu_texture_handle(texture)
        .expect("a texture")
        .texture;
    let width = (texture.width() >> level).max(1);
    let height = (texture.height() >> level).max(1);
    let buffer = native.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(256 * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = native
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: level,
            origin: wgpu::Origin3d {
                x: 0,
                y: 0,
                z: layer,
            },
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    native.queue.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |result| {
        result.expect("a mapped read-back")
    });
    native
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("a finished read-back");
    let mapped = buffer.slice(..).get_mapped_range().expect("a mapped range");
    let mut texels = Vec::new();
    for row in 0..height as usize {
        texels.extend_from_slice(&mapped[row * 256..row * 256 + width as usize * 4]);
    }
    return texels;
}

fn write(
    state: *mut flight_sdk::WgpuRenderState,
    texture: *mut FfiWgpuTextureHandle,
    level: u32,
    x: u32,
    y: u32,
    z: u32,
    width: u32,
    height: u32,
    depth: u32,
    bytes: &[u8],
    bytes_per_row: u32,
    rows_per_image: u32,
) -> bool {
    return unsafe {
        flight_write_wgpu_texture_handle(
            state,
            texture,
            level,
            x,
            y,
            z,
            width,
            height,
            depth,
            bytes.as_ptr(),
            bytes.len(),
            bytes_per_row,
            rows_per_image,
        )
    };
}
