//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_render_wgpu::*;

use crate::support::*;

const QUAD_WGSL: &str = "
struct U { offset : vec2f, }
@group(0) @binding(0) var<uniform> u : U;
@vertex fn vs(@location(0) corner : vec2f) -> @builtin(position) vec4f {
  return vec4f(corner + u.offset, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4f { return vec4f(1.0, 1.0, 0.0, 1.0); }
";

const TRIANGLE_WGSL: &str = "
@vertex fn vs_main(@builtin(vertex_index) i : u32) -> @builtin(position) vec4f {
  return vec4f(f32(i % 2u), f32(i / 2u), 0.5, 1.0);
}
@fragment fn fs_main() -> @location(0) vec4f { return vec4f(1.0); }
";

// A WGPU_CUSTOM_BUFFER_USAGE code by name.
fn usage(name: &str) -> u32 {
    return WGPU_CUSTOM_BUFFER_USAGE
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, code)| *code)
        .expect("a custom buffer use");
}

fn texture_target(state: &WgpuRenderState) -> WgpuRenderTarget {
    let target =
        create_wgpu_texture_render_target(state, 32.0, 16.0, Some(state.format), None, None);
    return WgpuRenderTarget::Texture(Arc::new(RwLock::new(target)));
}

fn uniform_layout(state: &WgpuRenderState, dynamic: bool) -> WgpuCustomBindGroupLayout {
    let mut descriptor = create_wgpu_bind_group_layout_descriptor();
    assert!(append_wgpu_bind_group_layout_buffer(
        &mut descriptor,
        0,
        wgpu::ShaderStages::VERTEX,
        false,
        dynamic,
    ));
    return create_wgpu_bind_group_layout(state, &descriptor).expect("a uniform layout");
}

fn uniform_group(
    state: &WgpuRenderState,
    layout: &WgpuCustomBindGroupLayout,
    buffer: &wgpu::Buffer,
) -> WgpuCustomBindGroup {
    let mut descriptor = create_wgpu_bind_group_descriptor(layout);
    assert!(append_wgpu_bind_group_buffer(
        &mut descriptor,
        0,
        buffer,
        0,
        16
    ));
    return create_wgpu_bind_group(state, &descriptor).expect("a uniform group");
}

fn quad_descriptor(
    state: &WgpuRenderState,
    layout: &WgpuCustomBindGroupLayout,
) -> WgpuCustomRenderPipelineDescriptor {
    let module = create_wgpu_shader_module(state, QUAD_WGSL).expect("the quad module");
    let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
    assert!(append_wgpu_render_pipeline_bind_group_layout(
        &mut descriptor,
        layout
    ));
    assert!(append_wgpu_render_pipeline_vertex_buffer(
        &mut descriptor,
        8,
        wgpu::VertexStepMode::Vertex,
    ));
    assert!(append_wgpu_render_pipeline_vertex_attribute(
        &mut descriptor,
        wgpu::VertexFormat::Float32x2,
        0,
        0,
    ));
    return descriptor;
}

// Runs `check` inside a custom draw on a fresh 32x16 texture pass, then ends the frame under a
// validation scope and returns whether the device reported nothing, so a test can tell that the
// commands the draw accepted were valid in the pass.
fn with_draw(state: &mut WgpuRenderState, check: impl FnOnce(&mut WgpuCustomDraw<'_>)) -> bool {
    let native = get_wgpu_render_state_native_device(state);
    let scope = native
        .device
        .push_error_scope(wgpu::ErrorFilter::Validation);
    let target = texture_target(state);
    let pass = begin_wgpu_render_pass(state, &target, None);
    let mut draw = begin_wgpu_custom_draw(pass.state).expect("an open custom draw");
    check(&mut draw);
    end_wgpu_custom_draw(draw);
    end_wgpu_render_pass(pass);
    return block_on(scope.pop()).is_none();
}

// A single-sample caller target 32x16 in the state's format, as Flight's texture target is, over a
// `depth_stencil` attachment.
fn caller_target(
    state: &WgpuRenderState,
    depth_stencil: wgpu::TextureFormat,
) -> WgpuCustomRenderTarget {
    let color = create_wgpu_attachment_texture(state, 32, 16, state.format, 1).unwrap();
    let depth = create_wgpu_attachment_texture(state, 32, 16, depth_stencil, 1).unwrap();
    return create_wgpu_custom_render_target(state, &color, &depth, None).unwrap();
}

// A render state on a noop device enabling exactly the compression `features` asked for.
fn state_with_compression(features: wgpu::Features) -> WgpuRenderState {
    let native = if features.is_empty() {
        create_test_native_device_without_features()
    } else {
        create_test_native_device_with_features(features)
    };
    assert_eq!(
        native.device.features() & features,
        features,
        "the noop adapter offers them"
    );
    return create_wgpu_render_state(&create_test_wgpu_device(native), Some(&test_default()));
}

// A recorder bound like `bind_recorder_quad` but with a dynamic 16-byte uniform binding over a
// 768-byte buffer, so each draw can read the uniform at offset 0, 256 or 512.
fn bind_recorder_dynamic_quad(recorder: &mut WgpuCustomDrawRecorder, state: &WgpuRenderState) {
    let layout = uniform_layout(state, true);
    let uniform = create_wgpu_buffer(state, 768, usage("UNIFORM")).unwrap();
    let group = uniform_group(state, &layout, &uniform);
    let vertices = create_wgpu_buffer(state, 48, usage("VERTEX")).unwrap();
    let descriptor = quad_descriptor(state, &layout);
    let pipeline = create_wgpu_custom_draw_recorder_render_pipeline(recorder, &descriptor).unwrap();
    assert!(set_wgpu_custom_draw_recorder_pipeline(recorder, &pipeline));
    assert!(set_wgpu_custom_draw_recorder_bind_group(
        recorder,
        0,
        &group,
        &[0]
    ));
    assert!(set_wgpu_custom_draw_recorder_vertex_buffer(
        recorder, 0, &vertices, 0
    ));
}

fn draw_ranges(counts: &[u32]) -> Vec<WgpuCustomDrawRange> {
    return counts
        .iter()
        .map(|count| WgpuCustomDrawRange {
            vertex_count: *count,
            instance_count: 1,
            first_vertex: 0,
            first_instance: 0,
        })
        .collect();
}

fn indexed_ranges(counts: &[u32]) -> Vec<WgpuCustomIndexedDrawRange> {
    return counts
        .iter()
        .map(|count| WgpuCustomIndexedDrawRange {
            index_count: *count,
            instance_count: 1,
            first_index: 0,
            base_vertex: 0,
            first_instance: 0,
        })
        .collect();
}

// The detached recorder forms share the draw forms' checks; these cases run each one alone, without
// a draw, against the target the recorder was created for.
fn with_recorder(
    state: &mut WgpuRenderState,
    check: impl FnOnce(&mut WgpuCustomDrawRecorder, &WgpuRenderState),
) {
    let mut recorder = None;
    with_draw(state, |draw| {
        recorder = Some(create_wgpu_custom_draw_recorder(draw))
    });
    check(&mut recorder.unwrap(), state);
}

// A recorder with a pipeline, its uniform group and a 48-byte vertex buffer bound: six vertices fit.
fn bind_recorder_quad(recorder: &mut WgpuCustomDrawRecorder, state: &WgpuRenderState) {
    let layout = uniform_layout(state, false);
    let uniform = create_wgpu_buffer(state, 16, usage("UNIFORM")).unwrap();
    let group = uniform_group(state, &layout, &uniform);
    let vertices = create_wgpu_buffer(state, 48, usage("VERTEX")).unwrap();
    let descriptor = quad_descriptor(state, &layout);
    let pipeline = create_wgpu_custom_draw_recorder_render_pipeline(recorder, &descriptor).unwrap();
    assert!(set_wgpu_custom_draw_recorder_pipeline(recorder, &pipeline));
    assert!(set_wgpu_custom_draw_recorder_bind_group(
        recorder,
        0,
        &group,
        &[]
    ));
    assert!(set_wgpu_custom_draw_recorder_vertex_buffer(
        recorder, 0, &vertices, 0
    ));
}

mod append_wgpu_bind_group_buffer {
    use super::*;

    #[test]
    fn appends_a_buffer_range() {
        let state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let buffer = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let mut descriptor = create_wgpu_bind_group_descriptor(&layout);
        assert!(append_wgpu_bind_group_buffer(
            &mut descriptor,
            2,
            &buffer,
            4,
            8
        ));
        assert!(matches!(
            descriptor.entries.as_slice(),
            [(
                2,
                WgpuCustomBindingResource::Buffer {
                    offset: 4,
                    size: 8,
                    ..
                }
            )]
        ));
    }
}

mod append_wgpu_bind_group_layout_buffer {
    use super::*;

    #[test]
    fn appends_vertex_and_fragment_bindings_and_refuses_other_stages() {
        let mut descriptor = create_wgpu_bind_group_layout_descriptor();
        assert!(append_wgpu_bind_group_layout_buffer(
            &mut descriptor,
            0,
            wgpu::ShaderStages::VERTEX_FRAGMENT,
            true,
            false,
        ));
        assert!(!append_wgpu_bind_group_layout_buffer(
            &mut descriptor,
            1,
            wgpu::ShaderStages::COMPUTE,
            false,
            false,
        ));
        assert!(!append_wgpu_bind_group_layout_buffer(
            &mut descriptor,
            1,
            wgpu::ShaderStages::NONE,
            false,
            false,
        ));
        assert_eq!(
            descriptor.entries,
            vec![WgpuCustomBindGroupLayoutEntry {
                binding: 0,
                kind: WgpuCustomBindingKind::Buffer {
                    storage: true,
                    dynamic: false
                },
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            }]
        );
    }
}

mod append_wgpu_bind_group_layout_sampler {
    use super::*;

    #[test]
    fn appends_a_filtering_or_non_filtering_binding() {
        let mut descriptor = create_wgpu_bind_group_layout_descriptor();
        assert!(append_wgpu_bind_group_layout_sampler(
            &mut descriptor,
            1,
            wgpu::ShaderStages::FRAGMENT,
            false,
        ));
        assert_eq!(
            descriptor.entries[0].kind,
            WgpuCustomBindingKind::Sampler { filtering: false }
        );
    }
}

mod append_wgpu_bind_group_layout_texture {
    use super::*;

    #[test]
    fn refuses_a_one_dimensional_view() {
        let mut descriptor = create_wgpu_bind_group_layout_descriptor();
        assert!(append_wgpu_bind_group_layout_texture(
            &mut descriptor,
            0,
            wgpu::ShaderStages::FRAGMENT,
            wgpu::TextureViewDimension::Cube,
        ));
        assert!(!append_wgpu_bind_group_layout_texture(
            &mut descriptor,
            1,
            wgpu::ShaderStages::FRAGMENT,
            wgpu::TextureViewDimension::D1,
        ));
        assert_eq!(descriptor.entries.len(), 1);
    }
}

mod append_wgpu_bind_group_sampler {
    use super::*;

    #[test]
    fn appends_a_sampler() {
        let state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let sampler_descriptor =
            create_wgpu_sampler_descriptor(wgpu::FilterMode::Nearest, wgpu::AddressMode::Repeat);
        let sampler = create_wgpu_sampler(&state, &sampler_descriptor).unwrap();
        let mut descriptor = create_wgpu_bind_group_descriptor(&layout);
        assert!(append_wgpu_bind_group_sampler(&mut descriptor, 1, &sampler));
        assert!(matches!(
            descriptor.entries.as_slice(),
            [(1, WgpuCustomBindingResource::Sampler(_))]
        ));
    }
}

mod append_wgpu_bind_group_texture_view {
    use super::*;

    #[test]
    fn appends_a_view_a_texture_binding_accepts() {
        let state = create_wgpu_render_state_for_test(None);
        let native = get_wgpu_render_state_native_device(&state);
        let texture = native.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 4,
                height: 4,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view =
            create_wgpu_texture_view(&state, &texture, wgpu::TextureViewDimension::D2, 0, 0, 0, 0)
                .unwrap();
        let mut layout_descriptor = create_wgpu_bind_group_layout_descriptor();
        append_wgpu_bind_group_layout_texture(
            &mut layout_descriptor,
            0,
            wgpu::ShaderStages::FRAGMENT,
            wgpu::TextureViewDimension::D2,
        );
        let layout = create_wgpu_bind_group_layout(&state, &layout_descriptor).unwrap();
        let mut descriptor = create_wgpu_bind_group_descriptor(&layout);
        assert!(append_wgpu_bind_group_texture_view(
            &mut descriptor,
            0,
            &view
        ));
        assert!(create_wgpu_bind_group(&state, &descriptor).is_some());
    }
}

mod append_wgpu_render_pipeline_bind_group_layout {
    use super::*;

    #[test]
    fn appends_at_the_next_group_index() {
        let state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(append_wgpu_render_pipeline_bind_group_layout(
            &mut descriptor,
            &layout
        ));
        assert!(append_wgpu_render_pipeline_bind_group_layout(
            &mut descriptor,
            &layout
        ));
        assert_eq!(descriptor.bind_group_layouts.len(), 2);
    }
}

mod append_wgpu_render_pipeline_vertex_attribute {
    use super::*;

    #[test]
    fn needs_a_vertex_buffer_and_keeps_attributes_inside_a_strided_buffer() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        let format = wgpu::VertexFormat::Float32x2;
        assert!(!append_wgpu_render_pipeline_vertex_attribute(
            &mut descriptor,
            format,
            0,
            0
        ));
        assert!(append_wgpu_render_pipeline_vertex_buffer(
            &mut descriptor,
            8,
            wgpu::VertexStepMode::Vertex,
        ));
        assert!(!append_wgpu_render_pipeline_vertex_attribute(
            &mut descriptor,
            format,
            4,
            0
        ));
        assert!(append_wgpu_render_pipeline_vertex_attribute(
            &mut descriptor,
            format,
            0,
            0
        ));
        // A zero stride reads every vertex from the same bytes, so any offset is in range.
        assert!(append_wgpu_render_pipeline_vertex_buffer(
            &mut descriptor,
            0,
            wgpu::VertexStepMode::Instance,
        ));
        assert!(append_wgpu_render_pipeline_vertex_attribute(
            &mut descriptor,
            format,
            64,
            1
        ));
        assert_eq!(descriptor.vertex_buffers[0].attributes.len(), 1);
        assert_eq!(descriptor.vertex_buffers[1].attributes.len(), 1);
    }

    #[test]
    fn refuses_an_offset_off_the_smaller_of_4_and_the_format_size() {
        use wgpu::VertexFormat as V;
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(append_wgpu_render_pipeline_vertex_buffer(
            &mut descriptor,
            20,
            wgpu::VertexStepMode::Vertex,
        ));
        let cases = [
            (V::Sint8, 7, true),
            (V::Unorm8x2, 4, true),
            (V::Sint16, 1, false),
            (V::Uint16x2, 2, false),
            (V::Float16x4, 6, false),
            (V::Float16x4, 12, true),
        ];
        for (format, offset, accepted) in cases {
            assert_eq!(
                append_wgpu_render_pipeline_vertex_attribute(&mut descriptor, format, offset, 0),
                accepted,
                "{format:?} at {offset}"
            );
        }
        let formats: Vec<_> = descriptor.vertex_buffers[0]
            .attributes
            .iter()
            .map(|attribute| attribute.format)
            .collect();
        assert_eq!(formats, [V::Sint8, V::Unorm8x2, V::Float16x4]);
    }
}

