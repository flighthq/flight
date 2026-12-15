//! flight-compiler: target-native

use flight_render_wgpu::*;

use crate::support::*;

// A real texture carrying exactly the chain `generate_wgpu_mipmaps` renders into.
fn create_mip_texture(
    state: &WgpuRenderState,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
) -> wgpu::Texture {
    return create_layered_mip_texture(state, width, height, 1, wgpu::TextureDimension::D2, format);
}

// A real texture of `layers` array layers (or depth slices for 3D) carrying the full 2D chain.
fn create_layered_mip_texture(
    state: &WgpuRenderState,
    width: u32,
    height: u32,
    layers: u32,
    dimension: wgpu::TextureDimension,
    format: wgpu::TextureFormat,
) -> wgpu::Texture {
    let native = get_wgpu_render_state_native_device(state);
    return native.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: layers,
        },
        mip_level_count: get_wgpu_mip_level_count(width, height),
        sample_count: 1,
        dimension,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
}

// (render-pass begins, submits) among the recorded commands.
fn pass_and_submit_counts(
    records: &std::sync::Arc<std::sync::Mutex<Vec<WgpuCommandRecord>>>,
) -> (usize, usize) {
    let records = records.lock().unwrap();
    let passes = records
        .iter()
        .filter(|record| matches!(record, WgpuCommandRecord::BeginRenderPass(_)))
        .count();
    let submits = records
        .iter()
        .filter(|record| matches!(record, WgpuCommandRecord::Submit(_)))
        .count();
    return (passes, submits);
}

fn mipmap_pipeline(
    state: &WgpuRenderState,
    format: wgpu::TextureFormat,
) -> Option<wgpu::RenderPipeline> {
    return get_wgpu_render_state_runtime(state)
        .context
        .read()
        .unwrap()
        .mipmap_pipeline_cache
        .get(&format)
        .map(|cached| cached.pipeline.clone());
}

mod generate_wgpu_mipmaps {
    use super::*;

    // A 4x4 texture has 3 levels: one downsample pass into each of levels 1 and 2, then one submit
    // (the source's beginRenderPass and submit spies), all valid on the real device.
    #[test]
    fn renders_one_downsample_pass_per_generated_mip_level_for_a_multi_level_texture() {
        let mut state = create_wgpu_render_state_for_test(None);
        let texture = create_mip_texture(&state, 4, 4, wgpu::TextureFormat::Rgba8Unorm);
        assert_eq!(texture.mip_level_count(), 3);
        let native = get_wgpu_render_state_native_device(&state);
        let records = record_test_commands(&native);
        let ((), error) = capture_wgpu_validation_error(&native, || {
            generate_wgpu_mipmaps(&mut state, &texture, 4, 4, wgpu::TextureFormat::Rgba8Unorm);
        });
        assert!(error.is_none(), "{error:?}");
        assert_eq!(pass_and_submit_counts(&records), (2, 1));
        assert!(mipmap_pipeline(&state, wgpu::TextureFormat::Rgba8Unorm).is_some());
    }

    // A 6-layer (cube-compatible) 4x4 texture gets its own chain per layer: two passes per layer,
    // all in one submit, every single-layer 2D view valid against the 2D downsample binding.
    #[test]
    fn renders_a_chain_for_every_array_layer_of_a_cube_or_array_texture() {
        for layers in [6, 3] {
            let mut state = create_wgpu_render_state_for_test(None);
            let texture = create_layered_mip_texture(
                &state,
                4,
                4,
                layers,
                wgpu::TextureDimension::D2,
                wgpu::TextureFormat::Rgba8Unorm,
            );
            let native = get_wgpu_render_state_native_device(&state);
            let records = record_test_commands(&native);
            let ((), error) = capture_wgpu_validation_error(&native, || {
                generate_wgpu_mipmaps(&mut state, &texture, 4, 4, wgpu::TextureFormat::Rgba8Unorm);
            });
            assert!(error.is_none(), "{layers} layers: {error:?}");
            assert_eq!(
                pass_and_submit_counts(&records),
                (2 * layers as usize, 1),
                "{layers} layers"
            );
        }
    }

