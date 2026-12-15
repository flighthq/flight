//! flight-compiler: target-native

//! The render-wgpu mip generator measured on a real adapter: every layer of a cube-shaped and an
//! array texture is read back at every level. The noop device the render-wgpu tests use validates
//! calls but draws nothing, so the pixel proof that each layer's chain holds that layer's own
//! average, with no other layer mixed in, lives here beside the headless host's adapter rig.

use flight_host_headless::*;
use flight_render_wgpu::*;

use crate::support::*;

const SIZE: u32 = 4;
const LEVELS: u32 = 3;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
// copy_texture_to_buffer rows are 256-byte aligned; a 4x4 level fits one row block per image.
const ROW_BYTES: u32 = 256;
const IMAGE_BYTES: u64 = (ROW_BYTES * SIZE) as u64;

// Level 0 of `layer`: red and blue name the layer, green alternates 0 and 200 in a checker, so
// every downsampled texel's green is the 2x2 average 100 and its red and blue stay the layer's own.
fn layer_texel(layer: u32, x: u32, y: u32) -> [u8; 4] {
    let checker = if (x + y) % 2 == 0 { 0 } else { 200 };
    return [
        (30 * (layer + 1)) as u8,
        checker,
        (250 - 30 * layer) as u8,
        255,
    ];
}

fn create_layered_texture(
    native: &WgpuNativeDevice,
    layers: u32,
    dimension: wgpu::TextureDimension,
) -> wgpu::Texture {
    let texture = native.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: layers,
        },
        mip_level_count: LEVELS,
        sample_count: 1,
        dimension,
        format: FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let mut data = Vec::with_capacity((SIZE * SIZE * 4 * layers) as usize);
    for layer in 0..layers {
        for y in 0..SIZE {
            for x in 0..SIZE {
                data.extend_from_slice(&layer_texel(layer, x, y));
            }
        }
    }
    native.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(SIZE * 4),
            rows_per_image: Some(SIZE),
        },
        wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: layers,
        },
    );
    return texture;
}

// Every texel of every level of every layer (or depth slice), as `[layer][level]` rows of RGBA.
fn read_back_levels(native: &WgpuNativeDevice, texture: &wgpu::Texture) -> Vec<Vec<Vec<[u8; 4]>>> {
    let layers = texture.depth_or_array_layers();
    let is_3d = texture.dimension() == wgpu::TextureDimension::D3;
    let buffer = native.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: IMAGE_BYTES * u64::from(layers * LEVELS),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = native
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    for layer in 0..layers {
        for level in 0..LEVELS {
            let extent = SIZE >> level;
            // A 3D level shrinks in depth too; slices past the level's depth are not read.
            if is_3d && layer >= (layers >> level).max(1) {
                continue;
            }
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture,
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
                        offset: IMAGE_BYTES * u64::from(layer * LEVELS + level),
                        bytes_per_row: Some(ROW_BYTES),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d {
                    width: extent,
                    height: extent,
                    depth_or_array_layers: 1,
                },
            );
        }
    }
    native.queue.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |result| {
        result.expect("the read-back buffer maps");
    });
    native
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the device settles");
    let bytes = buffer
        .slice(..)
        .get_mapped_range()
        .expect("the mapped range")
        .to_vec();
    let mut out = Vec::new();
    for layer in 0..layers {
        let mut levels = Vec::new();
        for level in 0..LEVELS {
            let extent = SIZE >> level;
            let base = (IMAGE_BYTES * u64::from(layer * LEVELS + level)) as usize;
            let mut texels = Vec::new();
            for y in 0..extent {
                for x in 0..extent {
                    let at = base + (y * ROW_BYTES + x * 4) as usize;
                    texels.push([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
                }
            }
            levels.push(texels);
        }
        out.push(levels);
    }
    return out;
}

fn is_near(actual: [u8; 4], expected: [u8; 4]) -> bool {
    return actual
        .iter()
        .zip(expected.iter())
        .all(|(a, e)| a.abs_diff(*e) <= 2);
}

// Generates the chain for a `layers`-layer texture and checks every texel of every level of every
// layer: level 0 is untouched, and each lower level is that layer's own colour with green 100.
fn verify_layered_chain(test: &str, layers: u32) {
    let Some(host) = create_test_headless_host(test) else {
        return;
    };
    let mut state = create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
    let native = get_wgpu_render_state_native_device(&state);
    let texture = create_layered_texture(&native, layers, wgpu::TextureDimension::D2);
    let scope = native
        .device
        .push_error_scope(wgpu::ErrorFilter::Validation);
    generate_wgpu_mipmaps(&mut state, &texture, SIZE, SIZE, FORMAT);
    let error = pollster::block_on(scope.pop());
    assert!(error.is_none(), "{test}: {error:?}");
    let levels = read_back_levels(&native, &texture);
    let mut wrong = Vec::new();
    for layer in 0..layers {
        for level in 0..LEVELS {
            let extent = SIZE >> level;
            for (index, texel) in levels[layer as usize][level as usize].iter().enumerate() {
                let (x, y) = (index as u32 % extent, index as u32 / extent);
                let expected = if level == 0 {
                    layer_texel(layer, x, y)
                } else {
                    let own = layer_texel(layer, 0, 0);
                    [own[0], 100, own[2], 255]
                };
                if !is_near(*texel, expected) {
                    wrong.push(format!(
                        "layer {layer} level {level} ({x},{y}): {texel:?} != {expected:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{test}:\n{}", wrong.join("\n"));
}

mod generate_wgpu_mipmaps {
    use super::*;

    #[test]
    fn gives_each_face_of_a_cube_shaped_texture_its_own_chain() {
        verify_layered_chain("gives_each_face_of_a_cube_shaped_texture_its_own_chain", 6);
    }

    #[test]
    fn gives_each_layer_of_an_array_texture_its_own_chain() {
        verify_layered_chain("gives_each_layer_of_an_array_texture_its_own_chain", 3);
    }

    // A 3D texture is left as uploaded: level 0 keeps its slices and the lower levels keep the
    // zero contents a new texture starts with.
    #[test]
    fn leaves_a_3d_texture_untouched() {
        let Some(host) = create_test_headless_host("leaves_a_3d_texture_untouched") else {
            return;
        };
        let mut state =
            create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let native = get_wgpu_render_state_native_device(&state);
        let texture = create_layered_texture(&native, SIZE, wgpu::TextureDimension::D3);
        let scope = native
            .device
            .push_error_scope(wgpu::ErrorFilter::Validation);
        generate_wgpu_mipmaps(&mut state, &texture, SIZE, SIZE, FORMAT);
        let error = pollster::block_on(scope.pop());
        assert!(error.is_none(), "{error:?}");
        let levels = read_back_levels(&native, &texture);
        for slice in 0..SIZE {
            for level in 0..LEVELS {
                if slice >= (SIZE >> level).max(1) {
                    continue;
                }
                let extent = SIZE >> level;
                for (index, texel) in levels[slice as usize][level as usize].iter().enumerate() {
                    let (x, y) = (index as u32 % extent, index as u32 / extent);
                    let expected = if level == 0 {
                        layer_texel(slice, x, y)
                    } else {
                        [0, 0, 0, 0]
                    };
                    assert_eq!(*texel, expected, "slice {slice} level {level} ({x},{y})");
                }
            }
        }
    }
}