mod append_wgpu_render_pipeline_vertex_buffer {
    use super::*;

    #[test]
    fn appends_an_empty_layout_at_the_next_slot() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(append_wgpu_render_pipeline_vertex_buffer(
            &mut descriptor,
            12,
            wgpu::VertexStepMode::Instance,
        ));
        assert_eq!(
            descriptor.vertex_buffers,
            vec![WgpuCustomVertexBufferLayout {
                attributes: Vec::new(),
                step_mode: wgpu::VertexStepMode::Instance,
                stride: 12,
            }]
        );
    }
}

mod copy_wgpu_texture_to_texture {
    use super::*;

    #[test]
    fn refuses_mismatched_out_of_level_and_overlapping_copies() {
        let state = create_wgpu_render_state_for_test(None);
        let rgba = Some(wgpu::TextureFormat::Rgba8Unorm);
        let d2 = wgpu::TextureViewDimension::D2;
        let source = descriptor_texture(&state, d2, 1, 1, rgba).unwrap();
        let destination = descriptor_texture(&state, d2, 1, 2, rgba).unwrap();
        let other =
            descriptor_texture(&state, d2, 1, 1, Some(wgpu::TextureFormat::Rg8Unorm)).unwrap();
        let copy = |from: &wgpu::Texture, to: &wgpu::Texture, mip: u32, x: u32, width: u32| {
            return copy_wgpu_texture_to_texture(
                &state, from, 0, 0, 0, 0, to, mip, x, 0, 0, width, 4, 1,
            );
        };
        assert!(copy(&source, &destination, 0, 4, 4));
        assert!(copy(&source, &destination, 1, 0, 4));
        // Outside the 4x4 level 1, another format, an empty region, and onto its own region.
        assert!(!copy(&source, &destination, 1, 1, 4));
        assert!(!copy(&source, &other, 0, 0, 4));
        assert!(!copy(&source, &destination, 0, 0, 0));
        assert!(!copy(&source, &source, 0, 2, 4));
        // An attachment is never a copy destination, nor multisampled one a source.
        let attachment =
            create_wgpu_attachment_texture(&state, 8, 8, wgpu::TextureFormat::Rgba8Unorm, 1)
                .unwrap();
        assert!(!copy(&source, &attachment, 0, 0, 4));
        let multisampled =
            create_wgpu_attachment_texture(&state, 8, 8, wgpu::TextureFormat::Rgba8Unorm, 4)
                .unwrap();
        assert!(!copy(&multisampled, &destination, 0, 0, 4));
    }
}

mod create_wgpu_attachment_texture {
    use super::*;

    #[test]
    fn creates_single_and_multisampled_color_and_depth_stencil_attachments() {
        let state = create_wgpu_render_state_for_test(None);
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        let depth = wgpu::TextureFormat::Depth24PlusStencil8;
        let color = create_wgpu_attachment_texture(&state, 8, 4, rgba, 1).unwrap();
        assert_eq!(
            (color.width(), color.height(), color.sample_count()),
            (8, 4, 1)
        );
        assert!(color.usage().contains(
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC
        ));
        let multisampled = create_wgpu_attachment_texture(&state, 8, 4, rgba, 4).unwrap();
        assert_eq!(multisampled.usage(), wgpu::TextureUsages::RENDER_ATTACHMENT);
        let stencil = create_wgpu_attachment_texture(&state, 8, 4, depth, 4).unwrap();
        assert_eq!((stencil.format(), stencil.sample_count()), (depth, 4));
    }

    #[test]
    fn refuses_extents_sample_counts_and_formats_it_cannot_attach() {
        let state = create_wgpu_render_state_for_test(None);
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        assert!(create_wgpu_attachment_texture(&state, 0, 4, rgba, 1).is_none());
        assert!(create_wgpu_attachment_texture(&state, 1 << 20, 4, rgba, 1).is_none());
        assert!(create_wgpu_attachment_texture(&state, 8, 4, rgba, 2).is_none());
        let compressed = wgpu::TextureFormat::Bc1RgbaUnorm;
        assert!(create_wgpu_attachment_texture(&state, 8, 4, compressed, 1).is_none());
        // Rgba32Float has no guaranteed 4x multisampling.
        let wide = wgpu::TextureFormat::Rgba32Float;
        assert!(create_wgpu_attachment_texture(&state, 8, 4, wide, 4).is_none());
    }
}

mod create_wgpu_bind_group {
    use super::*;

    #[test]
    fn builds_a_group_with_every_binding_of_its_layout() {
        let state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let buffer = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let mut descriptor = create_wgpu_bind_group_descriptor(&layout);
        assert!(create_wgpu_bind_group(&state, &descriptor).is_none());
        assert!(append_wgpu_bind_group_buffer(
            &mut descriptor,
            0,
            &buffer,
            0,
            0
        ));
        assert!(create_wgpu_bind_group(&state, &descriptor).is_some());
        // A duplicate binding is refused even though the count of bindings matches another layout.
        assert!(append_wgpu_bind_group_buffer(
            &mut descriptor,
            0,
            &buffer,
            0,
            16
        ));
        assert!(create_wgpu_bind_group(&state, &descriptor).is_none());
    }

    #[test]
    fn refuses_a_buffer_without_the_binding_use_or_a_range_outside_it() {
        let state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let vertex = create_wgpu_buffer(&state, 16, usage("VERTEX")).unwrap();
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        for (buffer, offset, size) in [(&vertex, 0, 16), (&uniform, 0, 32), (&uniform, 16, 0)] {
            let mut descriptor = create_wgpu_bind_group_descriptor(&layout);
            append_wgpu_bind_group_buffer(&mut descriptor, 0, buffer, offset, size);
            assert!(create_wgpu_bind_group(&state, &descriptor).is_none());
        }
    }

    #[test]
    fn refuses_a_layout_from_another_device() {
        let state = create_wgpu_render_state_for_test(None);
        let other = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&other, false);
        let buffer = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let mut descriptor = create_wgpu_bind_group_descriptor(&layout);
        append_wgpu_bind_group_buffer(&mut descriptor, 0, &buffer, 0, 16);
        assert!(create_wgpu_bind_group(&state, &descriptor).is_none());
    }

    #[test]
    fn reports_a_resource_the_device_refuses_as_none() {
        let state = create_wgpu_render_state_for_test(None);
        let mut layout_descriptor = create_wgpu_bind_group_layout_descriptor();
        append_wgpu_bind_group_layout_sampler(
            &mut layout_descriptor,
            0,
            wgpu::ShaderStages::FRAGMENT,
            false,
        );
        let layout = create_wgpu_bind_group_layout(&state, &layout_descriptor).unwrap();
        // A linear sampler cannot bind to a non-filtering binding; only the device knows the filter.
        let sampler_descriptor = create_wgpu_sampler_descriptor(
            wgpu::FilterMode::Linear,
            wgpu::AddressMode::ClampToEdge,
        );
        let sampler = create_wgpu_sampler(&state, &sampler_descriptor).unwrap();
        let mut descriptor = create_wgpu_bind_group_descriptor(&layout);
        append_wgpu_bind_group_sampler(&mut descriptor, 0, &sampler);
        assert!(create_wgpu_bind_group(&state, &descriptor).is_none());
    }
}

mod create_wgpu_bind_group_descriptor {
    use super::*;

    #[test]
    fn starts_empty_for_its_layout() {
        let state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let descriptor = create_wgpu_bind_group_descriptor(&layout);
        assert!(descriptor.entries.is_empty());
        assert_eq!(descriptor.layout.entries, layout.entries);
    }
}

mod create_wgpu_bind_group_layout {
    use super::*;

    #[test]
    fn refuses_a_duplicate_binding() {
        let state = create_wgpu_render_state_for_test(None);
        let mut descriptor = create_wgpu_bind_group_layout_descriptor();
        let stage = wgpu::ShaderStages::FRAGMENT;
        append_wgpu_bind_group_layout_sampler(&mut descriptor, 3, stage, true);
        assert!(create_wgpu_bind_group_layout(&state, &descriptor).is_some());
        append_wgpu_bind_group_layout_sampler(&mut descriptor, 3, stage, false);
        assert!(create_wgpu_bind_group_layout(&state, &descriptor).is_none());
    }
}

mod create_wgpu_bind_group_layout_descriptor {
    use super::*;

    #[test]
    fn starts_empty() {
        assert!(
            create_wgpu_bind_group_layout_descriptor()
                .entries
                .is_empty()
        );
    }
}

mod create_wgpu_buffer {
    use super::*;

    #[test]
    fn creates_writable_buffers_of_the_requested_uses() {
        let state = create_wgpu_render_state_for_test(None);
        let usage = usage("VERTEX") | usage("INDEX");
        let buffer = create_wgpu_buffer(&state, 64, usage).unwrap();
        assert_eq!(buffer.size(), 64);
        assert_eq!(
            buffer.usage(),
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::INDEX
        );
    }