    // A 3D texture's depth slices are not layers a 2D pass can target; it is left untouched, with
    // no pass, no submit, no pipeline and no validation error.
    #[test]
    fn is_a_no_op_for_a_3d_texture() {
        let mut state = create_wgpu_render_state_for_test(None);
        let texture = create_layered_mip_texture(
            &state,
            4,
            4,
            4,
            wgpu::TextureDimension::D3,
            wgpu::TextureFormat::Rgba8Unorm,
        );
        let native = get_wgpu_render_state_native_device(&state);
        let records = record_test_commands(&native);
        let ((), error) = capture_wgpu_validation_error(&native, || {
            generate_wgpu_mipmaps(&mut state, &texture, 4, 4, wgpu::TextureFormat::Rgba8Unorm);
        });
        assert!(error.is_none(), "{error:?}");
        assert_eq!(pass_and_submit_counts(&records), (0, 0));
        assert!(mipmap_pipeline(&state, wgpu::TextureFormat::Rgba8Unorm).is_none());
    }

    #[test]
    fn is_a_no_op_for_a_single_level_1x1_texture() {
        let mut state = create_wgpu_render_state_for_test(None);
        let texture = create_mip_texture(&state, 1, 1, wgpu::TextureFormat::Rgba8Unorm);
        let records = record_test_commands(&get_wgpu_render_state_native_device(&state));
        generate_wgpu_mipmaps(&mut state, &texture, 1, 1, wgpu::TextureFormat::Rgba8Unorm);
        assert_eq!(pass_and_submit_counts(&records), (0, 0));
        assert!(
            get_wgpu_render_state_runtime(&state)
                .context
                .read()
                .unwrap()
                .mipmap_pipeline_cache
                .is_empty()
        );
    }

    #[test]
    fn builds_the_downsample_pipeline_once_and_reuses_it_across_textures() {
        let mut state = create_wgpu_render_state_for_test(None);
        let first = create_mip_texture(&state, 4, 4, wgpu::TextureFormat::Rgba8Unorm);
        generate_wgpu_mipmaps(&mut state, &first, 4, 4, wgpu::TextureFormat::Rgba8Unorm);
        let pipeline = mipmap_pipeline(&state, wgpu::TextureFormat::Rgba8Unorm);
        assert!(pipeline.is_some());
        let second = create_mip_texture(&state, 8, 8, wgpu::TextureFormat::Rgba8Unorm);
        generate_wgpu_mipmaps(&mut state, &second, 8, 8, wgpu::TextureFormat::Rgba8Unorm);
        assert_eq!(
            mipmap_pipeline(&state, wgpu::TextureFormat::Rgba8Unorm),
            pipeline
        );
    }

    #[test]
    fn keeps_linear_and_srgb_downsample_pipelines_distinct() {
        let mut state = create_wgpu_render_state_for_test(None);
        let linear = create_mip_texture(&state, 4, 4, wgpu::TextureFormat::Rgba8Unorm);
        let srgb = create_mip_texture(&state, 4, 4, wgpu::TextureFormat::Rgba8UnormSrgb);
        generate_wgpu_mipmaps(&mut state, &linear, 4, 4, wgpu::TextureFormat::Rgba8Unorm);
        generate_wgpu_mipmaps(&mut state, &srgb, 4, 4, wgpu::TextureFormat::Rgba8UnormSrgb);
        assert_eq!(
            get_wgpu_render_state_runtime(&state)
                .context
                .read()
                .unwrap()
                .mipmap_pipeline_cache
                .len(),
            2
        );
    }
}

mod get_wgpu_mip_level_count {
    use super::*;

    #[test]
    fn returns_1_for_a_1x1_base() {
        assert_eq!(get_wgpu_mip_level_count(1, 1), 1);
    }

    #[test]
    fn counts_the_full_chain_down_to_1x1_using_the_larger_dimension() {
        assert_eq!(get_wgpu_mip_level_count(8, 8), 4);
        assert_eq!(get_wgpu_mip_level_count(256, 1), 9);
        assert_eq!(get_wgpu_mip_level_count(5, 3), 3);
    }
}

mod register_wgpu_mipmap_generation {
    use super::*;

    #[test]
    fn installs_generate_wgpu_mipmaps_on_the_runtime_slot() {
        let mut state = create_wgpu_render_state_for_test(None);
        assert!(
            get_wgpu_render_state_runtime(&state)
                .mipmap_generator
                .is_none()
        );
        register_wgpu_mipmap_generation(&mut state);
        let generator = get_wgpu_render_state_runtime(&state)
            .mipmap_generator
            .expect("the generator is installed");
        let expected: WgpuMipmapGenerator = generate_wgpu_mipmaps;
        assert!(std::ptr::fn_addr_eq(generator, expected));
    }
}