    #[test]
    fn refuses_an_empty_or_unknown_use_and_an_unaligned_or_empty_size() {
        let state = create_wgpu_render_state_for_test(None);
        assert!(create_wgpu_buffer(&state, 16, 0).is_none());
        assert!(create_wgpu_buffer(&state, 16, 16).is_none());
        assert!(create_wgpu_buffer(&state, 6, 1).is_none());
        assert!(create_wgpu_buffer(&state, 0, 1).is_none());
        assert!(create_wgpu_buffer(&state, u64::MAX - 3, 1).is_none());
    }
}

mod create_wgpu_custom_draw_recorder {
    use super::*;

    #[test]
    fn starts_with_nothing_bound_so_nothing_draws() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, _| {
            assert!(!draw_wgpu_custom_draw_recorder(recorder, 3, 1, 0, 0));
        });
    }
}

mod create_wgpu_custom_draw_recorder_render_pipeline {
    use super::*;

    #[test]
    fn builds_for_the_recorder_target_and_refuses_a_foreign_layout() {
        let mut state = create_wgpu_render_state_for_test(None);
        let other = create_wgpu_render_state_for_test(None);
        let foreign = quad_descriptor(&state, &uniform_layout(&other, false));
        with_recorder(&mut state, |recorder, state| {
            let descriptor = quad_descriptor(state, &uniform_layout(state, false));
            assert!(
                create_wgpu_custom_draw_recorder_render_pipeline(recorder, &descriptor).is_some()
            );
            assert!(create_wgpu_custom_draw_recorder_render_pipeline(recorder, &foreign).is_none());
        });
    }
}

mod create_wgpu_custom_draw_render_pipeline {
    use super::*;

    #[test]
    fn builds_a_pipeline_for_the_draw_target_and_refuses_bad_entry_points() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let descriptor = quad_descriptor(&state, &layout);
        let mut broken = descriptor.clone();
        broken.fragment_entry = "missing".to_owned();
        let clean = with_draw(&mut state, |draw| {
            assert!(create_wgpu_custom_draw_render_pipeline(draw, &descriptor).is_some());
            assert!(create_wgpu_custom_draw_render_pipeline(draw, &broken).is_none());
        });
        assert!(clean);
    }

    #[test]
    fn refuses_a_layout_from_another_device() {
        let mut state = create_wgpu_render_state_for_test(None);
        let other = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&other, false);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        append_wgpu_render_pipeline_bind_group_layout(&mut descriptor, &layout);
        with_draw(&mut state, |draw| {
            assert!(create_wgpu_custom_draw_render_pipeline(draw, &descriptor).is_none());
        });
    }
}

mod create_wgpu_custom_render_target {
    use super::*;

    fn attachment(
        state: &WgpuRenderState,
        format: wgpu::TextureFormat,
        width: u32,
        samples: u32,
    ) -> wgpu::Texture {
        return create_wgpu_attachment_texture(state, width, 4, format, samples).unwrap();
    }

    #[test]
    fn describes_matching_attachments() {
        let state = create_wgpu_render_state_for_test(None);
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        let depth = wgpu::TextureFormat::Depth24PlusStencil8;
        let single = create_wgpu_custom_render_target(
            &state,
            &attachment(&state, rgba, 8, 1),
            &attachment(&state, depth, 8, 1),
            None,
        )
        .unwrap();
        assert!(single.resolve_view.is_none());
        assert_eq!(
            single.target,
            WgpuCustomDrawTarget {
                caller_owned: true,
                color_format: rgba,
                depth_stencil_format: depth,
                height: 4,
                sample_count: 1,
                stencil_reference: 0,
                width: 8,
            }
        );
        let resolve = attachment(&state, rgba, 8, 1);
        let multisampled = create_wgpu_custom_render_target(
            &state,
            &attachment(&state, rgba, 8, 4),
            &attachment(&state, depth, 8, 4),
            Some(&resolve),
        )
        .unwrap();
        assert!(multisampled.resolve_view.is_some());
        assert_eq!(multisampled.target.sample_count, 4);
    }

    #[test]
    fn refuses_mismatched_attachments() {
        let state = create_wgpu_render_state_for_test(None);
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        let bgra = wgpu::TextureFormat::Bgra8Unorm;
        let depth = wgpu::TextureFormat::Depth24PlusStencil8;
        let color = attachment(&state, rgba, 8, 1);
        let color4 = attachment(&state, rgba, 8, 4);
        let depth1 = attachment(&state, depth, 8, 1);
        let depth4 = attachment(&state, depth, 8, 4);
        let target =
            |color: &wgpu::Texture, depth: &wgpu::Texture, resolve: Option<&wgpu::Texture>| {
                return create_wgpu_custom_render_target(&state, color, depth, resolve).is_none();
            };
        // Sample counts differ, an extent differs, or color and depth-stencil swap roles.
        assert!(target(&color, &depth4, None));
        assert!(target(&color, &attachment(&state, depth, 16, 1), None));
        assert!(target(&depth1, &color, None));
        assert!(target(&color, &attachment(&state, rgba, 8, 1), None));
        // Multisampled color needs a single-sample resolve of its format; single-sample takes none.
        assert!(target(&color4, &depth4, None));
        assert!(target(
            &color4,
            &depth4,
            Some(&attachment(&state, bgra, 8, 1))
        ));
        assert!(target(&color4, &depth4, Some(&color4)));
        assert!(target(
            &color,
            &depth1,
            Some(&attachment(&state, rgba, 8, 1))
        ));
        // A volume texture is not a 2D render attachment.
        let descriptor = WgpuCustomTextureDescriptor {
            depth_or_array_layers: 2,
            dimension: wgpu::TextureViewDimension::D3,
            format: Some(rgba),
            height: 4,
            mip_level_count: 1,
            width: 8,
        };
        let volume = create_wgpu_texture(&state, &descriptor).unwrap();
        assert!(target(&volume, &depth1, None));
    }
}

mod create_wgpu_custom_render_target_recorder {
    use super::*;

    #[test]
    fn records_for_the_target_and_refuses_another_device() {
        let mut state = create_wgpu_render_state_for_test(None);
        let other = create_wgpu_render_state_for_test(None);
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        let depth = wgpu::TextureFormat::Depth24PlusStencil8;
        let color = create_wgpu_attachment_texture(&state, 8, 4, rgba, 1).unwrap();
        let stencil = create_wgpu_attachment_texture(&state, 8, 4, depth, 1).unwrap();
        let target = create_wgpu_custom_render_target(&state, &color, &stencil, None).unwrap();
        let mut recorder = create_wgpu_custom_render_target_recorder(&state, &target).unwrap();
        assert!(create_wgpu_custom_render_target_recorder(&other, &target).is_none());
        // The recorder matches the caller draw it is encoded into, and no Flight pass.
        let mut draw = begin_wgpu_custom_render_target_draw(&mut state, &target, None).unwrap();
        assert!(encode_wgpu_custom_draw_recorder(&mut draw, &mut recorder));
        assert!(end_wgpu_custom_render_target_draw(draw));
        assert!(with_draw(&mut state, |draw| {
            assert!(!encode_wgpu_custom_draw_recorder(draw, &mut recorder));
        }));
    }
}

mod create_wgpu_render_pipeline_descriptor {
    use super::*;

    #[test]
    fn starts_from_an_unblended_untested_triangle_list() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert_eq!(descriptor.topology, wgpu::PrimitiveTopology::TriangleList);
        assert_eq!(descriptor.cull_mode, None);
        assert_eq!(descriptor.front_face, wgpu::FrontFace::Ccw);
        assert_eq!(descriptor.depth_compare, wgpu::CompareFunction::Always);
        assert!(!descriptor.depth_write);
        assert_eq!(descriptor.blend, None);
        assert_eq!(
            (
                descriptor.vertex_entry.as_str(),
                descriptor.fragment_entry.as_str()
            ),
            ("vs", "fs")
        );
    }
}

mod create_wgpu_sampler {
    use super::*;

    #[test]
    fn creates_a_sampler_on_the_state_device() {
        let state = create_wgpu_render_state_for_test(None);
        let mut descriptor = create_wgpu_sampler_descriptor(
            wgpu::FilterMode::Nearest,
            wgpu::AddressMode::MirrorRepeat,
        );
        assert!(create_wgpu_sampler(&state, &descriptor).is_some());
        let linear = wgpu::FilterMode::Linear;
        assert!(set_wgpu_sampler_descriptor_filters(
            &mut descriptor,
            linear,
            linear,
            wgpu::MipmapFilterMode::Linear
        ));
        assert!(set_wgpu_sampler_descriptor_max_anisotropy(
            &mut descriptor,
            16
        ));
        assert!(create_wgpu_sampler(&state, &descriptor).is_some());
    }

    #[test]
    fn refuses_anisotropy_without_every_filter_linear() {
        let state = create_wgpu_render_state_for_test(None);
        let mut descriptor =
            create_wgpu_sampler_descriptor(wgpu::FilterMode::Linear, wgpu::AddressMode::Repeat);
        assert!(set_wgpu_sampler_descriptor_max_anisotropy(
            &mut descriptor,
            4
        ));
        assert!(set_wgpu_sampler_descriptor_filters(
            &mut descriptor,
            wgpu::FilterMode::Linear,
            wgpu::FilterMode::Linear,
            wgpu::MipmapFilterMode::Nearest
        ));
        assert!(create_wgpu_sampler(&state, &descriptor).is_none());
    }
}

mod create_wgpu_sampler_descriptor {
    use super::*;

    #[test]
    fn filters_every_stage_and_addresses_every_axis_alike() {
        let descriptor =
            create_wgpu_sampler_descriptor(wgpu::FilterMode::Linear, wgpu::AddressMode::Repeat);
        assert_eq!(
            descriptor,
            WgpuCustomSamplerDescriptor {
                address_mode_u: wgpu::AddressMode::Repeat,
                address_mode_v: wgpu::AddressMode::Repeat,
                address_mode_w: wgpu::AddressMode::Repeat,
                lod_max_clamp: 32.0,
                lod_min_clamp: 0.0,
                mag_filter: wgpu::FilterMode::Linear,
                max_anisotropy: 1,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
            }
        );
    }
}

mod create_wgpu_shader_module {
    use super::*;

    #[test]
    fn compiles_wgsl_and_reports_an_error_as_none() {
        let state = create_wgpu_render_state_for_test(None);
        assert!(create_wgpu_shader_module(&state, QUAD_WGSL).is_some());
        assert!(create_wgpu_shader_module(&state, "fn broken(").is_none());
    }
}

mod create_wgpu_texture_view {
    use super::*;

    fn texture(state: &WgpuRenderState, layers: u32, levels: u32) -> wgpu::Texture {
        let native = get_wgpu_render_state_native_device(state);
        return native.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 4,
                height: 4,
                depth_or_array_layers: layers,
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
    }

    #[test]
    fn views_a_level_and_layer_range_of_a_compatible_dimension() {
        let state = create_wgpu_render_state_for_test(None);
        let cube = texture(&state, 6, 3);
        let d2 = wgpu::TextureViewDimension::D2;
        assert!(
            create_wgpu_texture_view(&state, &cube, wgpu::TextureViewDimension::Cube, 0, 0, 0, 0)
                .is_some()
        );
        assert!(create_wgpu_texture_view(&state, &cube, d2, 2, 1, 5, 1).is_some());
        assert!(create_wgpu_texture_view(&state, &cube, d2, 0, 0, 0, 0).is_none());
        assert!(create_wgpu_texture_view(&state, &cube, d2, 3, 1, 0, 1).is_none());
        assert!(create_wgpu_texture_view(&state, &cube, d2, 0, 1, 6, 1).is_none());
        assert!(
            create_wgpu_texture_view(&state, &cube, wgpu::TextureViewDimension::D3, 0, 0, 0, 0)
                .is_none()
        );
        assert!(
            create_wgpu_texture_view(&state, &cube, wgpu::TextureViewDimension::D1, 0, 0, 0, 1)
                .is_none()
        );
    }
}

mod draw_wgpu_custom {
    use super::*;

    #[test]
    fn draws_only_once_the_pipeline_group_and_vertex_buffers_cover_it() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 48, usage("VERTEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        let clean = with_draw(&mut state, |draw| {
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            assert!(!draw_wgpu_custom(draw, 6, 1, 0, 0));
            assert!(set_wgpu_custom_draw_pipeline(draw, &pipeline));
            assert!(!draw_wgpu_custom(draw, 6, 1, 0, 0));
            assert!(set_wgpu_custom_draw_bind_group(draw, 0, &group, &[]));
            assert!(!draw_wgpu_custom(draw, 6, 1, 0, 0));
            assert!(set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            // Six vertices of 8 bytes fit 48; a seventh does not.
            assert!(!draw_wgpu_custom(draw, 7, 1, 0, 0));
            assert!(!draw_wgpu_custom(draw, 1, 1, u32::MAX, 0));
            assert!(draw_wgpu_custom(draw, 6, 1, 0, 0));
        });
        assert!(clean);
    }

    #[test]
    fn needs_the_validated_state_again_after_the_raw_pass_is_lent() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 48, usage("VERTEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        with_draw(&mut state, |draw| {
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            set_wgpu_custom_draw_pipeline(draw, &pipeline);
            set_wgpu_custom_draw_bind_group(draw, 0, &group, &[]);
            set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 0);
            // SAFETY: the encoder is only borrowed and left in place.
            let _ = unsafe { get_wgpu_custom_draw_pass(draw) };
            assert!(!draw_wgpu_custom(draw, 6, 1, 0, 0));
        });
    }
}

mod draw_wgpu_custom_batch {
    use super::*;

    #[test]
    fn records_every_range_at_its_offsets_on_the_open_draw() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, true);
        let uniform = create_wgpu_buffer(&state, 768, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 48, usage("VERTEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        assert!(with_draw(&mut state, |draw| {
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            assert!(set_wgpu_custom_draw_pipeline(draw, &pipeline));
            assert!(set_wgpu_custom_draw_bind_group(draw, 0, &group, &[0]));
            assert!(set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert!(draw_wgpu_custom_batch(
                draw,
                &draw_ranges(&[6, 3, 6]),
                &[0, 256, 512]
            ));
            assert!(draw_wgpu_custom_batch(draw, &draw_ranges(&[6, 6]), &[]));
            assert!(draw_wgpu_custom_batch(draw, &[], &[]));
            assert!(!draw_wgpu_custom_batch(
                draw,
                &draw_ranges(&[6, 7]),
                &[0, 256]
            ));
        }));
    }
}

mod draw_wgpu_custom_draw_recorder {
    use super::*;

    #[test]
    fn records_a_draw_the_bound_buffers_cover() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, state| {
            bind_recorder_quad(recorder, state);
            assert!(!draw_wgpu_custom_draw_recorder(recorder, 7, 1, 0, 0));
            assert!(draw_wgpu_custom_draw_recorder(recorder, 6, 1, 0, 0));
        });
    }
}

mod draw_wgpu_custom_draw_recorder_batch {
    use super::*;

    #[test]
    fn refuses_the_whole_batch_for_any_refused_range_or_offset() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, state| {
            // Without a pipeline nothing draws, though an empty batch still passes.
            assert!(!draw_wgpu_custom_draw_recorder_batch(
                recorder,
                &draw_ranges(&[3]),
                &[]
            ));
            assert!(draw_wgpu_custom_draw_recorder_batch(recorder, &[], &[]));
            bind_recorder_dynamic_quad(recorder, state);
            let ranges = draw_ranges(&[6, 3]);
            assert!(draw_wgpu_custom_draw_recorder_batch(
                recorder,
                &ranges,
                &[0, 512]
            ));
            assert!(draw_wgpu_custom_draw_recorder_batch(recorder, &ranges, &[]));
            // Seven vertices overrun the 48-byte buffer; offsets are one per range here.
            assert!(!draw_wgpu_custom_draw_recorder_batch(
                recorder,
                &draw_ranges(&[6, 7]),
                &[0, 0]
            ));
            assert!(!draw_wgpu_custom_draw_recorder_batch(
                recorder,
                &ranges,
                &[0]
            ));
            assert!(!draw_wgpu_custom_draw_recorder_batch(
                recorder,
                &ranges,
                &[0, 4]
            ));
            assert!(!draw_wgpu_custom_draw_recorder_batch(
                recorder,
                &ranges,
                &[0, 768]
            ));
            let overflow = [WgpuCustomDrawRange {
                vertex_count: 2,
                instance_count: 1,
                first_vertex: u32::MAX,
                first_instance: 0,
            }];
            assert!(!draw_wgpu_custom_draw_recorder_batch(
                recorder,
                &overflow,
                &[]
            ));
        });
    }
}

mod draw_wgpu_custom_draw_recorder_indexed {
    use super::*;

    #[test]
    fn needs_an_index_buffer_that_holds_every_index_read() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, state| {
            bind_recorder_quad(recorder, state);
            let indices = create_wgpu_buffer(state, 12, usage("INDEX")).unwrap();
            assert!(!draw_wgpu_custom_draw_recorder_indexed(
                recorder, 6, 1, 0, 0, 0
            ));
            let uint32 = wgpu::IndexFormat::Uint32;
            assert!(set_wgpu_custom_draw_recorder_index_buffer(
                recorder, &indices, uint32, 0
            ));
            assert!(!draw_wgpu_custom_draw_recorder_indexed(
                recorder, 4, 1, 0, 0, 0
            ));
            assert!(draw_wgpu_custom_draw_recorder_indexed(
                recorder, 3, 1, 0, 0, 0
            ));
        });
    }
}

mod draw_wgpu_custom_draw_recorder_indexed_batch {
    use super::*;

    #[test]
    fn checks_each_index_range_against_the_bound_index_buffer() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, state| {
            bind_recorder_dynamic_quad(recorder, state);
            let ranges = indexed_ranges(&[3, 3]);
            assert!(!draw_wgpu_custom_draw_recorder_indexed_batch(
                recorder,
                &ranges,
                &[]
            ));
            let indices = create_wgpu_buffer(state, 12, usage("INDEX")).unwrap();
            let uint32 = wgpu::IndexFormat::Uint32;
            assert!(set_wgpu_custom_draw_recorder_index_buffer(
                recorder, &indices, uint32, 0
            ));
            assert!(draw_wgpu_custom_draw_recorder_indexed_batch(
                recorder,
                &ranges,
                &[0, 256]
            ));
            // Negative base vertices pass through: index contents are not known here.
            let mut based = indexed_ranges(&[3]);
            based[0].base_vertex = -2;
            assert!(draw_wgpu_custom_draw_recorder_indexed_batch(
                recorder,
                &based,
                &[]
            ));
            let over = indexed_ranges(&[3, 4]);
            assert!(!draw_wgpu_custom_draw_recorder_indexed_batch(
                recorder,
                &over,
                &[0, 256]
            ));
            assert!(!draw_wgpu_custom_draw_recorder_indexed_batch(
                recorder,
                &ranges,
                &[0, 1]
            ));
        });
    }
}

mod draw_wgpu_custom_draw_recorder_triangles {
    use super::*;

    #[test]
    fn records_a_triangle_draw_that_replaces_the_bound_pipeline() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, state| {
            bind_recorder_quad(recorder, state);
            assert!(!draw_wgpu_custom_draw_recorder_triangles(
                recorder,
                TRIANGLE_WGSL,
                0
            ));
            assert!(draw_wgpu_custom_draw_recorder_triangles(
                recorder,
                TRIANGLE_WGSL,
                6
            ));
            assert!(!draw_wgpu_custom_draw_recorder(recorder, 6, 1, 0, 0));
        });
    }
}

mod draw_wgpu_custom_indexed {
    use super::*;

    #[test]
    fn needs_an_index_buffer_that_holds_every_index_read() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 32, usage("VERTEX")).unwrap();
        let indices = create_wgpu_buffer(&state, 12, usage("INDEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        let clean = with_draw(&mut state, |draw| {
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            set_wgpu_custom_draw_pipeline(draw, &pipeline);
            set_wgpu_custom_draw_bind_group(draw, 0, &group, &[]);
            set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 0);
            assert!(!draw_wgpu_custom_indexed(draw, 6, 1, 0, 0, 0));
            assert!(!set_wgpu_custom_draw_index_buffer(
                draw,
                &vertices,
                wgpu::IndexFormat::Uint16,
                0
            ));
            assert!(!set_wgpu_custom_draw_index_buffer(
                draw,
                &indices,
                wgpu::IndexFormat::Uint32,
                2
            ));
            let uint16 = wgpu::IndexFormat::Uint16;
            assert!(!set_wgpu_custom_draw_index_buffer(
                draw, &indices, uint16, 12
            ));
            assert!(set_wgpu_custom_draw_index_buffer(draw, &indices, uint16, 0));
            assert!(!draw_wgpu_custom_indexed(draw, 7, 1, 0, 0, 0));
            assert!(draw_wgpu_custom_indexed(draw, 6, 1, 0, 0, 0));
        });
        assert!(clean);
    }
}

mod draw_wgpu_custom_indexed_batch {
    use super::*;

    #[test]
    fn records_every_indexed_range_on_the_open_draw() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 48, usage("VERTEX")).unwrap();
        let indices = create_wgpu_buffer(&state, 12, usage("INDEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        assert!(with_draw(&mut state, |draw| {
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            assert!(set_wgpu_custom_draw_pipeline(draw, &pipeline));
            assert!(set_wgpu_custom_draw_bind_group(draw, 0, &group, &[]));
            assert!(set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            let uint32 = wgpu::IndexFormat::Uint32;
            assert!(set_wgpu_custom_draw_index_buffer(draw, &indices, uint32, 0));
            assert!(draw_wgpu_custom_indexed_batch(
                draw,
                &indexed_ranges(&[3, 2]),
                &[]
            ));
            assert!(!draw_wgpu_custom_indexed_batch(
                draw,
                &indexed_ranges(&[3, 4]),
                &[]
            ));
            // This group has no dynamic bindings, so any offset is one too many.
            assert!(!draw_wgpu_custom_indexed_batch(
                draw,
                &indexed_ranges(&[3]),
                &[0]
            ));
        }));
    }
}

mod draw_wgpu_custom_triangles {
    use super::*;

    #[test]
    fn draws_a_multiple_of_three_vertices_and_replaces_the_bound_pipeline() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 48, usage("VERTEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        let clean = with_draw(&mut state, |draw| {
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            set_wgpu_custom_draw_pipeline(draw, &pipeline);
            set_wgpu_custom_draw_bind_group(draw, 0, &group, &[]);
            set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 0);
            assert!(!draw_wgpu_custom_triangles(draw, TRIANGLE_WGSL, 4));
            assert!(!draw_wgpu_custom_triangles(draw, "fn broken(", 3));
            assert!(draw_wgpu_custom_triangles(draw, TRIANGLE_WGSL, 3));
            assert!(!draw_wgpu_custom(draw, 6, 1, 0, 0));
        });
        assert!(clean);
    }
}

mod encode_wgpu_custom_draw_recorder {
    use super::*;

    #[test]
    fn replays_a_detached_recording_into_a_draw_on_the_same_target() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 48, usage("VERTEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        let clean = with_draw(&mut state, |draw| {
            let mut recorder = create_wgpu_custom_draw_recorder(draw);
            let pipeline =
                create_wgpu_custom_draw_recorder_render_pipeline(&recorder, &descriptor).unwrap();
            assert!(set_wgpu_custom_draw_recorder_pipeline(
                &mut recorder,
                &pipeline
            ));
            assert!(set_wgpu_custom_draw_recorder_bind_group(
                &mut recorder,
                0,
                &group,
                &[]
            ));
            assert!(set_wgpu_custom_draw_recorder_vertex_buffer(
                &mut recorder,
                0,
                &vertices,
                0
            ));
            assert!(draw_wgpu_custom_draw_recorder(&mut recorder, 6, 1, 0, 0));
            assert!(encode_wgpu_custom_draw_recorder(draw, &mut recorder));
        });
        assert!(clean);
    }

    #[test]
    fn refuses_a_recording_made_for_another_target() {
        let mut state = create_wgpu_render_state_for_test(None);
        let mut recorder = None;
        with_draw(&mut state, |draw| {
            recorder = Some(create_wgpu_custom_draw_recorder(draw))
        });
        let mut recorder = recorder.unwrap();
        let target =
            create_wgpu_texture_render_target(&state, 8.0, 8.0, Some(state.format), None, None);
        let target = WgpuRenderTarget::Texture(Arc::new(RwLock::new(target)));
        let pass = begin_wgpu_render_pass(&mut state, &target, None);
        let mut draw = begin_wgpu_custom_draw(pass.state).unwrap();
        assert!(!encode_wgpu_custom_draw_recorder(&mut draw, &mut recorder));
        end_wgpu_custom_draw(draw);
        end_wgpu_render_pass(pass);
    }
}

mod get_wgpu_custom_draw_recorder {
    use super::*;

    #[test]
    fn keeps_one_recorder_for_the_life_of_the_draw() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_draw(&mut state, |draw| {
            let target = get_wgpu_custom_draw_target(draw);
            assert!(!draw_wgpu_custom_draw_recorder(
                get_wgpu_custom_draw_recorder(draw),
                3,
                1,
                0,
                0
            ));
            assert!(set_wgpu_custom_draw_recorder_scissor_rect(
                get_wgpu_custom_draw_recorder(draw),
                0,
                0,
                target.width,
                target.height,
            ));
        });
    }
}

mod read_wgpu_texture {
    use super::*;

    #[test]
    fn refuses_regions_formats_and_buffers_it_cannot_read() {
        let state = create_wgpu_render_state_for_test(None);
        let d2 = wgpu::TextureViewDimension::D2;
        let texture =
            descriptor_texture(&state, d2, 1, 1, Some(wgpu::TextureFormat::Rgba8Unorm)).unwrap();
        let mut out = vec![7u8; 64];
        assert!(!read_wgpu_texture(
            &state, &texture, 0, 6, 0, 0, 4, 4, 1, &mut out
        ));
        assert!(!read_wgpu_texture(
            &state, &texture, 1, 0, 0, 0, 1, 1, 1, &mut out
        ));
        assert!(!read_wgpu_texture(
            &state,
            &texture,
            0,
            0,
            0,
            0,
            4,
            4,
            1,
            &mut out[..63]
        ));
        assert!(!read_wgpu_texture(
            &state, &texture, 0, 0, 0, 0, 0, 4, 1, &mut out
        ));
        let depth = create_wgpu_attachment_texture(
            &state,
            8,
            8,
            wgpu::TextureFormat::Depth24PlusStencil8,
            1,
        )
        .unwrap();
        assert!(!read_wgpu_texture(
            &state, &depth, 0, 0, 0, 0, 4, 4, 1, &mut out
        ));
        let multisampled =
            create_wgpu_attachment_texture(&state, 8, 8, wgpu::TextureFormat::Rgba8Unorm, 4)
                .unwrap();
        assert!(!read_wgpu_texture(
            &state,
            &multisampled,
            0,
            0,
            0,
            0,
            4,
            4,
            1,
            &mut out
        ));
        assert_eq!(out, vec![7u8; 64]);
    }
}

mod set_wgpu_custom_draw_bind_group {
    use super::*;

    #[test]
    fn checks_dynamic_offsets_against_their_alignment_and_buffer() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, true);
        let uniform = create_wgpu_buffer(&state, 512, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let other = create_wgpu_render_state_for_test(None);
        let foreign_layout = uniform_layout(&other, true);
        let foreign_buffer = create_wgpu_buffer(&other, 512, usage("UNIFORM")).unwrap();
        let foreign = uniform_group(&other, &foreign_layout, &foreign_buffer);
        with_draw(&mut state, |draw| {
            assert!(!set_wgpu_custom_draw_bind_group(draw, 0, &group, &[]));
            assert!(!set_wgpu_custom_draw_bind_group(draw, 0, &group, &[4]));
            assert!(!set_wgpu_custom_draw_bind_group(draw, 0, &group, &[512]));
            assert!(!set_wgpu_custom_draw_bind_group(draw, 0, &foreign, &[0]));
            assert!(!set_wgpu_custom_draw_bind_group(
                draw,
                u32::MAX,
                &group,
                &[0]
            ));
            assert!(set_wgpu_custom_draw_bind_group(draw, 0, &group, &[256]));
        });
    }
}

mod set_wgpu_custom_draw_blend_constant {
    use super::*;

    #[test]
    fn refuses_a_non_finite_channel() {
        let mut state = create_wgpu_render_state_for_test(None);
        let clean = with_draw(&mut state, |draw| {
            assert!(set_wgpu_custom_draw_blend_constant(
                draw, 0.25, 0.5, 0.75, 1.0
            ));
            assert!(!set_wgpu_custom_draw_blend_constant(
                draw,
                f64::NAN,
                0.0,
                0.0,
                1.0
            ));
            assert!(!set_wgpu_custom_draw_blend_constant(
                draw,
                0.0,
                0.0,
                f64::INFINITY,
                1.0
            ));
        });
        assert!(clean);
    }
}

mod set_wgpu_custom_draw_immediates {
    use super::*;

    #[test]
    fn refuses_writes_without_a_range() {
        let mut state = create_wgpu_render_state_for_test(None);
        let descriptor = quad_descriptor(&state, &uniform_layout(&state, false));
        assert!(with_draw(&mut state, |draw| {
            assert!(!set_wgpu_custom_draw_immediates(draw, 0, &[0; 4]));
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            assert!(set_wgpu_custom_draw_pipeline(draw, &pipeline));
            assert!(!set_wgpu_custom_draw_immediates(draw, 0, &[0; 4]));
        }));
    }
}

mod set_wgpu_custom_draw_index_buffer {
    use super::*;

    #[test]
    fn needs_an_aligned_offset_before_the_end_of_an_index_buffer() {
        let mut state = create_wgpu_render_state_for_test(None);
        let indices = create_wgpu_buffer(&state, 12, usage("INDEX")).unwrap();
        with_draw(&mut state, |draw| {
            let uint32 = wgpu::IndexFormat::Uint32;
            assert!(!set_wgpu_custom_draw_index_buffer(
                draw, &indices, uint32, 2
            ));
            assert!(!set_wgpu_custom_draw_index_buffer(
                draw, &indices, uint32, 12
            ));
            assert!(set_wgpu_custom_draw_index_buffer(draw, &indices, uint32, 4));
        });
    }
}

mod set_wgpu_custom_draw_pipeline {
    use super::*;

    #[test]
    fn refuses_a_pipeline_built_for_another_clip_state() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let descriptor = quad_descriptor(&state, &layout);
        let mut unclipped = None;
        with_draw(&mut state, |draw| {
            unclipped = create_wgpu_custom_draw_render_pipeline(draw, &descriptor);
            assert!(set_wgpu_custom_draw_pipeline(
                draw,
                unclipped.as_ref().unwrap()
            ));
        });
        let target = texture_target(&state);
        let pass = begin_wgpu_render_pass(&mut state, &target, None);
        get_wgpu_render_state_runtime_mut(pass.state).current_mask_depth = 1;
        let mut draw = begin_wgpu_custom_draw(pass.state).unwrap();
        assert!(!set_wgpu_custom_draw_pipeline(
            &mut draw,
            unclipped.as_ref().unwrap()
        ));
        end_wgpu_custom_draw(draw);
        get_wgpu_render_state_runtime_mut(pass.state).current_mask_depth = 0;
        end_wgpu_render_pass(pass);
    }
}

mod set_wgpu_custom_draw_recorder_bind_group {
    use super::*;

    #[test]
    fn refuses_a_group_without_its_dynamic_offsets() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, state| {
            let layout = uniform_layout(state, true);
            let buffer = create_wgpu_buffer(state, 512, usage("UNIFORM")).unwrap();
            let group = uniform_group(state, &layout, &buffer);
            assert!(!set_wgpu_custom_draw_recorder_bind_group(
                recorder,
                0,
                &group,
                &[]
            ));
            assert!(set_wgpu_custom_draw_recorder_bind_group(
                recorder,
                0,
                &group,
                &[0]
            ));
        });
    }
}

mod set_wgpu_custom_draw_recorder_blend_constant {
    use super::*;

    #[test]
    fn refuses_a_non_finite_channel() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, _| {
            assert!(set_wgpu_custom_draw_recorder_blend_constant(
                recorder, 0.0, 0.5, 1.0, 1.0
            ));
            assert!(!set_wgpu_custom_draw_recorder_blend_constant(
                recorder,
                0.0,
                0.0,
                0.0,
                f64::NEG_INFINITY
            ));
        });
    }
}

mod set_wgpu_custom_draw_recorder_immediates {
    use super::*;

    #[test]
    fn validates_and_encodes_multiple_writes() {
        let mut options = wgpu::InstanceDescriptor::new_without_display_handle();
        options.backends = wgpu::Backends::NOOP;
        options.backend_options.noop.enable = true;
        let instance = wgpu::Instance::new(options);
        let adapter = block_on(instance.request_adapter(&test_default())).unwrap();
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wgpu::Features::IMMEDIATES,
            required_limits: wgpu::Limits {
                max_immediate_size: 16,
                ..test_default()
            },
            ..test_default()
        }))
        .unwrap();
        let native = create_wgpu_native_device(device, queue, test_host_spawn());
        let mut state = create_wgpu_render_state(&create_test_wgpu_device(native), None);
        assert_eq!(explain_wgpu_immediate_data(&state, 20), "limit-exceeded");
        let wgsl = TRIANGLE_WGSL.replace("return vec4f(1.0);", "return color;");
        let module =
            create_wgpu_shader_module(&state, &format!("var<immediate> color: vec4f;\n{wgsl}"))
                .unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs_main", "fs_main");
        assert!(set_wgpu_render_pipeline_immediate_size(&mut descriptor, 16));
        assert!(with_draw(&mut state, |draw| {
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            let mut recorder = create_wgpu_custom_draw_recorder(draw);
            assert!(set_wgpu_custom_draw_recorder_pipeline(
                &mut recorder,
                &pipeline
            ));
            for (offset, bytes) in [(0, 0), (0, 3), (1, 4), (16, 4), (u32::MAX - 3, 4)] {
                assert!(!set_wgpu_custom_draw_recorder_immediates(
                    &mut recorder,
                    offset,
                    &[0; 4][..bytes]
                ));
            }
            for offset in [0, 12] {
                assert!(set_wgpu_custom_draw_recorder_immediates(
                    &mut recorder,
                    offset,
                    &1f32.to_ne_bytes()
                ));
                assert!(draw_wgpu_custom_draw_recorder(&mut recorder, 3, 1, 0, 0));
            }
            assert!(encode_wgpu_custom_draw_recorder(draw, &mut recorder));
        }));
    }
}

mod set_wgpu_custom_draw_recorder_index_buffer {
    use super::*;

    #[test]
    fn refuses_a_buffer_without_index_use() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, state| {
            let vertices = create_wgpu_buffer(state, 12, usage("VERTEX")).unwrap();
            let uint16 = wgpu::IndexFormat::Uint16;
            assert!(!set_wgpu_custom_draw_recorder_index_buffer(
                recorder, &vertices, uint16, 0
            ));
        });
    }
}

mod set_wgpu_custom_draw_recorder_pipeline {
    use super::*;

    #[test]
    fn refuses_a_pipeline_from_another_device() {
        let mut state = create_wgpu_render_state_for_test(None);
        let mut other = create_wgpu_render_state_for_test(None);
        let mut foreign = None;
        with_recorder(&mut other, |recorder, other| {
            let descriptor = quad_descriptor(other, &uniform_layout(other, false));
            foreign = create_wgpu_custom_draw_recorder_render_pipeline(recorder, &descriptor);
        });
        with_recorder(&mut state, |recorder, _| {
            assert!(!set_wgpu_custom_draw_recorder_pipeline(
                recorder,
                foreign.as_ref().unwrap()
            ));
        });
    }
}

mod set_wgpu_custom_draw_recorder_scissor_rect {
    use super::*;

    #[test]
    fn keeps_the_rectangle_inside_the_target() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, _| {
            assert!(set_wgpu_custom_draw_recorder_scissor_rect(
                recorder, 16, 8, 16, 8
            ));
            assert!(!set_wgpu_custom_draw_recorder_scissor_rect(
                recorder, 16, 8, 17, 8
            ));
        });
    }
}

mod set_wgpu_custom_draw_recorder_stencil_reference {
    use super::*;

    #[test]
    fn records_only_for_a_caller_owned_target() {
        let mut state = create_wgpu_render_state_for_test(None);
        let target = caller_target(&state, wgpu::TextureFormat::Depth24PlusStencil8);
        let mut recorder = create_wgpu_custom_render_target_recorder(&state, &target).unwrap();
        assert!(set_wgpu_custom_draw_recorder_stencil_reference(
            &mut recorder,
            3
        ));
        with_recorder(&mut state, |recorder, _| {
            assert!(!set_wgpu_custom_draw_recorder_stencil_reference(
                recorder, 3
            ));
        });
    }
}

mod set_wgpu_custom_draw_recorder_vertex_buffer {
    use super::*;

    #[test]
    fn refuses_a_slot_past_the_device_limit() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, state| {
            let vertices = create_wgpu_buffer(state, 16, usage("VERTEX")).unwrap();
            assert!(!set_wgpu_custom_draw_recorder_vertex_buffer(
                recorder, 64, &vertices, 0
            ));
            assert!(set_wgpu_custom_draw_recorder_vertex_buffer(
                recorder, 1, &vertices, 0
            ));
        });
    }
}

mod set_wgpu_custom_draw_recorder_viewport {
    use super::*;

    #[test]
    fn refuses_a_negative_origin() {
        let mut state = create_wgpu_render_state_for_test(None);
        with_recorder(&mut state, |recorder, _| {
            assert!(!set_wgpu_custom_draw_recorder_viewport(
                recorder, -1.0, 0.0, 8.0, 8.0, 0.0, 1.0
            ));
            assert!(set_wgpu_custom_draw_recorder_viewport(
                recorder, 0.0, 0.0, 8.0, 8.0, 0.0, 1.0
            ));
        });
    }
}

mod set_wgpu_custom_draw_scissor_rect {
    use super::*;

    #[test]
    fn keeps_the_rectangle_inside_the_target() {
        let mut state = create_wgpu_render_state_for_test(None);
        let clean = with_draw(&mut state, |draw| {
            assert!(set_wgpu_custom_draw_scissor_rect(draw, 0, 0, 32, 16));
            assert!(!set_wgpu_custom_draw_scissor_rect(draw, 1, 0, 32, 16));
            assert!(!set_wgpu_custom_draw_scissor_rect(draw, 0, u32::MAX, 1, 1));
        });
        assert!(clean);
    }
}

mod set_wgpu_custom_draw_stencil_reference {
    use super::*;

    #[test]
    fn sets_the_caller_target_reference_and_refuses_flight_s_clip_reference() {
        let mut state = create_wgpu_render_state_for_test(None);
        let target = caller_target(&state, wgpu::TextureFormat::Depth24PlusStencil8);
        let mut draw = begin_wgpu_custom_render_target_draw(&mut state, &target, None).unwrap();
        assert!(set_wgpu_custom_draw_stencil_reference(&mut draw, 1));
        assert!(end_wgpu_custom_render_target_draw(draw));
        assert!(with_draw(&mut state, |draw| {
            assert!(!set_wgpu_custom_draw_stencil_reference(draw, 1));
        }));
    }
}

mod set_wgpu_custom_draw_vertex_buffer {
    use super::*;

    #[test]
    fn needs_an_aligned_offset_inside_a_vertex_buffer() {
        let mut state = create_wgpu_render_state_for_test(None);
        let vertices = create_wgpu_buffer(&state, 16, usage("VERTEX")).unwrap();
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        with_draw(&mut state, |draw| {
            assert!(!set_wgpu_custom_draw_vertex_buffer(draw, 0, &uniform, 0));
            assert!(!set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 2));
            assert!(!set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 20));
            assert!(!set_wgpu_custom_draw_vertex_buffer(
                draw,
                u32::MAX,
                &vertices,
                0
            ));
            // A binding at the very end would read nothing and cannot be encoded.
            assert!(!set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 16));
            assert!(set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 12));
        });
    }
}

mod set_wgpu_custom_draw_viewport {
    use super::*;

    #[test]
    fn keeps_the_viewport_inside_the_target_and_its_depths_ordered() {
        let mut state = create_wgpu_render_state_for_test(None);
        let clean = with_draw(&mut state, |draw| {
            assert!(set_wgpu_custom_draw_viewport(
                draw, 0.0, 0.0, 32.0, 16.0, 0.0, 1.0
            ));
            assert!(!set_wgpu_custom_draw_viewport(
                draw, 0.0, 0.0, 33.0, 16.0, 0.0, 1.0
            ));
            assert!(!set_wgpu_custom_draw_viewport(
                draw, 0.0, 0.0, 32.0, 16.0, 0.6, 0.5
            ));
            assert!(!set_wgpu_custom_draw_viewport(
                draw, 0.0, 0.0, 0.0, 16.0, 0.0, 1.0
            ));
        });
        assert!(clean);
    }
}

mod set_wgpu_render_pipeline_blend {
    use super::*;

    #[test]
    fn sets_each_preset() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(set_wgpu_render_pipeline_blend(
            &mut descriptor,
            WgpuCustomBlendPreset::StraightAlpha
        ));
        assert_eq!(descriptor.blend, Some(wgpu::BlendState::ALPHA_BLENDING));
        assert!(set_wgpu_render_pipeline_blend(
            &mut descriptor,
            WgpuCustomBlendPreset::PremultipliedAlpha
        ));
        assert_eq!(
            descriptor.blend,
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING)
        );
        assert!(set_wgpu_render_pipeline_blend(
            &mut descriptor,
            WgpuCustomBlendPreset::Replace
        ));
        assert_eq!(descriptor.blend, None);
    }
}

mod set_wgpu_render_pipeline_blend_components {
    use super::*;
    use wgpu::BlendFactor as F;
    use wgpu::BlendOperation as O;

    #[test]
    fn sets_separate_color_and_alpha_components() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(set_wgpu_render_pipeline_blend_components(
            &mut descriptor,
            F::Constant,
            F::OneMinusSrc,
            O::ReverseSubtract,
            F::One,
            F::One,
            O::Max,
        ));
        assert_eq!(
            descriptor.blend,
            Some(wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: F::Constant,
                    dst_factor: F::OneMinusSrc,
                    operation: O::ReverseSubtract,
                },
                alpha: wgpu::BlendComponent {
                    src_factor: F::One,
                    dst_factor: F::One,
                    operation: O::Max,
                },
            })
        );
    }

    #[test]
    fn refuses_factors_on_min_or_max_and_dual_source_factors_without_change() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        set_wgpu_render_pipeline_blend(&mut descriptor, WgpuCustomBlendPreset::StraightAlpha);
        let refused = [
            (F::Src, F::One, O::Min, F::One, F::One, O::Add),
            (F::One, F::One, O::Add, F::One, F::Zero, O::Max),
            (F::Src1, F::Zero, O::Add, F::One, F::Zero, O::Add),
            (
                F::One,
                F::OneMinusSrc1Alpha,
                O::Add,
                F::One,
                F::Zero,
                O::Add,
            ),
        ];
        for (cs, cd, co, a_s, ad, ao) in refused {
            assert!(!set_wgpu_render_pipeline_blend_components(
                &mut descriptor,
                cs,
                cd,
                co,
                a_s,
                ad,
                ao
            ));
        }
        assert_eq!(descriptor.blend, Some(wgpu::BlendState::ALPHA_BLENDING));
    }
}

mod set_wgpu_render_pipeline_color_write_mask {
    use super::*;

    #[test]
    fn refuses_an_unknown_bit_without_a_change() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert_eq!(descriptor.color_write_mask, wgpu::ColorWrites::ALL);
        assert!(!set_wgpu_render_pipeline_color_write_mask(
            &mut descriptor,
            16
        ));
        assert_eq!(descriptor.color_write_mask, wgpu::ColorWrites::ALL);
    }

    #[test]
    fn sets_the_written_channels() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(set_wgpu_render_pipeline_color_write_mask(
            &mut descriptor,
            9
        ));
        assert_eq!(
            descriptor.color_write_mask,
            wgpu::ColorWrites::RED | wgpu::ColorWrites::ALPHA
        );
        assert!(set_wgpu_render_pipeline_color_write_mask(
            &mut descriptor,
            0
        ));
        assert_eq!(descriptor.color_write_mask, wgpu::ColorWrites::empty());
    }
}

mod set_wgpu_render_pipeline_depth {
    use super::*;

    #[test]
    fn sets_the_compare_and_write() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(set_wgpu_render_pipeline_depth(
            &mut descriptor,
            true,
            wgpu::CompareFunction::Less
        ));
        assert_eq!(
            (descriptor.depth_write, descriptor.depth_compare),
            (true, wgpu::CompareFunction::Less)
        );
    }
}

mod set_wgpu_render_pipeline_immediate_size {
    use super::*;

    #[test]
    fn rejects_unaligned_and_unsupported_ranges() {
        let mut state = create_wgpu_render_state_for_test(None);
        let mut descriptor = quad_descriptor(&state, &uniform_layout(&state, false));
        assert_eq!(descriptor.immediate_size, 0);
        assert!(set_wgpu_render_pipeline_immediate_size(&mut descriptor, 8));
        assert!(!set_wgpu_render_pipeline_immediate_size(&mut descriptor, 3));
        assert_eq!(descriptor.immediate_size, 8);
        assert!(with_draw(&mut state, |draw| {
            assert!(create_wgpu_custom_draw_render_pipeline(draw, &descriptor).is_none());
        }));
    }
}

mod set_wgpu_render_pipeline_primitive {
    use super::*;

    #[test]
    fn sets_the_topology_culling_and_front_face() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(set_wgpu_render_pipeline_primitive(
            &mut descriptor,
            wgpu::PrimitiveTopology::LineStrip,
            Some(wgpu::Face::Back),
            wgpu::FrontFace::Cw,
        ));
        assert_eq!(descriptor.topology, wgpu::PrimitiveTopology::LineStrip);
        assert_eq!(descriptor.cull_mode, Some(wgpu::Face::Back));
        assert_eq!(descriptor.front_face, wgpu::FrontFace::Cw);
    }
}

mod write_wgpu_buffer {
    use super::*;

    #[test]
    fn writes_aligned_ranges_inside_the_buffer() {
        let state = create_wgpu_render_state_for_test(None);
        let buffer = create_wgpu_buffer(&state, 16, usage("VERTEX")).unwrap();
        assert!(write_wgpu_buffer(&state, &buffer, 0, &[0; 16]));
        assert!(write_wgpu_buffer(&state, &buffer, 12, &[0; 4]));
        assert!(!write_wgpu_buffer(&state, &buffer, 4, &[0; 16]));
        assert!(!write_wgpu_buffer(&state, &buffer, 2, &[0; 4]));
        assert!(!write_wgpu_buffer(&state, &buffer, 0, &[0; 6]));
        assert!(!write_wgpu_buffer(&state, &buffer, 0, &[]));
    }
}

// A texture created from a descriptor of the given dimension, layers, levels and format.
fn descriptor_texture(
    state: &WgpuRenderState,
    dimension: wgpu::TextureViewDimension,
    layers: u32,
    levels: u32,
    format: Option<wgpu::TextureFormat>,
) -> Option<wgpu::Texture> {
    let mut descriptor = create_wgpu_texture_descriptor(8, 8).unwrap();
    set_wgpu_texture_descriptor_dimension(&mut descriptor, dimension);
    set_wgpu_texture_descriptor_depth_or_array_layers(&mut descriptor, layers);
    set_wgpu_texture_descriptor_mip_level_count(&mut descriptor, levels);
    set_wgpu_texture_descriptor_format(&mut descriptor, format);
    return create_wgpu_texture(state, &descriptor);
}

mod create_wgpu_texture {
    use super::*;

    #[test]
    fn creates_layered_cube_and_volume_textures_with_their_chains() {
        let state = create_wgpu_render_state_for_test(None);
        let rgba = Some(wgpu::TextureFormat::Rgba8Unorm);
        let cube =
            descriptor_texture(&state, wgpu::TextureViewDimension::Cube, 6, 0, rgba).unwrap();
        assert_eq!(cube.depth_or_array_layers(), 6);
        assert_eq!(cube.mip_level_count(), 4);
        assert!(
            cube.usage()
                .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
        );
        let volume =
            descriptor_texture(&state, wgpu::TextureViewDimension::D3, 4, 0, rgba).unwrap();
        assert_eq!(volume.dimension(), wgpu::TextureDimension::D3);
        assert_eq!(volume.mip_level_count(), 4);
        assert!(
            !volume
                .usage()
                .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
        );
        let own = descriptor_texture(&state, wgpu::TextureViewDimension::D2, 1, 1, None).unwrap();
        assert_eq!(own.format(), state.format);
    }

    #[test]
    fn refuses_an_inconsistent_layer_count_or_a_chain_longer_than_the_full_one() {
        let state = create_wgpu_render_state_for_test(None);
        let rgba = Some(wgpu::TextureFormat::Rgba8Unorm);
        let cube = wgpu::TextureViewDimension::Cube;
        assert!(descriptor_texture(&state, cube, 5, 1, rgba).is_none());
        assert!(
            descriptor_texture(&state, wgpu::TextureViewDimension::CubeArray, 9, 1, rgba).is_none()
        );
        assert!(descriptor_texture(&state, wgpu::TextureViewDimension::D2, 2, 1, rgba).is_none());
        assert!(descriptor_texture(&state, cube, 6, 5, rgba).is_none());
        assert!(descriptor_texture(&state, cube, 6, 4, rgba).is_some());
    }
}

mod create_wgpu_texture_descriptor {
    use super::*;

    #[test]
    fn describes_one_level_one_layer_2d_texture_in_the_state_format() {
        let descriptor = create_wgpu_texture_descriptor(8, 4).unwrap();
        assert_eq!(
            descriptor,
            WgpuCustomTextureDescriptor {
                depth_or_array_layers: 1,
                dimension: wgpu::TextureViewDimension::D2,
                format: None,
                height: 4,
                mip_level_count: 1,
                width: 8,
            }
        );
        assert!(create_wgpu_texture_descriptor(0, 4).is_none());
        assert!(create_wgpu_texture_descriptor(8, 0).is_none());
    }
}

mod explain_wgpu_custom_draw_batch {
    use super::*;

    #[test]
    fn names_the_first_refused_range() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, true);
        let uniform = create_wgpu_buffer(&state, 768, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 48, usage("VERTEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        assert!(with_draw(&mut state, |draw| {
            assert_eq!(
                explain_wgpu_custom_draw_batch(draw, &draw_ranges(&[3]), &[]),
                0
            );
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            assert!(set_wgpu_custom_draw_pipeline(draw, &pipeline));
            assert!(set_wgpu_custom_draw_bind_group(draw, 0, &group, &[0]));
            assert!(set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            let ranges = draw_ranges(&[6, 6, 7]);
            assert_eq!(explain_wgpu_custom_draw_batch(draw, &ranges, &[]), 2);
            assert_eq!(
                explain_wgpu_custom_draw_batch(draw, &ranges[..2], &[0, 4]),
                1
            );
            assert_eq!(explain_wgpu_custom_draw_batch(draw, &ranges[..2], &[0]), 0);
            assert_eq!(
                explain_wgpu_custom_draw_batch(draw, &ranges[..2], &[0, 256]),
                -1
            );
            assert_eq!(explain_wgpu_custom_draw_batch(draw, &[], &[]), -1);
        }));
    }
}

mod explain_wgpu_custom_indexed_draw_batch {
    use super::*;

    #[test]
    fn names_the_first_refused_range_and_range_0_without_an_index_buffer() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let uniform = create_wgpu_buffer(&state, 16, usage("UNIFORM")).unwrap();
        let group = uniform_group(&state, &layout, &uniform);
        let vertices = create_wgpu_buffer(&state, 48, usage("VERTEX")).unwrap();
        let indices = create_wgpu_buffer(&state, 12, usage("INDEX")).unwrap();
        let descriptor = quad_descriptor(&state, &layout);
        assert!(with_draw(&mut state, |draw| {
            let pipeline = create_wgpu_custom_draw_render_pipeline(draw, &descriptor).unwrap();
            assert!(set_wgpu_custom_draw_pipeline(draw, &pipeline));
            assert!(set_wgpu_custom_draw_bind_group(draw, 0, &group, &[]));
            assert!(set_wgpu_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            let ranges = indexed_ranges(&[3, 3, 4]);
            assert_eq!(
                explain_wgpu_custom_indexed_draw_batch(draw, &ranges, &[]),
                0
            );
            let uint32 = wgpu::IndexFormat::Uint32;
            assert!(set_wgpu_custom_draw_index_buffer(draw, &indices, uint32, 0));
            assert_eq!(
                explain_wgpu_custom_indexed_draw_batch(draw, &ranges, &[]),
                2
            );
            assert_eq!(
                explain_wgpu_custom_indexed_draw_batch(draw, &ranges[..2], &[]),
                -1
            );
        }));
    }
}

mod explain_wgpu_immediate_data {
    use super::*;

    #[test]
    fn zero_needs_no_feature() {
        let state = create_wgpu_render_state_for_test(None);
        assert_eq!(explain_wgpu_immediate_data(&state, 0), "available");
        assert_eq!(explain_wgpu_immediate_data(&state, 2), "unaligned-size");
        assert_eq!(
            explain_wgpu_immediate_data(&state, 4),
            "feature-unavailable"
        );
    }
}

mod explain_wgpu_sampler_lod_bias {
    use super::*;

    #[test]
    fn explains_that_webgpu_samplers_take_no_bias() {
        assert_eq!(explain_wgpu_sampler_lod_bias(0.0), "available");
        assert_eq!(explain_wgpu_sampler_lod_bias(-0.5), "unsupported");
        assert_eq!(explain_wgpu_sampler_lod_bias(f32::NAN), "invalid");
    }
}

mod explain_wgpu_texture {
    use super::*;

    fn explain(
        state: &WgpuRenderState,
        width: u32,
        dimension: wgpu::TextureViewDimension,
        layers: u32,
        levels: u32,
        format: wgpu::TextureFormat,
    ) -> WgpuCustomTextureExplanation {
        let descriptor = WgpuCustomTextureDescriptor {
            depth_or_array_layers: layers,
            dimension,
            format: Some(format),
            height: width,
            mip_level_count: levels,
            width,
        };
        return explain_wgpu_texture(state, &descriptor);
    }

    fn status(explanation: WgpuCustomTextureExplanation) -> WgpuCustomTextureStatus {
        return explanation.status;
    }

    #[test]
    fn names_the_first_rule_a_descriptor_breaks() {
        let state = state_with_compression(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let d2 = wgpu::TextureViewDimension::D2;
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        let bc1 = wgpu::TextureFormat::Bc1RgbaUnorm;
        use WgpuCustomTextureStatus as S;
        assert_eq!(status(explain(&state, 8, d2, 1, 0, rgba)), S::Creatable);
        assert_eq!(status(explain(&state, 8, d2, 2, 1, rgba)), S::InvalidShape);
        assert_eq!(
            status(explain(
                &state,
                8,
                wgpu::TextureViewDimension::D1,
                1,
                1,
                rgba
            )),
            S::InvalidShape
        );
        assert_eq!(status(explain(&state, 0, d2, 1, 1, rgba)), S::InvalidExtent);
        assert_eq!(
            status(explain(&state, 1 << 20, d2, 1, 1, rgba)),
            S::InvalidExtent
        );
        assert_eq!(
            status(explain(&state, 8, d2, 1, 5, rgba)),
            S::InvalidMipLevelCount
        );
        let depth = wgpu::TextureFormat::Depth32Float;
        assert_eq!(
            status(explain(&state, 8, d2, 1, 1, depth)),
            S::AttachmentOnlyFormat
        );
        assert_eq!(status(explain(&state, 8, d2, 1, 4, bc1)), S::Creatable);
        let d3 = wgpu::TextureViewDimension::D3;
        assert_eq!(
            status(explain(&state, 8, d3, 4, 1, bc1)),
            S::CompressedDimension
        );
        assert_eq!(
            status(explain(&state, 6, d2, 1, 1, bc1)),
            S::UnalignedCompressedExtent
        );
    }

    #[test]
    fn names_the_compression_family_the_device_lacks() {
        let state = state_with_compression(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let d2 = wgpu::TextureViewDimension::D2;
        let etc2 = explain(&state, 8, d2, 1, 1, wgpu::TextureFormat::Etc2Rgb8Unorm);
        assert_eq!(
            etc2,
            WgpuCustomTextureExplanation {
                missing_compression: WgpuCustomTextureCompression::Etc2,
                status: WgpuCustomTextureStatus::MissingCompression,
            }
        );
        let astc = wgpu::TextureFormat::Astc {
            block: wgpu::AstcBlock::B4x4,
            channel: wgpu::AstcChannel::Unorm,
        };
        let astc = explain(&state, 8, d2, 1, 1, astc);
        assert_eq!(astc.missing_compression, WgpuCustomTextureCompression::Astc);
        let bare = state_with_compression(wgpu::Features::empty());
        let bc = explain(&bare, 8, d2, 1, 1, wgpu::TextureFormat::Bc7RgbaUnorm);
        assert_eq!(bc.missing_compression, WgpuCustomTextureCompression::Bc);
        assert_eq!(
            explain(&state, 8, d2, 1, 1, wgpu::TextureFormat::Rgba8Unorm).missing_compression,
            WgpuCustomTextureCompression::None
        );
    }
}

mod generate_wgpu_texture_mipmaps {
    use super::*;

    #[test]
    fn renders_a_full_chain_and_refuses_a_partial_one_or_an_unfilterable_format() {
        let mut state = create_wgpu_render_state_for_test(None);
        let cube = wgpu::TextureViewDimension::Cube;
        let full =
            descriptor_texture(&state, cube, 6, 0, Some(wgpu::TextureFormat::Rgba8Unorm)).unwrap();
        assert!(generate_wgpu_texture_mipmaps(&mut state, &full));
        let partial =
            descriptor_texture(&state, cube, 6, 2, Some(wgpu::TextureFormat::Rgba8Unorm)).unwrap();
        assert!(!generate_wgpu_texture_mipmaps(&mut state, &partial));
        let float =
            descriptor_texture(&state, cube, 6, 0, Some(wgpu::TextureFormat::Rgba32Float)).unwrap();
        assert!(!generate_wgpu_texture_mipmaps(&mut state, &float));
        let volume =
            descriptor_texture(&state, wgpu::TextureViewDimension::D3, 8, 0, None).unwrap();
        assert!(!generate_wgpu_texture_mipmaps(&mut state, &volume));
        let single =
            descriptor_texture(&state, wgpu::TextureViewDimension::D2, 1, 1, None).unwrap();
        assert!(!generate_wgpu_texture_mipmaps(&mut state, &single));
    }
}

mod set_wgpu_render_pipeline_stencil_face {
    use super::*;

    #[test]
    fn sets_one_or_both_faces_from_the_always_keep_start() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(descriptor.stencil.is_none());
        let replace = wgpu::StencilOperation::Replace;
        let keep = wgpu::StencilOperation::Keep;
        assert!(set_wgpu_render_pipeline_stencil_face(
            &mut descriptor,
            WgpuCustomStencilFace::Front,
            wgpu::CompareFunction::Equal,
            keep,
            keep,
            replace,
        ));
        let stencil = descriptor.stencil.clone().unwrap();
        assert_eq!(stencil.front.compare, wgpu::CompareFunction::Equal);
        assert_eq!(stencil.front.pass_op, replace);
        assert_eq!(stencil.back, wgpu::StencilFaceState::IGNORE);
        assert_eq!((stencil.read_mask, stencil.write_mask), (0xff, 0xff));
        assert!(set_wgpu_render_pipeline_stencil_face(
            &mut descriptor,
            WgpuCustomStencilFace::Both,
            wgpu::CompareFunction::Less,
            replace,
            keep,
            keep,
        ));
        let stencil = descriptor.stencil.unwrap();
        assert_eq!(stencil.front, stencil.back);
        assert_eq!(stencil.back.fail_op, replace);
    }

    #[test]
    fn creates_on_a_caller_stencil_target_only() {
        let mut state = create_wgpu_render_state_for_test(None);
        let layout = uniform_layout(&state, false);
        let mut descriptor = quad_descriptor(&state, &layout);
        let keep = wgpu::StencilOperation::Keep;
        let face = WgpuCustomStencilFace::Both;
        let equal = wgpu::CompareFunction::Equal;
        assert!(set_wgpu_render_pipeline_stencil_face(
            &mut descriptor,
            face,
            equal,
            keep,
            keep,
            keep
        ));
        let stencil = caller_target(&state, wgpu::TextureFormat::Depth24PlusStencil8);
        let recorder = create_wgpu_custom_render_target_recorder(&state, &stencil).unwrap();
        let pipeline =
            create_wgpu_custom_draw_recorder_render_pipeline(&recorder, &descriptor).unwrap();
        let depth_only = caller_target(&state, wgpu::TextureFormat::Depth32Float);
        let recorder = create_wgpu_custom_render_target_recorder(&state, &depth_only).unwrap();
        assert!(create_wgpu_custom_draw_recorder_render_pipeline(&recorder, &descriptor).is_none());
        // Flight's pass keeps its stencil for the clip: neither built there nor set there.
        assert!(with_draw(&mut state, |draw| {
            assert!(create_wgpu_custom_draw_render_pipeline(draw, &descriptor).is_none());
            assert!(!set_wgpu_custom_draw_pipeline(draw, &pipeline));
        }));
    }
}

mod set_wgpu_render_pipeline_stencil_masks {
    use super::*;

    #[test]
    fn sets_both_masks_of_the_caller_stencil_test() {
        let state = create_wgpu_render_state_for_test(None);
        let module = create_wgpu_shader_module(&state, QUAD_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(set_wgpu_render_pipeline_stencil_masks(
            &mut descriptor,
            0x0f,
            0xf0
        ));
        let stencil = descriptor.stencil.unwrap();
        assert_eq!((stencil.read_mask, stencil.write_mask), (0x0f, 0xf0));
        assert_eq!(stencil.front, wgpu::StencilFaceState::IGNORE);
    }
}

mod set_wgpu_sampler_descriptor_address_modes {
    use super::*;

    #[test]
    fn sets_each_axis() {
        let mut descriptor =
            create_wgpu_sampler_descriptor(wgpu::FilterMode::Nearest, wgpu::AddressMode::Repeat);
        let (clamp, mirror) = (
            wgpu::AddressMode::ClampToEdge,
            wgpu::AddressMode::MirrorRepeat,
        );
        assert!(set_wgpu_sampler_descriptor_address_modes(
            &mut descriptor,
            clamp,
            mirror,
            clamp
        ));
        assert_eq!(
            (
                descriptor.address_mode_u,
                descriptor.address_mode_v,
                descriptor.address_mode_w
            ),
            (clamp, mirror, clamp)
        );
    }
}

mod set_wgpu_sampler_descriptor_filters {
    use super::*;

    #[test]
    fn sets_each_stage() {
        let mut descriptor =
            create_wgpu_sampler_descriptor(wgpu::FilterMode::Nearest, wgpu::AddressMode::Repeat);
        assert!(set_wgpu_sampler_descriptor_filters(
            &mut descriptor,
            wgpu::FilterMode::Linear,
            wgpu::FilterMode::Nearest,
            wgpu::MipmapFilterMode::Linear
        ));
        assert_eq!(
            (
                descriptor.mag_filter,
                descriptor.min_filter,
                descriptor.mipmap_filter
            ),
            (
                wgpu::FilterMode::Linear,
                wgpu::FilterMode::Nearest,
                wgpu::MipmapFilterMode::Linear
            )
        );
    }
}

mod set_wgpu_sampler_descriptor_lod_bias {
    use super::*;

    #[test]
    fn accepts_only_zero() {
        let mut descriptor =
            create_wgpu_sampler_descriptor(wgpu::FilterMode::Nearest, wgpu::AddressMode::Repeat);
        let before = descriptor.clone();
        assert!(set_wgpu_sampler_descriptor_lod_bias(&mut descriptor, 0.0));
        assert!(!set_wgpu_sampler_descriptor_lod_bias(&mut descriptor, 1.0));
        assert_eq!(descriptor, before);
    }
}

mod set_wgpu_sampler_descriptor_lod_clamps {
    use super::*;

    #[test]
    fn sets_the_range_and_refuses_an_invalid_one_without_a_change() {
        let mut descriptor =
            create_wgpu_sampler_descriptor(wgpu::FilterMode::Nearest, wgpu::AddressMode::Repeat);
        assert!(set_wgpu_sampler_descriptor_lod_clamps(
            &mut descriptor,
            1.0,
            f32::INFINITY
        ));
        for (min, max) in [(-1.0, 2.0), (f32::NAN, 2.0), (2.0, 1.0), (0.0, f32::NAN)] {
            assert!(!set_wgpu_sampler_descriptor_lod_clamps(
                &mut descriptor,
                min,
                max
            ));
        }
        assert_eq!(
            (descriptor.lod_min_clamp, descriptor.lod_max_clamp),
            (1.0, f32::INFINITY)
        );
    }
}

mod set_wgpu_sampler_descriptor_max_anisotropy {
    use super::*;

    #[test]
    fn accepts_1_to_16() {
        let mut descriptor =
            create_wgpu_sampler_descriptor(wgpu::FilterMode::Linear, wgpu::AddressMode::Repeat);
        assert!(set_wgpu_sampler_descriptor_max_anisotropy(
            &mut descriptor,
            8
        ));
        assert!(!set_wgpu_sampler_descriptor_max_anisotropy(
            &mut descriptor,
            0
        ));
        assert!(!set_wgpu_sampler_descriptor_max_anisotropy(
            &mut descriptor,
            17
        ));
        assert_eq!(descriptor.max_anisotropy, 8);
    }
}

mod set_wgpu_texture_descriptor_depth_or_array_layers {
    use super::*;

    #[test]
    fn refuses_zero_without_a_change() {
        let mut descriptor = create_wgpu_texture_descriptor(8, 8).unwrap();
        assert!(set_wgpu_texture_descriptor_depth_or_array_layers(
            &mut descriptor,
            6
        ));
        assert!(!set_wgpu_texture_descriptor_depth_or_array_layers(
            &mut descriptor,
            0
        ));
        assert_eq!(descriptor.depth_or_array_layers, 6);
    }
}

mod set_wgpu_texture_descriptor_dimension {
    use super::*;

    #[test]
    fn refuses_one_dimension_without_a_change() {
        let mut descriptor = create_wgpu_texture_descriptor(8, 8).unwrap();
        assert!(set_wgpu_texture_descriptor_dimension(
            &mut descriptor,
            wgpu::TextureViewDimension::CubeArray
        ));
        assert!(!set_wgpu_texture_descriptor_dimension(
            &mut descriptor,
            wgpu::TextureViewDimension::D1
        ));
        assert_eq!(descriptor.dimension, wgpu::TextureViewDimension::CubeArray);
    }
}

mod set_wgpu_texture_descriptor_format {
    use super::*;

    #[test]
    fn sets_any_format_and_leaves_creation_to_explain() {
        let mut descriptor = create_wgpu_texture_descriptor(8, 8).unwrap();
        for format in [
            wgpu::TextureFormat::Rg8Unorm,
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureFormat::Bc1RgbaUnorm,
        ] {
            assert!(set_wgpu_texture_descriptor_format(
                &mut descriptor,
                Some(format)
            ));
            assert_eq!(descriptor.format, Some(format));
        }
        assert!(set_wgpu_texture_descriptor_format(&mut descriptor, None));
        assert_eq!(descriptor.format, None);
    }
}

mod set_wgpu_texture_descriptor_mip_level_count {
    use super::*;

    #[test]
    fn sets_any_count_and_zero_requests_the_full_chain() {
        let mut descriptor = create_wgpu_texture_descriptor(8, 8).unwrap();
        assert!(set_wgpu_texture_descriptor_mip_level_count(
            &mut descriptor,
            0
        ));
        assert_eq!(descriptor.mip_level_count, 0);
    }
}

mod write_wgpu_texture {
    use super::*;

    #[test]
    fn writes_a_region_of_one_level_and_layer_and_refuses_one_outside_it() {
        let state = create_wgpu_render_state_for_test(None);
        let cube = descriptor_texture(
            &state,
            wgpu::TextureViewDimension::Cube,
            6,
            0,
            Some(wgpu::TextureFormat::Rgba8Unorm),
        )
        .unwrap();
        let face = vec![255u8; 4 * 4 * 4];
        assert!(write_wgpu_texture(
            &state, &cube, 1, 0, 0, 3, 4, 4, 1, &face, 16, 4
        ));
        assert!(!write_wgpu_texture(
            &state, &cube, 1, 1, 0, 3, 4, 4, 1, &face, 16, 4
        ));
        assert!(!write_wgpu_texture(
            &state, &cube, 0, 0, 0, 5, 4, 4, 2, &face, 16, 4
        ));
        assert!(!write_wgpu_texture(
            &state, &cube, 4, 0, 0, 0, 1, 1, 1, &face, 4, 1
        ));
        assert!(!write_wgpu_texture(
            &state, &cube, 1, 0, 0, 3, 4, 4, 1, &face, 12, 4
        ));
        let short = vec![255u8; 4 * 4 * 4 - 1];
        assert!(!write_wgpu_texture(
            &state, &cube, 1, 0, 0, 3, 4, 4, 1, &short, 16, 4
        ));
    }

    #[test]
    fn refuses_a_texture_from_another_device() {
        let state = create_wgpu_render_state_for_test(None);
        let other = create_wgpu_render_state_for_test(None);
        let foreign =
            descriptor_texture(&other, wgpu::TextureViewDimension::D2, 1, 1, None).unwrap();
        let texels = vec![255u8; 8 * 8 * 4];
        assert!(!write_wgpu_texture(
            &state, &foreign, 0, 0, 0, 0, 8, 8, 1, &texels, 32, 8
        ));
        assert!(write_wgpu_texture(
            &other, &foreign, 0, 0, 0, 0, 8, 8, 1, &texels, 32, 8
        ));
    }

    #[test]
    fn writes_whole_blocks_of_a_compressed_texture() {
        let state = state_with_compression(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let descriptor = WgpuCustomTextureDescriptor {
            depth_or_array_layers: 1,
            dimension: wgpu::TextureViewDimension::D2,
            format: Some(wgpu::TextureFormat::Bc1RgbaUnorm),
            height: 8,
            mip_level_count: 1,
            width: 8,
        };
        let texture = create_wgpu_texture(&state, &descriptor).unwrap();
        assert!(
            !texture
                .usage()
                .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
        );
        // 2x2 blocks of 8 bytes: rows of 16 bytes, 2 block rows.
        let blocks = [0u8; 32];
        assert!(write_wgpu_texture(
            &state, &texture, 0, 0, 0, 0, 8, 8, 1, &blocks, 16, 2
        ));
        assert!(write_wgpu_texture(
            &state, &texture, 0, 4, 4, 0, 4, 4, 1, &blocks, 8, 1
        ));
        // Off a block boundary, a partial block inside the level, or too few block rows.
        assert!(!write_wgpu_texture(
            &state, &texture, 0, 2, 0, 0, 4, 4, 1, &blocks, 8, 1
        ));
        assert!(!write_wgpu_texture(
            &state, &texture, 0, 0, 0, 0, 6, 4, 1, &blocks, 16, 1
        ));
        assert!(!write_wgpu_texture(
            &state, &texture, 0, 0, 0, 0, 8, 8, 1, &blocks, 16, 1
        ));
        assert!(!write_wgpu_texture(
            &state,
            &texture,
            0,
            0,
            0,
            0,
            8,
            8,
            1,
            &blocks[..24],
            16,
            2
        ));
    }
}
