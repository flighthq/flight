//! flight-compiler: target-native

use flight_render_gl::{
    GL_CUSTOM_BUFFER_USAGE, GL_CUSTOM_COLOR_WRITE, GlCustomAddressMode, GlCustomBlendComponent,
    GlCustomBlendFactor, GlCustomBlendOperation, GlCustomBlendState, GlCustomBuffer,
    GlCustomCompareFunction, GlCustomCullMode, GlCustomDrawRange, GlCustomFilterMode,
    GlCustomFrontFace, GlCustomIndexFormat, GlCustomIndexedDrawRange, GlCustomPrimitiveTopology,
    GlCustomRenderPipeline, GlCustomRenderPipelineDescriptor, GlCustomSampler,
    GlCustomSamplerDescriptor, GlCustomShaderProgram, GlCustomStencilFace,
    GlCustomStencilOperation, GlCustomTexture, GlCustomTextureCompression,
    GlCustomTextureDescriptor, GlCustomTextureDimension, GlCustomTextureFormat,
    GlCustomTextureStatus, GlCustomVertexAttribute, GlCustomVertexBufferLayout,
    GlCustomVertexFormat, GlCustomVertexStepMode, GlRenderState,
    append_gl_custom_render_pipeline_texture_unit, append_gl_custom_render_pipeline_uniform_block,
    append_gl_custom_render_pipeline_vertex_attribute,
    append_gl_custom_render_pipeline_vertex_buffer, begin_gl_custom_draw, begin_gl_render_pass,
    copy_gl_custom_texture_to_texture, create_gl_attachment_texture, create_gl_custom_buffer,
    create_gl_custom_render_pipeline, create_gl_custom_render_pipeline_descriptor,
    create_gl_custom_render_target, create_gl_custom_sampler, create_gl_custom_sampler_descriptor,
    create_gl_custom_shader_program, create_gl_custom_texture, create_gl_custom_texture_descriptor,
    create_gl_custom_texture_view, create_gl_screen_render_target, destroy_gl_custom_buffer,
    destroy_gl_custom_render_pipeline, destroy_gl_custom_sampler, destroy_gl_custom_shader_program,
    destroy_gl_custom_texture, destroy_gl_custom_texture_view, destroy_gl_texture_render_target,
    draw_gl_custom, draw_gl_custom_batch, draw_gl_custom_indexed, draw_gl_custom_indexed_batch,
    end_gl_custom_draw, end_gl_render_pass, explain_gl_custom_draw_batch,
    explain_gl_custom_indexed_draw_batch, explain_gl_custom_sampler_lod_bias,
    explain_gl_custom_shader_program, explain_gl_custom_texture, flush_gl_delete_queue,
    generate_gl_custom_texture_mipmaps, get_gl_custom_texture_descriptor,
    get_gl_custom_texture_sample_count, read_gl_custom_texture, set_gl_custom_draw_blend_constant,
    set_gl_custom_draw_index_buffer, set_gl_custom_draw_pipeline, set_gl_custom_draw_scissor_rect,
    set_gl_custom_draw_stencil_reference, set_gl_custom_draw_texture,
    set_gl_custom_draw_uniform_buffer, set_gl_custom_draw_vertex_buffer,
    set_gl_custom_draw_viewport, set_gl_custom_render_pipeline_blend,
    set_gl_custom_render_pipeline_color_write_mask, set_gl_custom_render_pipeline_depth,
    set_gl_custom_render_pipeline_primitive, set_gl_custom_render_pipeline_stencil_face,
    set_gl_custom_render_pipeline_stencil_masks, set_gl_custom_sampler_descriptor_address_modes,
    set_gl_custom_sampler_descriptor_filters, set_gl_custom_sampler_descriptor_lod_bias,
    set_gl_custom_sampler_descriptor_lod_clamps, set_gl_custom_sampler_descriptor_max_anisotropy,
    write_gl_custom_buffer, write_gl_custom_texture,
};

use crate::gl_test_helper::{
    calls_named, calls_with, clear_calls, last_call, make_state, set_extensions,
    set_framebuffer_status, set_integer, set_shader_compile,
};

// A code of one of Flight's custom-draw code tables by name.
fn code(table: &[(&str, u32)], name: &str) -> u32 {
    return table
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, code)| *code)
        .unwrap();
}

const VERTEX: &str = "#version 300 es\nlayout(location = 0) in vec2 a_position;\nvoid main() { gl_Position = vec4(a_position, 0.0, 1.0); }";
const FRAGMENT: &str = "#version 300 es\nprecision mediump float;\nout vec4 o_color;\nvoid main() { o_color = vec4(1.0); }";

fn make_pipeline(state: &GlRenderState, stride: u64) -> GlCustomRenderPipeline {
    return create_gl_custom_render_pipeline(state, &make_pipeline_descriptor(state, stride))
        .unwrap();
}

fn make_pipeline_descriptor(
    state: &GlRenderState,
    stride: u64,
) -> GlCustomRenderPipelineDescriptor {
    return GlCustomRenderPipelineDescriptor {
        program: make_program(state),
        vertex_buffers: vec![GlCustomVertexBufferLayout {
            stride,
            step_mode: GlCustomVertexStepMode::Vertex,
            attributes: vec![GlCustomVertexAttribute {
                format: GlCustomVertexFormat::Float32x2,
                offset: 0,
                shader_location: 0,
            }],
        }],
        uniform_blocks: Vec::new(),
        texture_units: Vec::new(),
        topology: GlCustomPrimitiveTopology::TriangleList,
        cull_mode: GlCustomCullMode::None,
        front_face: GlCustomFrontFace::Ccw,
        depth_write: false,
        depth_compare: GlCustomCompareFunction::Always,
        blend: None,
        color_write_mask: code(GL_CUSTOM_COLOR_WRITE, "ALL"),
        ..create_gl_custom_render_pipeline_descriptor(&make_program(state))
    };
}

fn make_program(state: &GlRenderState) -> GlCustomShaderProgram {
    return create_gl_custom_shader_program(state, VERTEX, FRAGMENT).unwrap();
}

fn make_sampler(state: &GlRenderState) -> GlCustomSampler {
    return create_gl_custom_sampler(
        state,
        &GlCustomSamplerDescriptor {
            mag_filter: GlCustomFilterMode::Linear,
            min_filter: GlCustomFilterMode::Linear,
            mipmap_filter: GlCustomFilterMode::Nearest,
            address_mode_u: GlCustomAddressMode::Repeat,
            address_mode_v: GlCustomAddressMode::ClampToEdge,
            address_mode_w: GlCustomAddressMode::MirrorRepeat,
            max_anisotropy: 1,
            lod_min_clamp: 0.0,
            lod_max_clamp: 1000.0,
        },
    )
    .unwrap();
}

// A state whose context reports BPTC (BC6H, BC7) compression and no other family.
fn make_bptc_state() -> GlRenderState {
    set_extensions(&["GL_ARB_texture_compression_bptc"]);
    let state = make_state();
    set_extensions(&[]);
    return state;
}

fn make_descriptor(
    dimension: GlCustomTextureDimension,
    format: GlCustomTextureFormat,
    width: u32,
    height: u32,
    layers: u32,
    mips: u32,
) -> GlCustomTextureDescriptor {
    return GlCustomTextureDescriptor {
        dimension,
        format,
        width,
        height,
        depth_or_array_layers: layers,
        mip_level_count: mips,
    };
}

fn make_texture(
    state: &GlRenderState,
    dimension: GlCustomTextureDimension,
    layers: u32,
    mips: u32,
) -> Option<GlCustomTexture> {
    return create_gl_custom_texture(
        state,
        &GlCustomTextureDescriptor {
            dimension,
            format: GlCustomTextureFormat::Rgba8Unorm,
            width: 8,
            height: 8,
            depth_or_array_layers: layers,
            mip_level_count: mips,
        },
    );
}

fn make_vertex_buffer(state: &GlRenderState, size: u64) -> GlCustomBuffer {
    return create_gl_custom_buffer(state, size, code(GL_CUSTOM_BUFFER_USAGE, "VERTEX")).unwrap();
}

// Index buffer holding [0, 1, 2, 0] as Uint16.
fn make_index_buffer(state: &GlRenderState) -> GlCustomBuffer {
    let indices = create_gl_custom_buffer(state, 8, code(GL_CUSTOM_BUFFER_USAGE, "INDEX")).unwrap();
    let bytes: Vec<u8> = [0u16, 1, 2, 0]
        .iter()
        .flat_map(|index| index.to_ne_bytes())
        .collect();
    assert!(write_gl_custom_buffer(state, &indices, 0, &bytes));
    return indices;
}

fn range(vertex_count: u32, first_vertex: u32) -> GlCustomDrawRange {
    return GlCustomDrawRange {
        first_instance: 0,
        first_vertex,
        instance_count: 1,
        vertex_count,
    };
}

fn indexed_range(index_count: u32, first_index: u32, base_vertex: i32) -> GlCustomIndexedDrawRange {
    return GlCustomIndexedDrawRange {
        base_vertex,
        first_index,
        first_instance: 0,
        index_count,
        instance_count: 1,
    };
}

// A pipeline whose stencil test replaces the stored value with the reference.
fn make_stencil_pipeline(state: &GlRenderState) -> GlCustomRenderPipeline {
    let mut descriptor = make_pipeline_descriptor(state, 8);
    assert!(set_gl_custom_render_pipeline_stencil_face(
        &mut descriptor,
        GlCustomStencilFace::Both,
        GlCustomCompareFunction::Always,
        GlCustomStencilOperation::Keep,
        GlCustomStencilOperation::Keep,
        GlCustomStencilOperation::Replace,
    ));
    assert!(set_gl_custom_render_pipeline_stencil_masks(
        &mut descriptor,
        0xff,
        0xff
    ));
    return create_gl_custom_render_pipeline(state, &descriptor).unwrap();
}

// Runs a custom draw on a caller-owned target whose depth attachment has `depth_format`.
fn with_caller_target_draw(
    state: &mut GlRenderState,
    depth_format: GlCustomTextureFormat,
    run: impl FnOnce(&mut flight_render_gl::GlCustomDraw<'_>),
) {
    let color =
        create_gl_attachment_texture(state, 16, 12, GlCustomTextureFormat::Rgba8Unorm, 1).unwrap();
    let depth = create_gl_attachment_texture(state, 16, 12, depth_format, 1).unwrap();
    let target = create_gl_custom_render_target(state, &color, &depth, None).unwrap();
    let pass = begin_gl_render_pass(state, &target, None, None).unwrap();
    let mut draw = begin_gl_custom_draw(state).unwrap();
    run(&mut draw);
    end_gl_custom_draw(draw);
    end_gl_render_pass(state, &pass).unwrap();
}

fn with_draw(state: &mut GlRenderState, run: impl FnOnce(&mut flight_render_gl::GlCustomDraw<'_>)) {
    let target = create_gl_screen_render_target(state.gl.clone(), 16, 12);
    let pass = begin_gl_render_pass(state, &target, None, None).unwrap();
    let mut draw = begin_gl_custom_draw(state).unwrap();
    run(&mut draw);
    end_gl_custom_draw(draw);
    end_gl_render_pass(state, &pass).unwrap();
}

mod append_gl_custom_render_pipeline_texture_unit {
    use super::*;

    #[test]
    fn appends_a_named_unit_and_refuses_empty_or_repeated_names_and_units() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(append_gl_custom_render_pipeline_texture_unit(
            &mut descriptor,
            "u_image",
            2
        ));
        assert!(!append_gl_custom_render_pipeline_texture_unit(
            &mut descriptor,
            "",
            3
        ));
        assert!(!append_gl_custom_render_pipeline_texture_unit(
            &mut descriptor,
            "u_image",
            3
        ));
        assert!(!append_gl_custom_render_pipeline_texture_unit(
            &mut descriptor,
            "u_mask",
            2
        ));
        assert_eq!(descriptor.texture_units, vec![("u_image".to_string(), 2)]);
    }
}

mod append_gl_custom_render_pipeline_uniform_block {
    use super::*;

    #[test]
    fn appends_a_named_block_and_refuses_empty_or_repeated_names() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(append_gl_custom_render_pipeline_uniform_block(
            &mut descriptor,
            "Globals",
            1
        ));
        assert!(append_gl_custom_render_pipeline_uniform_block(
            &mut descriptor,
            "Locals",
            1
        ));
        assert!(!append_gl_custom_render_pipeline_uniform_block(
            &mut descriptor,
            "",
            2
        ));
        assert!(!append_gl_custom_render_pipeline_uniform_block(
            &mut descriptor,
            "Globals",
            2
        ));
        assert_eq!(descriptor.uniform_blocks.len(), 2);
    }
}

mod append_gl_custom_render_pipeline_vertex_attribute {
    use super::*;

    #[test]
    fn appends_to_the_last_layout_inside_its_stride() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(!append_gl_custom_render_pipeline_vertex_attribute(
            &mut descriptor,
            GlCustomVertexFormat::Float32x2,
            0,
            0
        ));
        append_gl_custom_render_pipeline_vertex_buffer(
            &mut descriptor,
            12,
            GlCustomVertexStepMode::Vertex,
        );
        assert!(append_gl_custom_render_pipeline_vertex_attribute(
            &mut descriptor,
            GlCustomVertexFormat::Float32x2,
            0,
            0
        ));
        assert!(append_gl_custom_render_pipeline_vertex_attribute(
            &mut descriptor,
            GlCustomVertexFormat::Unorm8x4,
            8,
            1
        ));
        assert!(!append_gl_custom_render_pipeline_vertex_attribute(
            &mut descriptor,
            GlCustomVertexFormat::Float32x2,
            8,
            2
        ));
        assert_eq!(descriptor.vertex_buffers[0].attributes.len(), 2);
    }

    #[test]
    fn accepts_any_offset_on_a_layout_without_a_stride() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        append_gl_custom_render_pipeline_vertex_buffer(
            &mut descriptor,
            0,
            GlCustomVertexStepMode::Instance,
        );
        assert!(append_gl_custom_render_pipeline_vertex_attribute(
            &mut descriptor,
            GlCustomVertexFormat::Float32x4,
            64,
            3
        ));
    }
}

mod append_gl_custom_render_pipeline_vertex_buffer {
    use super::*;

    #[test]
    fn appends_a_layout_that_later_attributes_belong_to() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(append_gl_custom_render_pipeline_vertex_buffer(
            &mut descriptor,
            8,
            GlCustomVertexStepMode::Vertex
        ));
        assert!(append_gl_custom_render_pipeline_vertex_buffer(
            &mut descriptor,
            16,
            GlCustomVertexStepMode::Instance
        ));
        append_gl_custom_render_pipeline_vertex_attribute(
            &mut descriptor,
            GlCustomVertexFormat::Float32x4,
            0,
            1,
        );
        assert!(descriptor.vertex_buffers[0].attributes.is_empty());
        assert_eq!(descriptor.vertex_buffers[1].stride, 16);
        assert_eq!(descriptor.vertex_buffers[1].attributes.len(), 1);
    }
}

mod copy_gl_custom_texture_to_texture {
    use super::*;

    #[test]
    fn blits_each_layer_between_matching_regions_and_restores_the_scissor() {
        let state = make_state();
        let array = |layers| {
            create_gl_custom_texture(
                &state,
                &make_descriptor(
                    GlCustomTextureDimension::D2Array,
                    GlCustomTextureFormat::Rgba8Unorm,
                    8,
                    8,
                    layers,
                    1,
                ),
            )
            .unwrap()
        };
        let source = array(3);
        let destination = array(2);
        // SAFETY: test-only GL state on the mock context.
        unsafe { glow::HasContext::enable(&*state.gl, glow::SCISSOR_TEST) };
        clear_calls();
        assert!(copy_gl_custom_texture_to_texture(
            &state,
            &source,
            0,
            1,
            2,
            1,
            &destination,
            0,
            4,
            0,
            0,
            3,
            4,
            2
        ));
        let layers: Vec<i64> = calls_with("framebuffer_texture_layer")
            .iter()
            .map(|call| call.integers[4])
            .collect();
        assert_eq!(layers, vec![1, 0, 2, 1]);
        assert_eq!(
            last_call("blit_framebuffer").integers[..8],
            [1, 2, 4, 6, 4, 0, 7, 4]
        );
        assert_eq!(calls_named("blit_framebuffer"), 2);
        assert!(
            calls_with("enable")
                .iter()
                .any(|call| call.integers[0] == i64::from(glow::SCISSOR_TEST))
        );
        assert_eq!(calls_named("delete_framebuffers"), 2);
    }

    #[test]
    fn refuses_mismatched_formats_regions_outside_a_level_and_unreadable_textures() {
        let state = make_state();
        let make =
            |format, width| create_gl_attachment_texture(&state, width, 4, format, 1).unwrap();
        let color = make(GlCustomTextureFormat::Rgba8Unorm, 8);
        let other = make(GlCustomTextureFormat::R8Unorm, 8);
        let depth = make(GlCustomTextureFormat::Depth24Plus, 8);
        let multisampled =
            create_gl_attachment_texture(&state, 8, 4, GlCustomTextureFormat::Rgba8Unorm, 4)
                .unwrap();
        let copy = |source, destination, x, width| {
            copy_gl_custom_texture_to_texture(
                &state,
                source,
                0,
                x,
                0,
                0,
                destination,
                0,
                0,
                0,
                0,
                width,
                4,
                1,
            )
        };
        assert!(copy(&color, &color, 0, 8));
        assert!(!copy(&color, &other, 0, 8));
        assert!(!copy(&color, &color, 1, 8));
        assert!(!copy(&color, &color, 0, 0));
        assert!(!copy(&depth, &depth, 0, 8));
        assert!(!copy(&multisampled, &color, 0, 8));
    }
}

mod create_gl_attachment_texture {
    use super::*;

    #[test]
    fn stores_a_sampleable_texture_or_a_renderbuffer_by_format_and_sample_count() {
        let state = make_state();
        clear_calls();
        let color =
            create_gl_attachment_texture(&state, 8, 4, GlCustomTextureFormat::Rgba8Unorm, 1)
                .unwrap();
        assert_eq!(
            last_call("tex_storage_2d").integers,
            vec![i64::from(glow::TEXTURE_2D), 1, i64::from(glow::RGBA8), 8, 4]
        );
        assert!(create_gl_custom_texture_view(&color, 0, 1).is_some());
        let depth =
            create_gl_attachment_texture(&state, 8, 4, GlCustomTextureFormat::Depth24Plus, 1)
                .unwrap();
        assert_eq!(
            last_call("tex_storage_2d").integers[2],
            i64::from(glow::DEPTH_COMPONENT24)
        );
        assert!(create_gl_custom_texture_view(&depth, 0, 1).is_some());
        let stencil =
            create_gl_attachment_texture(&state, 8, 4, GlCustomTextureFormat::Stencil8, 1).unwrap();
        assert_eq!(
            last_call("renderbuffer_storage_multisample").integers,
            vec![
                i64::from(glow::RENDERBUFFER),
                0,
                i64::from(glow::STENCIL_INDEX8),
                8,
                4
            ]
        );
        assert!(create_gl_custom_texture_view(&stencil, 0, 1).is_none());
        let multisampled =
            create_gl_attachment_texture(&state, 8, 4, GlCustomTextureFormat::Rgba8Unorm, 4)
                .unwrap();
        assert_eq!(last_call("renderbuffer_storage_multisample").integers[1], 4);
        assert_eq!(get_gl_custom_texture_sample_count(&multisampled), 4);
        assert!(create_gl_custom_texture_view(&multisampled, 0, 1).is_none());
        assert!(!write_gl_custom_texture(
            &state,
            &multisampled,
            0,
            [0, 0, 0],
            [8, 4, 1],
            &[0; 128]
        ));
    }

    #[test]
    fn refuses_a_compressed_format_an_unsupported_sample_count_or_an_empty_extent() {
        let state = make_state();
        let make = |format, sample_count, width| {
            create_gl_attachment_texture(&state, width, 4, format, sample_count)
        };
        assert!(make(GlCustomTextureFormat::Bc1RgbaUnorm, 1, 8).is_none());
        assert!(make(GlCustomTextureFormat::Rgba8Unorm, 2, 8).is_none());
        assert!(make(GlCustomTextureFormat::Rgba8Unorm, 1, 0).is_none());
        set_integer(glow::MAX_SAMPLES, 1);
        assert!(make(GlCustomTextureFormat::Rgba8Unorm, 4, 8).is_none());
    }
}

mod create_gl_custom_buffer {
    use super::*;

    #[test]
    fn allocates_through_the_copy_write_target_and_refuses_bad_sizes_and_usages() {
        let state = make_state();
        clear_calls();
        assert!(
            create_gl_custom_buffer(&state, 16, code(GL_CUSTOM_BUFFER_USAGE, "VERTEX")).is_some()
        );
        let binds = calls_with("bind_buffer");
        assert!(
            binds
                .iter()
                .all(|call| call.integers[0] == i64::from(glow::COPY_WRITE_BUFFER))
        );
        assert!(
            create_gl_custom_buffer(&state, 0, code(GL_CUSTOM_BUFFER_USAGE, "VERTEX")).is_none()
        );
        assert!(
            create_gl_custom_buffer(&state, 6, code(GL_CUSTOM_BUFFER_USAGE, "VERTEX")).is_none()
        );
        assert!(create_gl_custom_buffer(&state, 16, 0).is_none());
        assert!(create_gl_custom_buffer(&state, 16, 8).is_none());
    }
}

mod create_gl_custom_render_pipeline {
    use super::*;

    #[test]
    fn refuses_attributes_past_the_stride_repeated_locations_and_missing_bind_points() {
        let state = make_state();
        assert!(
            create_gl_custom_render_pipeline(&state, &make_pipeline_descriptor(&state, 8))
                .is_some()
        );
        assert!(
            create_gl_custom_render_pipeline(&state, &make_pipeline_descriptor(&state, 4))
                .is_none()
        );
        let mut repeated = make_pipeline_descriptor(&state, 16);
        let attribute = repeated.vertex_buffers[0].attributes[0];
        repeated.vertex_buffers[0]
            .attributes
            .push(GlCustomVertexAttribute {
                offset: 8,
                ..attribute
            });
        assert!(create_gl_custom_render_pipeline(&state, &repeated).is_none());
        let mut missing_block = make_pipeline_descriptor(&state, 8);
        missing_block
            .uniform_blocks
            .push(("missingBlock".to_string(), 0));
        assert!(create_gl_custom_render_pipeline(&state, &missing_block).is_none());
        let mut missing_sampler = make_pipeline_descriptor(&state, 8);
        missing_sampler
            .texture_units
            .push(("missingTexture".to_string(), 0));
        assert!(create_gl_custom_render_pipeline(&state, &missing_sampler).is_none());
        let mut unaligned = make_pipeline_descriptor(&state, 16);
        unaligned.vertex_buffers[0].attributes[0].offset = 2;
        assert!(create_gl_custom_render_pipeline(&state, &unaligned).is_none());
        let mut min_blend = make_pipeline_descriptor(&state, 8);
        let component = GlCustomBlendComponent {
            src_factor: GlCustomBlendFactor::SrcAlpha,
            dst_factor: GlCustomBlendFactor::One,
            operation: GlCustomBlendOperation::Min,
        };
        min_blend.blend = Some(GlCustomBlendState {
            color: component,
            alpha: component,
        });
        assert!(create_gl_custom_render_pipeline(&state, &min_blend).is_none());
        let mut bad_mask = make_pipeline_descriptor(&state, 8);
        bad_mask.color_write_mask = 16;
        assert!(create_gl_custom_render_pipeline(&state, &bad_mask).is_none());
    }
}

mod create_gl_custom_render_pipeline_descriptor {
    use super::*;

    #[test]
    fn starts_empty_with_default_state_and_builds_a_pipeline() {
        let mut state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(descriptor.vertex_buffers.is_empty());
        assert!(descriptor.uniform_blocks.is_empty());
        assert!(descriptor.texture_units.is_empty());
        assert_eq!(descriptor.topology, GlCustomPrimitiveTopology::TriangleList);
        assert_eq!(descriptor.cull_mode, GlCustomCullMode::None);
        assert_eq!(descriptor.front_face, GlCustomFrontFace::Ccw);
        assert!(!descriptor.depth_write);
        assert_eq!(descriptor.depth_compare, GlCustomCompareFunction::Always);
        assert_eq!(descriptor.blend, None);
        assert_eq!(
            descriptor.color_write_mask,
            code(GL_CUSTOM_COLOR_WRITE, "ALL")
        );
        append_gl_custom_render_pipeline_vertex_buffer(
            &mut descriptor,
            8,
            GlCustomVertexStepMode::Vertex,
        );
        append_gl_custom_render_pipeline_vertex_attribute(
            &mut descriptor,
            GlCustomVertexFormat::Float32x2,
            0,
            0,
        );
        let pipeline = create_gl_custom_render_pipeline(&state, &descriptor).unwrap();
        let buffer = make_vertex_buffer(&state, 24);
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &buffer, 0));
            assert!(draw_gl_custom(draw, 3, 1, 0, 0));
        });
    }
}

mod create_gl_custom_render_target {
    use super::*;

    fn attachment(
        state: &GlRenderState,
        format: GlCustomTextureFormat,
        samples: u32,
    ) -> GlCustomTexture {
        return create_gl_attachment_texture(state, 8, 4, format, samples).unwrap();
    }

    #[test]
    fn attaches_single_sampled_caller_textures_and_samples_the_colour() {
        let state = make_state();
        let color = attachment(&state, GlCustomTextureFormat::Rgba8Unorm, 1);
        let depth = attachment(&state, GlCustomTextureFormat::Depth24PlusStencil8, 1);
        clear_calls();
        let target = create_gl_custom_render_target(&state, &color, &depth, None).unwrap();
        let attachments: Vec<i64> = calls_with("framebuffer_texture_2d")
            .iter()
            .map(|call| call.integers[1])
            .collect();
        assert_eq!(
            attachments,
            vec![
                i64::from(glow::COLOR_ATTACHMENT0),
                i64::from(glow::DEPTH_STENCIL_ATTACHMENT)
            ]
        );
        assert!(target.caller_owned);
        assert_eq!(target.axes.sample_count, 1);
        assert!(target.resolve_framebuffer.is_none());
        assert!(target.depth_texture.is_some());
    }

    #[test]
    fn resolves_a_multisampled_target_into_its_resolve_texture() {
        let state = make_state();
        let color = attachment(&state, GlCustomTextureFormat::Rgba8Unorm, 4);
        let depth = attachment(&state, GlCustomTextureFormat::Depth24PlusStencil8, 4);
        let resolve = attachment(&state, GlCustomTextureFormat::Rgba8Unorm, 1);
        clear_calls();
        let target =
            create_gl_custom_render_target(&state, &color, &depth, Some(&resolve)).unwrap();
        assert_eq!(calls_named("framebuffer_renderbuffer"), 2);
        assert_eq!(
            last_call("framebuffer_texture_2d").integers[1],
            i64::from(glow::COLOR_ATTACHMENT0)
        );
        assert!(target.resolve_framebuffer.is_some());
        assert_eq!(target.color_renderbuffers.len(), 1);
        assert_eq!(target.axes.sample_count, 4);
    }

    #[test]
    fn refuses_mismatched_attachments_and_an_incomplete_framebuffer() {
        let state = make_state();
        let color = attachment(&state, GlCustomTextureFormat::Rgba8Unorm, 1);
        let depth = attachment(&state, GlCustomTextureFormat::Depth24Plus, 1);
        let wide =
            create_gl_attachment_texture(&state, 16, 4, GlCustomTextureFormat::Depth24Plus, 1)
                .unwrap();
        let color4 = attachment(&state, GlCustomTextureFormat::Rgba8Unorm, 4);
        let depth4 = attachment(&state, GlCustomTextureFormat::Depth24Plus, 4);
        let resolve_r8 = attachment(&state, GlCustomTextureFormat::R8Unorm, 1);
        let target =
            |color, depth, resolve| create_gl_custom_render_target(&state, color, depth, resolve);
        assert!(target(&depth, &depth, None).is_none());
        assert!(target(&color, &color, None).is_none());
        assert!(target(&color, &wide, None).is_none());
        assert!(target(&color, &depth4, None).is_none());
        assert!(target(&color4, &depth4, None).is_none());
        assert!(target(&color, &depth, Some(&color)).is_none());
        assert!(target(&color4, &depth4, Some(&resolve_r8)).is_none());
        clear_calls();
        set_framebuffer_status(0);
        assert!(target(&color, &depth, None).is_none());
        assert_eq!(calls_named("delete_framebuffers"), 1);
    }

    #[test]
    fn destroys_only_its_framebuffers() {
        let state = make_state();
        let color = attachment(&state, GlCustomTextureFormat::Rgba8Unorm, 4);
        let depth = attachment(&state, GlCustomTextureFormat::Stencil8, 4);
        let resolve = attachment(&state, GlCustomTextureFormat::Rgba8Unorm, 1);
        let mut target =
            create_gl_custom_render_target(&state, &color, &depth, Some(&resolve)).unwrap();
        clear_calls();
        destroy_gl_texture_render_target(&mut target);
        assert_eq!(calls_named("delete_framebuffers"), 2);
        assert_eq!(calls_named("delete_textures"), 0);
        assert_eq!(calls_named("delete_renderbuffers"), 0);
    }
}

mod create_gl_custom_sampler {
    use super::*;

    #[test]
    fn configures_filters_and_each_axis_and_refuses_anisotropy_without_the_extension() {
        let state = make_state();
        clear_calls();
        make_sampler(&state);
        let parameters: Vec<_> = calls_with("sampler_parameter_i")
            .iter()
            .map(|call| (call.integers[1], call.integers[2]))
            .collect();
        assert!(parameters.contains(&(
            i64::from(glow::TEXTURE_MIN_FILTER),
            i64::from(glow::LINEAR_MIPMAP_NEAREST)
        )));
        assert!(parameters.contains(&(i64::from(glow::TEXTURE_WRAP_S), i64::from(glow::REPEAT))));
        assert!(parameters.contains(&(
            i64::from(glow::TEXTURE_WRAP_T),
            i64::from(glow::CLAMP_TO_EDGE)
        )));
        assert!(parameters.contains(&(
            i64::from(glow::TEXTURE_WRAP_R),
            i64::from(glow::MIRRORED_REPEAT)
        )));
        let anisotropic = GlCustomSamplerDescriptor {
            mag_filter: GlCustomFilterMode::Linear,
            min_filter: GlCustomFilterMode::Linear,
            mipmap_filter: GlCustomFilterMode::Linear,
            address_mode_u: GlCustomAddressMode::Repeat,
            address_mode_v: GlCustomAddressMode::Repeat,
            address_mode_w: GlCustomAddressMode::Repeat,
            max_anisotropy: 4,
            lod_min_clamp: 0.0,
            lod_max_clamp: 1000.0,
        };
        // The mock context reports no anisotropic filtering.
        assert!(create_gl_custom_sampler(&state, &anisotropic).is_none());
        let refused = |descriptor: GlCustomSamplerDescriptor| {
            return create_gl_custom_sampler(&state, &descriptor).is_none();
        };
        assert!(refused(GlCustomSamplerDescriptor {
            max_anisotropy: 0,
            ..anisotropic
        }));
        assert!(refused(GlCustomSamplerDescriptor {
            max_anisotropy: 17,
            ..anisotropic
        }));
        assert!(refused(GlCustomSamplerDescriptor {
            mipmap_filter: GlCustomFilterMode::Nearest,
            ..anisotropic
        }));
        assert!(refused(GlCustomSamplerDescriptor {
            lod_min_clamp: 2.0,
            lod_max_clamp: 1.0,
            max_anisotropy: 1,
            ..anisotropic
        }));
        assert!(refused(GlCustomSamplerDescriptor {
            lod_min_clamp: f32::NAN,
            max_anisotropy: 1,
            ..anisotropic
        }));
        clear_calls();
        assert!(
            create_gl_custom_sampler(
                &state,
                &GlCustomSamplerDescriptor {
                    max_anisotropy: 1,
                    ..anisotropic
                }
            )
            .is_some()
        );
        assert_eq!(calls_named("sampler_parameter_f"), 2);
    }
}

mod create_gl_custom_sampler_descriptor {
    use super::*;

    #[test]
    fn filters_and_addresses_uniformly_and_creates_a_sampler() {
        let state = make_state();
        let descriptor = create_gl_custom_sampler_descriptor(
            GlCustomFilterMode::Linear,
            GlCustomAddressMode::MirrorRepeat,
        );
        assert_eq!(descriptor.mag_filter, GlCustomFilterMode::Linear);
        assert_eq!(descriptor.min_filter, GlCustomFilterMode::Linear);
        assert_eq!(descriptor.mipmap_filter, GlCustomFilterMode::Linear);
        assert_eq!(descriptor.address_mode_u, GlCustomAddressMode::MirrorRepeat);
        assert_eq!(descriptor.address_mode_v, GlCustomAddressMode::MirrorRepeat);
        assert_eq!(descriptor.address_mode_w, GlCustomAddressMode::MirrorRepeat);
        assert_eq!(descriptor.max_anisotropy, 1);
        assert_eq!(descriptor.lod_min_clamp, 0.0);
        assert_eq!(descriptor.lod_max_clamp, 32.0);
        assert!(create_gl_custom_sampler(&state, &descriptor).is_some());
    }
}

mod create_gl_custom_shader_program {
    use super::*;

    #[test]
    fn links_sources_and_returns_none_when_compilation_fails() {
        let state = make_state();
        assert!(create_gl_custom_shader_program(&state, VERTEX, FRAGMENT).is_some());
        set_shader_compile(false);
        assert!(create_gl_custom_shader_program(&state, VERTEX, FRAGMENT).is_none());
    }
}

mod create_gl_custom_texture {
    use super::*;

    #[test]
    fn allocates_immutable_storage_and_checks_shape_and_mip_chain() {
        let state = make_state();
        clear_calls();
        assert!(make_texture(&state, GlCustomTextureDimension::D2, 1, 4).is_some());
        let storage = last_call("tex_storage_2d");
        assert_eq!(
            storage.integers,
            vec![i64::from(glow::TEXTURE_2D), 4, i64::from(glow::RGBA8), 8, 8]
        );
        assert!(make_texture(&state, GlCustomTextureDimension::D2, 1, 5).is_none());
        assert!(make_texture(&state, GlCustomTextureDimension::D2, 2, 1).is_none());
        assert!(make_texture(&state, GlCustomTextureDimension::Cube, 6, 1).is_some());
        assert!(make_texture(&state, GlCustomTextureDimension::Cube, 4, 1).is_none());
        assert!(make_texture(&state, GlCustomTextureDimension::D2Array, 3, 1).is_some());
        assert_eq!(last_call("tex_storage_3d").integers[5], 3);
        assert!(make_texture(&state, GlCustomTextureDimension::D2, 1, 0).is_none());
    }

    #[test]
    fn allocates_a_compressed_format_only_when_the_context_reports_its_family() {
        let bc7 = make_descriptor(
            GlCustomTextureDimension::D2Array,
            GlCustomTextureFormat::Bc7RgbaUnorm,
            8,
            8,
            2,
            1,
        );
        assert!(create_gl_custom_texture(&make_state(), &bc7).is_none());
        let state = make_bptc_state();
        clear_calls();
        assert!(create_gl_custom_texture(&state, &bc7).is_some());
        assert_eq!(
            last_call("tex_storage_3d").integers[2],
            i64::from(glow::COMPRESSED_RGBA_BPTC_UNORM)
        );
        let bc1 = make_descriptor(
            GlCustomTextureDimension::D2,
            GlCustomTextureFormat::Bc1RgbaUnorm,
            8,
            8,
            1,
            1,
        );
        assert!(create_gl_custom_texture(&state, &bc1).is_none());
    }
}

mod create_gl_custom_texture_descriptor {
    use super::*;

    #[test]
    fn carries_its_arguments_into_a_creatable_descriptor() {
        let state = make_state();
        let descriptor = create_gl_custom_texture_descriptor(
            GlCustomTextureDimension::D2Array,
            GlCustomTextureFormat::R8Unorm,
            8,
            4,
            3,
            2,
        );
        assert_eq!(
            descriptor,
            GlCustomTextureDescriptor {
                dimension: GlCustomTextureDimension::D2Array,
                format: GlCustomTextureFormat::R8Unorm,
                width: 8,
                height: 4,
                depth_or_array_layers: 3,
                mip_level_count: 2,
            }
        );
        assert!(create_gl_custom_texture(&state, &descriptor).is_some());
    }
}

mod create_gl_custom_texture_view {
    use super::*;

    #[test]
    fn views_a_mip_range_inside_the_texture() {
        let state = make_state();
        let texture = make_texture(&state, GlCustomTextureDimension::D2, 1, 4).unwrap();
        assert!(create_gl_custom_texture_view(&texture, 1, 3).is_some());
        assert!(create_gl_custom_texture_view(&texture, 2, 3).is_none());
        assert!(create_gl_custom_texture_view(&texture, 0, 0).is_none());
    }
}

mod destroy_gl_custom_buffer {
    use super::*;

    #[test]
    fn deletes_the_buffer_at_the_next_flush() {
        let state = make_state();
        let buffer = make_vertex_buffer(&state, 16);
        destroy_gl_custom_buffer(buffer);
        clear_calls();
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_buffers"), 1);
    }
}

mod destroy_gl_custom_render_pipeline {
    use super::*;

    #[test]
    fn keeps_its_program_until_the_pipeline_is_gone() {
        let state = make_state();
        let program = make_program(&state);
        let mut descriptor = make_pipeline_descriptor(&state, 8);
        descriptor.program = program.clone();
        flush_gl_delete_queue(&state.context_state);
        let pipeline = create_gl_custom_render_pipeline(&state, &descriptor).unwrap();
        drop(descriptor);
        destroy_gl_custom_shader_program(program);
        clear_calls();
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_program"), 0);
        destroy_gl_custom_render_pipeline(pipeline);
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_program"), 1);
    }
}

mod destroy_gl_custom_sampler {
    use super::*;

    #[test]
    fn deletes_the_sampler_at_the_next_flush() {
        let state = make_state();
        destroy_gl_custom_sampler(make_sampler(&state));
        clear_calls();
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_samplers"), 1);
    }
}

mod destroy_gl_custom_shader_program {
    use super::*;

    #[test]
    fn deletes_an_unshared_program_at_the_next_flush() {
        let state = make_state();
        destroy_gl_custom_shader_program(make_program(&state));
        clear_calls();
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_program"), 1);
    }
}

mod destroy_gl_custom_texture {
    use super::*;

    #[test]
    fn keeps_the_texture_while_a_view_holds_it() {
        let state = make_state();
        let texture = make_texture(&state, GlCustomTextureDimension::D2, 1, 1).unwrap();
        let view = create_gl_custom_texture_view(&texture, 0, 1).unwrap();
        destroy_gl_custom_texture(texture);
        clear_calls();
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_textures"), 0);
        destroy_gl_custom_texture_view(view);
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_textures"), 1);
    }
}

mod destroy_gl_custom_texture_view {
    use super::*;

    #[test]
    fn leaves_a_texture_the_caller_still_holds() {
        let state = make_state();
        let texture = make_texture(&state, GlCustomTextureDimension::D2, 1, 1).unwrap();
        destroy_gl_custom_texture_view(create_gl_custom_texture_view(&texture, 0, 1).unwrap());
        clear_calls();
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_textures"), 0);
    }
}

mod draw_gl_custom {
    use super::*;

    #[test]
    fn draws_inside_the_bound_buffers_and_folds_the_first_instance_into_offsets() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let buffer = make_vertex_buffer(&state, 24);
        let mut instanced = make_pipeline_descriptor(&state, 8);
        instanced.vertex_buffers[0].step_mode = GlCustomVertexStepMode::Instance;
        let instanced = create_gl_custom_render_pipeline(&state, &instanced).unwrap();
        with_draw(&mut state, |draw| {
            assert!(!draw_gl_custom(draw, 3, 1, 0, 0));
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(!draw_gl_custom(draw, 3, 1, 0, 0));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &buffer, 0));
            clear_calls();
            assert!(draw_gl_custom(draw, 3, 2, 0, 0));
            assert_eq!(
                last_call("draw_arrays_instanced").integers,
                vec![i64::from(glow::TRIANGLES), 0, 3, 2]
            );
            assert!(!draw_gl_custom(draw, 4, 1, 0, 0));
            assert!(set_gl_custom_draw_pipeline(draw, &instanced));
            clear_calls();
            assert!(draw_gl_custom(draw, 3, 1, 0, 2));
            let pointer = last_call("vertex_attrib_pointer");
            assert_eq!(*pointer.integers.last().unwrap(), 16);
            assert!(!draw_gl_custom(draw, 3, 1, 0, 3));
        });
    }

    #[test]
    fn restores_the_bindings_outside_the_bracket_and_deletes_its_vertex_array() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        let uniforms =
            create_gl_custom_buffer(&state, 256, code(GL_CUSTOM_BUFFER_USAGE, "UNIFORM")).unwrap();
        let texture = make_texture(&state, GlCustomTextureDimension::D2, 1, 1).unwrap();
        let view = create_gl_custom_texture_view(&texture, 0, 1).unwrap();
        let sampler = make_sampler(&state);
        clear_calls();
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert!(set_gl_custom_draw_uniform_buffer(draw, 2, &uniforms, 0, 64));
            assert!(set_gl_custom_draw_texture(draw, 3, &view, &sampler));
            assert!(set_gl_custom_draw_viewport(
                draw, 0.0, 0.0, 4.0, 4.0, 0.25, 0.75
            ));
            assert!(set_gl_custom_draw_blend_constant(
                draw, 0.5, 0.25, 1.0, 0.75
            ));
            assert!(draw_gl_custom(draw, 3, 1, 0, 0));
        });
        assert_eq!(last_call("bind_sampler").integers, vec![3, 0]);
        assert_eq!(last_call("blend_color").floats, vec![0.0, 0.0, 0.0, 0.0]);
        assert_eq!(
            last_call("bind_buffer_base").integers,
            vec![i64::from(glow::UNIFORM_BUFFER), 2, 0]
        );
        assert_eq!(last_call("depth_range_f").floats, vec![0.0, 1.0]);
        clear_calls();
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_vertex_arrays"), 1);
    }

    #[test]
    fn leaves_the_depth_range_and_blend_constant_alone_when_the_draw_did_not_set_them() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        clear_calls();
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert!(draw_gl_custom(draw, 3, 1, 0, 0));
        });
        assert_eq!(calls_named("depth_range_f"), 0);
        assert_eq!(calls_named("blend_color"), 0);
    }
}

mod draw_gl_custom_batch {
    use super::*;

    #[test]
    fn draws_every_range_or_none_when_one_is_refused() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        with_draw(&mut state, |draw| {
            assert!(!draw_gl_custom_batch(draw, &[range(3, 0)], &[]));
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            clear_calls();
            assert!(draw_gl_custom_batch(draw, &[range(3, 0), range(2, 1)], &[]));
            let draws: Vec<Vec<i64>> = calls_with("draw_arrays_instanced")
                .iter()
                .map(|call| call.integers.clone())
                .collect();
            assert_eq!(
                draws,
                vec![
                    vec![i64::from(glow::TRIANGLES), 0, 3, 1],
                    vec![i64::from(glow::TRIANGLES), 1, 2, 1]
                ]
            );
            clear_calls();
            assert!(!draw_gl_custom_batch(
                draw,
                &[range(3, 0), range(3, 1)],
                &[]
            ));
            assert_eq!(calls_named("draw_arrays_instanced"), 0);
            assert!(draw_gl_custom_batch(draw, &[], &[]));
            assert_eq!(calls_named("draw_arrays_instanced"), 0);
        });
    }

    #[test]
    fn rebinds_each_uniform_buffer_at_each_ranges_dynamic_offset() {
        let mut state = make_state();
        set_integer(glow::UNIFORM_BUFFER_OFFSET_ALIGNMENT, 256);
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        let uniforms =
            create_gl_custom_buffer(&state, 1024, code(GL_CUSTOM_BUFFER_USAGE, "UNIFORM")).unwrap();
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert!(set_gl_custom_draw_uniform_buffer(
                draw, 3, &uniforms, 256, 64
            ));
            assert!(set_gl_custom_draw_uniform_buffer(draw, 1, &uniforms, 0, 64));
            let ranges = [range(3, 0), range(3, 0)];
            clear_calls();
            // Offsets follow ascending binding order: binding 1, then binding 3, per range.
            assert!(draw_gl_custom_batch(draw, &ranges, &[0, 0, 256, 512]));
            let rebinds: Vec<(i64, i64)> = calls_with("bind_buffer_range")
                .iter()
                .map(|call| (call.integers[1], call.integers[3]))
                .collect();
            assert_eq!(rebinds, vec![(1, 0), (3, 256), (1, 256), (3, 768)]);
            clear_calls();
            assert!(!draw_gl_custom_batch(draw, &ranges, &[0, 0, 100, 0]));
            assert!(!draw_gl_custom_batch(draw, &ranges, &[0, 0, 0, 768]));
            assert!(!draw_gl_custom_batch(draw, &ranges, &[0, 0]));
            assert_eq!(calls_named("draw_arrays_instanced"), 0);
        });
    }
}

mod draw_gl_custom_indexed {
    use super::*;

    #[test]
    fn checks_every_index_against_the_vertex_buffers() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        let indices =
            create_gl_custom_buffer(&state, 8, code(GL_CUSTOM_BUFFER_USAGE, "INDEX")).unwrap();
        let in_range: Vec<u8> = [0u16, 1, 2, 0]
            .iter()
            .flat_map(|index| index.to_ne_bytes())
            .collect();
        assert!(write_gl_custom_buffer(&state, &indices, 0, &in_range));
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert!(!draw_gl_custom_indexed(draw, 3, 1, 0, 0, 0));
            assert!(set_gl_custom_draw_index_buffer(
                draw,
                &indices,
                GlCustomIndexFormat::Uint16,
                0
            ));
            clear_calls();
            assert!(draw_gl_custom_indexed(draw, 3, 1, 1, 0, 0));
            let call = last_call("draw_elements_instanced");
            assert_eq!(
                call.integers[..3],
                [
                    i64::from(glow::TRIANGLES),
                    3,
                    i64::from(glow::UNSIGNED_SHORT)
                ]
            );
            assert!(!draw_gl_custom_indexed(draw, 3, 1, 0, 1, 0));
            assert!(!draw_gl_custom_indexed(draw, 3, 1, 0, -1, 0));
            assert!(!draw_gl_custom_indexed(draw, 4, 1, 1, 0, 0));
        });
        let out_of_range: Vec<u8> = [0u16, 1, 3, 0]
            .iter()
            .flat_map(|index| index.to_ne_bytes())
            .collect();
        assert!(write_gl_custom_buffer(&state, &indices, 0, &out_of_range));
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert!(set_gl_custom_draw_index_buffer(
                draw,
                &indices,
                GlCustomIndexFormat::Uint16,
                0
            ));
            assert!(!draw_gl_custom_indexed(draw, 3, 1, 0, 0, 0));
        });
    }
}

mod draw_gl_custom_indexed_batch {
    use super::*;

    #[test]
    fn checks_each_ranges_indices_and_needs_an_index_buffer() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        let indices = make_index_buffer(&state);
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert!(!draw_gl_custom_indexed_batch(
                draw,
                &[indexed_range(3, 0, 0)],
                &[]
            ));
            assert!(set_gl_custom_draw_index_buffer(
                draw,
                &indices,
                GlCustomIndexFormat::Uint16,
                0
            ));
            clear_calls();
            assert!(draw_gl_custom_indexed_batch(
                draw,
                &[indexed_range(3, 0, 0), indexed_range(3, 1, 0)],
                &[]
            ));
            assert_eq!(calls_named("draw_elements_instanced"), 2);
            clear_calls();
            // Base vertex 1 makes index 2 read vertex 3, past the 3-vertex buffer.
            assert!(!draw_gl_custom_indexed_batch(
                draw,
                &[indexed_range(3, 0, 0), indexed_range(3, 0, 1)],
                &[]
            ));
            assert_eq!(calls_named("draw_elements_instanced"), 0);
        });
    }
}

mod explain_gl_custom_draw_batch {
    use super::*;

    #[test]
    fn names_the_first_refused_range_or_range_zero_for_the_whole_batch() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        with_draw(&mut state, |draw| {
            assert_eq!(explain_gl_custom_draw_batch(draw, &[range(3, 0)], &[]), 0);
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert_eq!(explain_gl_custom_draw_batch(draw, &[], &[]), -1);
            assert_eq!(
                explain_gl_custom_draw_batch(draw, &[range(3, 0), range(1, 2)], &[]),
                -1
            );
            assert_eq!(
                explain_gl_custom_draw_batch(draw, &[range(3, 0), range(1, 2), range(2, 2)], &[]),
                2
            );
            assert_eq!(explain_gl_custom_draw_batch(draw, &[range(3, 0)], &[0]), 0);
        });
    }
}

mod explain_gl_custom_indexed_draw_batch {
    use super::*;

    #[test]
    fn names_the_first_range_whose_indices_read_out_of_range() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        let indices = make_index_buffer(&state);
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert_eq!(
                explain_gl_custom_indexed_draw_batch(draw, &[indexed_range(3, 0, 0)], &[]),
                0
            );
            assert!(set_gl_custom_draw_index_buffer(
                draw,
                &indices,
                GlCustomIndexFormat::Uint16,
                0
            ));
            assert_eq!(
                explain_gl_custom_indexed_draw_batch(
                    draw,
                    &[
                        indexed_range(3, 0, 0),
                        indexed_range(2, 2, 0),
                        indexed_range(3, 1, 1)
                    ],
                    &[]
                ),
                2
            );
        });
    }
}

mod explain_gl_custom_sampler_lod_bias {
    use super::*;

    #[test]
    fn reports_zero_available_another_finite_bias_unsupported_and_nan_invalid() {
        assert_eq!(explain_gl_custom_sampler_lod_bias(0.0), "available");
        assert_eq!(explain_gl_custom_sampler_lod_bias(-0.5), "unsupported");
        assert_eq!(explain_gl_custom_sampler_lod_bias(f32::NAN), "invalid");
        assert_eq!(explain_gl_custom_sampler_lod_bias(f32::INFINITY), "invalid");
    }
}

mod explain_gl_custom_shader_program {
    use super::*;

    #[test]
    fn reports_the_build_log_only_when_the_sources_fail() {
        let state = make_state();
        assert_eq!(
            explain_gl_custom_shader_program(&state, VERTEX, FRAGMENT),
            None
        );
        set_shader_compile(false);
        assert!(explain_gl_custom_shader_program(&state, VERTEX, FRAGMENT).is_some());
    }
}

mod explain_gl_custom_texture {
    use super::*;

    fn status(
        state: &GlRenderState,
        descriptor: GlCustomTextureDescriptor,
    ) -> GlCustomTextureStatus {
        return explain_gl_custom_texture(state, &descriptor).status;
    }

    #[test]
    fn reports_the_first_rule_a_descriptor_breaks() {
        let state = make_state();
        let d2 = GlCustomTextureDimension::D2;
        let rgba = GlCustomTextureFormat::Rgba8Unorm;
        let bc1 = GlCustomTextureFormat::Bc1RgbaUnorm;
        assert_eq!(
            status(&state, make_descriptor(d2, rgba, 8, 8, 1, 4)),
            GlCustomTextureStatus::Creatable
        );
        assert_eq!(
            status(&state, make_descriptor(d2, rgba, 8, 8, 2, 1)),
            GlCustomTextureStatus::InvalidShape
        );
        assert_eq!(
            status(
                &state,
                make_descriptor(GlCustomTextureDimension::Cube, rgba, 8, 4, 6, 1)
            ),
            GlCustomTextureStatus::InvalidShape
        );
        assert_eq!(
            status(&state, make_descriptor(d2, rgba, 0, 8, 1, 1)),
            GlCustomTextureStatus::InvalidExtent
        );
        assert_eq!(
            status(&state, make_descriptor(d2, rgba, 8, 8, 1, 5)),
            GlCustomTextureStatus::InvalidMipLevelCount
        );
        assert_eq!(
            status(
                &state,
                make_descriptor(GlCustomTextureDimension::D3, bc1, 8, 8, 2, 1)
            ),
            GlCustomTextureStatus::CompressedDimension
        );
        assert_eq!(
            status(&state, make_descriptor(d2, bc1, 6, 8, 1, 1)),
            GlCustomTextureStatus::UnalignedCompressedExtent
        );
        assert_eq!(
            status(
                &state,
                make_descriptor(d2, GlCustomTextureFormat::Astc5x4Unorm, 10, 8, 1, 1)
            ),
            GlCustomTextureStatus::MissingCompression
        );
        assert_eq!(
            status(
                &state,
                make_descriptor(d2, GlCustomTextureFormat::Astc5x4Unorm, 8, 8, 1, 1)
            ),
            GlCustomTextureStatus::UnalignedCompressedExtent
        );
        assert_eq!(
            status(
                &state,
                make_descriptor(d2, GlCustomTextureFormat::Depth24Plus, 8, 8, 1, 1)
            ),
            GlCustomTextureStatus::AttachmentOnlyFormat
        );
    }

    #[test]
    fn names_the_compression_family_a_missing_format_needs() {
        let state = make_bptc_state();
        let d2 = GlCustomTextureDimension::D2;
        let explain =
            |format| explain_gl_custom_texture(&state, &make_descriptor(d2, format, 8, 8, 1, 1));
        for (format, family) in [
            (
                GlCustomTextureFormat::Bc1RgbaUnormSrgb,
                GlCustomTextureCompression::S3tc,
            ),
            (
                GlCustomTextureFormat::Bc5RgSnorm,
                GlCustomTextureCompression::Rgtc,
            ),
            (
                GlCustomTextureFormat::EacR11Unorm,
                GlCustomTextureCompression::Etc,
            ),
            (
                GlCustomTextureFormat::Astc8x8UnormSrgb,
                GlCustomTextureCompression::Astc,
            ),
        ] {
            let explanation = explain(format);
            assert_eq!(
                explanation.status,
                GlCustomTextureStatus::MissingCompression
            );
            assert_eq!(explanation.missing_compression, family);
        }
        let creatable = explain(GlCustomTextureFormat::Bc6hRgbUfloat);
        assert_eq!(creatable.status, GlCustomTextureStatus::Creatable);
        assert_eq!(
            creatable.missing_compression,
            GlCustomTextureCompression::None
        );
    }
}

mod generate_gl_custom_texture_mipmaps {
    use super::*;

    #[test]
    fn needs_the_full_chain_and_a_filterable_format() {
        let state = make_state();
        let full = make_texture(&state, GlCustomTextureDimension::D2, 1, 4).unwrap();
        clear_calls();
        assert!(generate_gl_custom_texture_mipmaps(&state, &full));
        assert_eq!(calls_named("generate_mipmap"), 1);
        let partial = make_texture(&state, GlCustomTextureDimension::D2, 1, 2).unwrap();
        assert!(!generate_gl_custom_texture_mipmaps(&state, &partial));
        let single = make_texture(&state, GlCustomTextureDimension::D2, 1, 1).unwrap();
        assert!(generate_gl_custom_texture_mipmaps(&state, &single));
    }

    #[test]
    fn refuses_a_compressed_format() {
        let state = make_bptc_state();
        let descriptor = make_descriptor(
            GlCustomTextureDimension::D2,
            GlCustomTextureFormat::Bc7RgbaUnorm,
            8,
            8,
            1,
            4,
        );
        let texture = create_gl_custom_texture(&state, &descriptor).unwrap();
        clear_calls();
        assert!(!generate_gl_custom_texture_mipmaps(&state, &texture));
        assert_eq!(calls_named("generate_mipmap"), 0);
    }
}

mod get_gl_custom_texture_descriptor {
    use super::*;

    #[test]
    fn returns_the_creation_descriptor() {
        let state = make_state();
        let texture = make_texture(&state, GlCustomTextureDimension::D2Array, 3, 2).unwrap();
        let descriptor = get_gl_custom_texture_descriptor(&texture);
        assert_eq!(descriptor.depth_or_array_layers, 3);
        assert_eq!(descriptor.mip_level_count, 2);
    }
}

mod get_gl_custom_texture_sample_count {
    use super::*;

    #[test]
    fn reports_one_for_a_sampled_texture() {
        let state = make_state();
        let texture = make_texture(&state, GlCustomTextureDimension::D2, 1, 1).unwrap();
        assert_eq!(get_gl_custom_texture_sample_count(&texture), 1);
    }
}

mod read_gl_custom_texture {
    use super::*;

    #[test]
    fn reads_each_layer_through_rgba_and_packs_narrow_formats() {
        let state = make_state();
        let cube = create_gl_custom_texture(
            &state,
            &make_descriptor(
                GlCustomTextureDimension::Cube,
                GlCustomTextureFormat::Rg8Unorm,
                8,
                8,
                6,
                2,
            ),
        )
        .unwrap();
        clear_calls();
        let mut bytes = vec![9u8; 4 * 2 * 2 * 2];
        assert!(read_gl_custom_texture(
            &state, &cube, 1, 0, 2, 3, 4, 2, 2, &mut bytes
        ));
        assert!(bytes.iter().all(|byte| *byte == 0));
        let faces: Vec<i64> = calls_with("framebuffer_texture_2d")
            .iter()
            .map(|call| call.integers[2])
            .collect();
        assert_eq!(
            faces,
            vec![
                i64::from(glow::TEXTURE_CUBE_MAP_POSITIVE_X + 3),
                i64::from(glow::TEXTURE_CUBE_MAP_POSITIVE_X + 4)
            ]
        );
        assert_eq!(
            last_call("read_pixels").integers[..6],
            [
                0,
                2,
                4,
                2,
                i64::from(glow::RGBA),
                i64::from(glow::UNSIGNED_BYTE)
            ]
        );
        let half =
            create_gl_attachment_texture(&state, 4, 4, GlCustomTextureFormat::Rgba16Float, 1)
                .unwrap();
        let mut half_bytes = vec![0u8; 4 * 4 * 8];
        assert!(read_gl_custom_texture(
            &state,
            &half,
            0,
            0,
            0,
            0,
            4,
            4,
            1,
            &mut half_bytes
        ));
        assert_eq!(last_call("read_pixels").integers[5], i64::from(glow::FLOAT));
    }

    #[test]
    fn refuses_unreadable_textures_regions_outside_the_level_and_short_buffers() {
        let state = make_bptc_state();
        let color =
            create_gl_attachment_texture(&state, 8, 4, GlCustomTextureFormat::Rgba8Unorm, 1)
                .unwrap();
        let depth =
            create_gl_attachment_texture(&state, 8, 4, GlCustomTextureFormat::Depth24Plus, 1)
                .unwrap();
        let multisampled =
            create_gl_attachment_texture(&state, 8, 4, GlCustomTextureFormat::Rgba8Unorm, 4)
                .unwrap();
        let compressed = create_gl_custom_texture(
            &state,
            &make_descriptor(
                GlCustomTextureDimension::D2,
                GlCustomTextureFormat::Bc7RgbaUnorm,
                8,
                4,
                1,
                1,
            ),
        )
        .unwrap();
        let mut bytes = vec![0u8; 128];
        let read = |texture, width, bytes: &mut [u8]| {
            read_gl_custom_texture(&state, texture, 0, 0, 0, 0, width, 4, 1, bytes)
        };
        assert!(read(&color, 8, &mut bytes));
        assert!(!read(&color, 9, &mut bytes));
        assert!(!read(&color, 8, &mut bytes[..127]));
        assert!(!read(&depth, 8, &mut bytes));
        assert!(!read(&multisampled, 8, &mut bytes));
        assert!(!read(&compressed, 8, &mut bytes));
    }
}

mod set_gl_custom_draw_blend_constant {
    use super::*;

    #[test]
    fn sets_a_finite_constant_and_refuses_a_non_finite_channel() {
        let mut state = make_state();
        with_draw(&mut state, |draw| {
            clear_calls();
            assert!(set_gl_custom_draw_blend_constant(
                draw, 0.5, 0.25, 1.0, 0.75
            ));
            assert_eq!(last_call("blend_color").floats, vec![0.5, 0.25, 1.0, 0.75]);
            clear_calls();
            assert!(!set_gl_custom_draw_blend_constant(
                draw,
                f32::NAN,
                0.0,
                0.0,
                1.0
            ));
            assert!(!set_gl_custom_draw_blend_constant(
                draw,
                0.0,
                0.0,
                f32::INFINITY,
                1.0
            ));
            assert_eq!(calls_named("blend_color"), 0);
        });
    }
}

mod set_gl_custom_draw_index_buffer {
    use super::*;

    #[test]
    fn needs_index_usage_and_an_aligned_offset() {
        let mut state = make_state();
        let indices =
            create_gl_custom_buffer(&state, 8, code(GL_CUSTOM_BUFFER_USAGE, "INDEX")).unwrap();
        let vertices = make_vertex_buffer(&state, 8);
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_index_buffer(
                draw,
                &indices,
                GlCustomIndexFormat::Uint16,
                2
            ));
            assert!(!set_gl_custom_draw_index_buffer(
                draw,
                &indices,
                GlCustomIndexFormat::Uint32,
                2
            ));
            assert!(!set_gl_custom_draw_index_buffer(
                draw,
                &indices,
                GlCustomIndexFormat::Uint16,
                8
            ));
            assert!(!set_gl_custom_draw_index_buffer(
                draw,
                &vertices,
                GlCustomIndexFormat::Uint16,
                0
            ));
        });
    }
}

mod set_gl_custom_draw_pipeline {
    use super::*;

    #[test]
    fn applies_separate_colour_and_alpha_blending_and_the_write_mask() {
        let mut state = make_state();
        let mut descriptor = make_pipeline_descriptor(&state, 8);
        descriptor.blend = Some(GlCustomBlendState {
            color: GlCustomBlendComponent {
                src_factor: GlCustomBlendFactor::SrcAlpha,
                dst_factor: GlCustomBlendFactor::OneMinusSrcAlpha,
                operation: GlCustomBlendOperation::Add,
            },
            alpha: GlCustomBlendComponent {
                src_factor: GlCustomBlendFactor::One,
                dst_factor: GlCustomBlendFactor::One,
                operation: GlCustomBlendOperation::Max,
            },
        });
        descriptor.color_write_mask = 5;
        descriptor.uniform_blocks.push(("Block".to_string(), 3));
        let pipeline = create_gl_custom_render_pipeline(&state, &descriptor).unwrap();
        with_draw(&mut state, |draw| {
            clear_calls();
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert_eq!(
                last_call("blend_func_separate").integers,
                vec![
                    i64::from(glow::SRC_ALPHA),
                    i64::from(glow::ONE_MINUS_SRC_ALPHA),
                    i64::from(glow::ONE),
                    i64::from(glow::ONE),
                ]
            );
            assert_eq!(
                last_call("blend_equation_separate").integers,
                vec![i64::from(glow::FUNC_ADD), i64::from(glow::MAX)]
            );
            assert_eq!(last_call("color_mask").integers, vec![1, 0, 1, 0]);
            assert_eq!(last_call("uniform_block_binding").integers[2], 3);
        });
    }

    #[test]
    fn sets_a_stencil_pipeline_only_on_a_caller_stencil_target() {
        let mut state = make_state();
        let stencil = make_stencil_pipeline(&state);
        let plain = make_pipeline(&state, 8);
        with_draw(&mut state, |draw| {
            assert!(!set_gl_custom_draw_pipeline(draw, &stencil));
        });
        with_caller_target_draw(&mut state, GlCustomTextureFormat::Depth24Plus, |draw| {
            assert!(!set_gl_custom_draw_pipeline(draw, &stencil));
        });
        with_caller_target_draw(
            &mut state,
            GlCustomTextureFormat::Depth24PlusStencil8,
            |draw| {
                clear_calls();
                assert!(set_gl_custom_draw_pipeline(draw, &stencil));
                let funcs = calls_with("stencil_func_separate");
                assert_eq!(funcs.len(), 2);
                assert_eq!(funcs[0].integers[1], i64::from(glow::ALWAYS));
                assert_eq!(
                    last_call("stencil_op_separate").integers[3],
                    i64::from(glow::REPLACE)
                );
                assert_eq!(last_call("stencil_mask_separate").integers[1], 0xff);
                clear_calls();
                assert!(set_gl_custom_draw_pipeline(draw, &plain));
                assert!(
                    calls_with("disable")
                        .iter()
                        .any(|call| call.integers[0] == i64::from(glow::STENCIL_TEST))
                );
            },
        );
    }
}

mod set_gl_custom_draw_scissor_rect {
    use super::*;

    #[test]
    fn flips_a_top_left_rectangle_inside_the_target() {
        let mut state = make_state();
        with_draw(&mut state, |draw| {
            clear_calls();
            assert!(set_gl_custom_draw_scissor_rect(draw, 2, 3, 4, 5));
            assert_eq!(last_call("scissor").integers, vec![2, 4, 4, 5]);
            assert!(!set_gl_custom_draw_scissor_rect(draw, 14, 0, 4, 1));
            assert!(!set_gl_custom_draw_scissor_rect(draw, 0, 10, 1, 4));
        });
    }
}

mod set_gl_custom_draw_stencil_reference {
    use super::*;

    #[test]
    fn sets_a_reference_only_on_a_caller_stencil_target() {
        let mut state = make_state();
        let stencil = make_stencil_pipeline(&state);
        with_draw(&mut state, |draw| {
            assert!(!set_gl_custom_draw_stencil_reference(draw, 1));
        });
        with_caller_target_draw(
            &mut state,
            GlCustomTextureFormat::Depth24PlusStencil8,
            |draw| {
                assert!(set_gl_custom_draw_pipeline(draw, &stencil));
                clear_calls();
                assert!(set_gl_custom_draw_stencil_reference(draw, 7));
                assert_eq!(last_call("stencil_func_separate").integers[2], 7);
                assert!(!set_gl_custom_draw_stencil_reference(draw, 256));
            },
        );
    }
}

mod set_gl_custom_draw_texture {
    use super::*;

    #[test]
    fn binds_the_view_level_range_and_sampler_and_restores_other_targets() {
        let mut state = make_state();
        let texture = make_texture(&state, GlCustomTextureDimension::D2Array, 2, 3).unwrap();
        let view = create_gl_custom_texture_view(&texture, 1, 2).unwrap();
        let sampler = make_sampler(&state);
        set_integer(glow::MAX_COMBINED_TEXTURE_IMAGE_UNITS, 8);
        with_draw(&mut state, |draw| {
            clear_calls();
            assert!(set_gl_custom_draw_texture(draw, 1, &view, &sampler));
            let levels: Vec<_> = calls_with("tex_parameter_i")
                .iter()
                .map(|call| (call.integers[1], call.integers[2]))
                .collect();
            assert!(levels.contains(&(i64::from(glow::TEXTURE_BASE_LEVEL), 1)));
            assert!(levels.contains(&(i64::from(glow::TEXTURE_MAX_LEVEL), 2)));
            assert_eq!(last_call("bind_sampler").integers[0], 1);
            assert!(!set_gl_custom_draw_texture(draw, 8, &view, &sampler));
        });
        let arrays: Vec<_> = calls_with("bind_texture")
            .into_iter()
            .filter(|call| call.integers[0] == i64::from(glow::TEXTURE_2D_ARRAY))
            .collect();
        assert_eq!(arrays.last().unwrap().integers[1], 0);
    }
}

mod set_gl_custom_draw_uniform_buffer {
    use super::*;

    #[test]
    fn binds_an_aligned_range_of_a_uniform_buffer() {
        let mut state = make_state();
        let uniforms =
            create_gl_custom_buffer(&state, 512, code(GL_CUSTOM_BUFFER_USAGE, "UNIFORM")).unwrap();
        let vertices = make_vertex_buffer(&state, 512);
        with_draw(&mut state, |draw| {
            clear_calls();
            assert!(set_gl_custom_draw_uniform_buffer(
                draw, 1, &uniforms, 256, 64
            ));
            assert_eq!(
                last_call("bind_buffer_range").integers[1..],
                [1, last_call("bind_buffer_range").integers[2], 256, 64]
            );
            assert!(!set_gl_custom_draw_uniform_buffer(
                draw, 1, &uniforms, 128, 64
            ));
            assert!(!set_gl_custom_draw_uniform_buffer(
                draw, 1, &uniforms, 256, 512
            ));
            assert!(!set_gl_custom_draw_uniform_buffer(
                draw, 24, &uniforms, 0, 64
            ));
            assert!(!set_gl_custom_draw_uniform_buffer(
                draw, 1, &vertices, 0, 64
            ));
        });
    }
}

mod set_gl_custom_draw_vertex_buffer {
    use super::*;

    #[test]
    fn needs_vertex_usage_an_aligned_offset_and_a_slot_under_the_limit() {
        let mut state = make_state();
        let vertices = make_vertex_buffer(&state, 16);
        let uniforms =
            create_gl_custom_buffer(&state, 16, code(GL_CUSTOM_BUFFER_USAGE, "UNIFORM")).unwrap();
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_vertex_buffer(draw, 1, &vertices, 4));
            assert!(!set_gl_custom_draw_vertex_buffer(draw, 1, &vertices, 2));
            assert!(!set_gl_custom_draw_vertex_buffer(draw, 16, &vertices, 0));
            assert!(!set_gl_custom_draw_vertex_buffer(draw, 0, &uniforms, 0));
        });
    }
}

mod set_gl_custom_draw_viewport {
    use super::*;

    #[test]
    fn flips_the_viewport_and_sets_a_valid_depth_range() {
        let mut state = make_state();
        with_draw(&mut state, |draw| {
            clear_calls();
            assert!(set_gl_custom_draw_viewport(
                draw, 1.0, 2.0, 8.0, 6.0, 0.25, 0.75
            ));
            assert_eq!(last_call("viewport").integers, vec![1, 4, 8, 6]);
            assert_eq!(last_call("depth_range_f").floats, vec![0.25, 0.75]);
            assert!(!set_gl_custom_draw_viewport(
                draw, 0.0, 0.0, 8.0, 6.0, 0.75, 0.25
            ));
            assert!(!set_gl_custom_draw_viewport(
                draw, 0.0, 0.0, 0.0, 6.0, 0.0, 1.0
            ));
        });
    }
}

mod set_gl_custom_render_pipeline_blend {
    use super::*;

    #[test]
    fn sets_separate_colour_and_alpha_components() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(set_gl_custom_render_pipeline_blend(
            &mut descriptor,
            GlCustomBlendFactor::SrcAlpha,
            GlCustomBlendFactor::OneMinusSrcAlpha,
            GlCustomBlendOperation::Add,
            GlCustomBlendFactor::One,
            GlCustomBlendFactor::One,
            GlCustomBlendOperation::Max,
        ));
        assert_eq!(
            descriptor.blend,
            Some(GlCustomBlendState {
                color: GlCustomBlendComponent {
                    src_factor: GlCustomBlendFactor::SrcAlpha,
                    dst_factor: GlCustomBlendFactor::OneMinusSrcAlpha,
                    operation: GlCustomBlendOperation::Add,
                },
                alpha: GlCustomBlendComponent {
                    src_factor: GlCustomBlendFactor::One,
                    dst_factor: GlCustomBlendFactor::One,
                    operation: GlCustomBlendOperation::Max,
                },
            })
        );
    }

    #[test]
    fn refuses_a_min_or_max_operation_with_factors_other_than_one() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(!set_gl_custom_render_pipeline_blend(
            &mut descriptor,
            GlCustomBlendFactor::One,
            GlCustomBlendFactor::One,
            GlCustomBlendOperation::Add,
            GlCustomBlendFactor::SrcAlpha,
            GlCustomBlendFactor::One,
            GlCustomBlendOperation::Min,
        ));
        assert_eq!(descriptor.blend, None);
    }
}

mod set_gl_custom_render_pipeline_color_write_mask {
    use super::*;

    #[test]
    fn sets_known_channel_bits_and_refuses_others() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(set_gl_custom_render_pipeline_color_write_mask(
            &mut descriptor,
            5
        ));
        assert_eq!(descriptor.color_write_mask, 5);
        assert!(!set_gl_custom_render_pipeline_color_write_mask(
            &mut descriptor,
            16
        ));
        assert_eq!(descriptor.color_write_mask, 5);
    }
}

mod set_gl_custom_render_pipeline_depth {
    use super::*;

    #[test]
    fn sets_the_depth_write_and_compare_function() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(set_gl_custom_render_pipeline_depth(
            &mut descriptor,
            true,
            GlCustomCompareFunction::LessEqual
        ));
        assert!(descriptor.depth_write);
        assert_eq!(descriptor.depth_compare, GlCustomCompareFunction::LessEqual);
    }
}

mod set_gl_custom_render_pipeline_primitive {
    use super::*;

    #[test]
    fn sets_the_topology_cull_mode_and_front_face() {
        let state = make_state();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&make_program(&state));
        assert!(set_gl_custom_render_pipeline_primitive(
            &mut descriptor,
            GlCustomPrimitiveTopology::LineStrip,
            GlCustomCullMode::Back,
            GlCustomFrontFace::Cw
        ));
        assert_eq!(descriptor.topology, GlCustomPrimitiveTopology::LineStrip);
        assert_eq!(descriptor.cull_mode, GlCustomCullMode::Back);
        assert_eq!(descriptor.front_face, GlCustomFrontFace::Cw);
    }
}

mod set_gl_custom_render_pipeline_stencil_face {
    use super::*;

    #[test]
    fn sets_the_front_back_or_both_faces() {
        let state = make_state();
        let mut descriptor = make_pipeline_descriptor(&state, 8);
        assert!(set_gl_custom_render_pipeline_stencil_face(
            &mut descriptor,
            GlCustomStencilFace::Back,
            GlCustomCompareFunction::Equal,
            GlCustomStencilOperation::Zero,
            GlCustomStencilOperation::Invert,
            GlCustomStencilOperation::IncrementWrap,
        ));
        assert_eq!(
            descriptor.stencil_front.compare,
            GlCustomCompareFunction::Always
        );
        assert_eq!(
            descriptor.stencil_back.compare,
            GlCustomCompareFunction::Equal
        );
        assert_eq!(
            descriptor.stencil_back.pass_operation,
            GlCustomStencilOperation::IncrementWrap
        );
        assert!(set_gl_custom_render_pipeline_stencil_face(
            &mut descriptor,
            GlCustomStencilFace::Both,
            GlCustomCompareFunction::Less,
            GlCustomStencilOperation::Keep,
            GlCustomStencilOperation::Keep,
            GlCustomStencilOperation::Keep,
        ));
        assert_eq!(descriptor.stencil_front, descriptor.stencil_back);
    }
}

mod set_gl_custom_render_pipeline_stencil_masks {
    use super::*;

    #[test]
    fn sets_eight_bit_masks_and_refuses_wider_ones() {
        let state = make_state();
        let mut descriptor = make_pipeline_descriptor(&state, 8);
        assert_eq!(descriptor.stencil_read_mask, 0xff);
        assert_eq!(descriptor.stencil_write_mask, 0);
        assert!(set_gl_custom_render_pipeline_stencil_masks(
            &mut descriptor,
            0x0f,
            0xf0
        ));
        assert!(!set_gl_custom_render_pipeline_stencil_masks(
            &mut descriptor,
            0x100,
            0
        ));
        assert_eq!(
            (descriptor.stencil_read_mask, descriptor.stencil_write_mask),
            (0x0f, 0xf0)
        );
    }
}

mod set_gl_custom_sampler_descriptor_address_modes {
    use super::*;

    #[test]
    fn sets_each_axis() {
        let mut descriptor = create_gl_custom_sampler_descriptor(
            GlCustomFilterMode::Linear,
            GlCustomAddressMode::Repeat,
        );
        assert!(set_gl_custom_sampler_descriptor_address_modes(
            &mut descriptor,
            GlCustomAddressMode::ClampToEdge,
            GlCustomAddressMode::MirrorRepeat,
            GlCustomAddressMode::Repeat
        ));
        assert_eq!(descriptor.address_mode_u, GlCustomAddressMode::ClampToEdge);
        assert_eq!(descriptor.address_mode_v, GlCustomAddressMode::MirrorRepeat);
        assert_eq!(descriptor.address_mode_w, GlCustomAddressMode::Repeat);
    }
}

mod set_gl_custom_sampler_descriptor_filters {
    use super::*;

    #[test]
    fn sets_each_filter() {
        let mut descriptor = create_gl_custom_sampler_descriptor(
            GlCustomFilterMode::Linear,
            GlCustomAddressMode::Repeat,
        );
        assert!(set_gl_custom_sampler_descriptor_filters(
            &mut descriptor,
            GlCustomFilterMode::Nearest,
            GlCustomFilterMode::Linear,
            GlCustomFilterMode::Nearest
        ));
        assert_eq!(descriptor.mag_filter, GlCustomFilterMode::Nearest);
        assert_eq!(descriptor.min_filter, GlCustomFilterMode::Linear);
        assert_eq!(descriptor.mipmap_filter, GlCustomFilterMode::Nearest);
    }
}

mod set_gl_custom_sampler_descriptor_lod_bias {
    use super::*;

    #[test]
    fn accepts_only_zero() {
        let mut descriptor = create_gl_custom_sampler_descriptor(
            GlCustomFilterMode::Linear,
            GlCustomAddressMode::Repeat,
        );
        let before = descriptor;
        assert!(set_gl_custom_sampler_descriptor_lod_bias(
            &mut descriptor,
            0.0
        ));
        assert!(!set_gl_custom_sampler_descriptor_lod_bias(
            &mut descriptor,
            0.5
        ));
        assert_eq!(descriptor, before);
    }
}

mod set_gl_custom_sampler_descriptor_lod_clamps {
    use super::*;

    #[test]
    fn sets_a_valid_range_and_refuses_an_invalid_one() {
        let mut descriptor = create_gl_custom_sampler_descriptor(
            GlCustomFilterMode::Linear,
            GlCustomAddressMode::Repeat,
        );
        assert!(set_gl_custom_sampler_descriptor_lod_clamps(
            &mut descriptor,
            1.0,
            f32::INFINITY
        ));
        assert!(!set_gl_custom_sampler_descriptor_lod_clamps(
            &mut descriptor,
            -1.0,
            2.0
        ));
        assert!(!set_gl_custom_sampler_descriptor_lod_clamps(
            &mut descriptor,
            2.0,
            1.0
        ));
        assert!(!set_gl_custom_sampler_descriptor_lod_clamps(
            &mut descriptor,
            0.0,
            f32::NAN
        ));
        assert_eq!(descriptor.lod_min_clamp, 1.0);
        assert_eq!(descriptor.lod_max_clamp, f32::INFINITY);
    }
}

mod set_gl_custom_sampler_descriptor_max_anisotropy {
    use super::*;

    #[test]
    fn sets_one_to_sixteen() {
        let mut descriptor = create_gl_custom_sampler_descriptor(
            GlCustomFilterMode::Linear,
            GlCustomAddressMode::Repeat,
        );
        assert!(set_gl_custom_sampler_descriptor_max_anisotropy(
            &mut descriptor,
            16
        ));
        assert!(!set_gl_custom_sampler_descriptor_max_anisotropy(
            &mut descriptor,
            0
        ));
        assert!(!set_gl_custom_sampler_descriptor_max_anisotropy(
            &mut descriptor,
            17
        ));
        assert_eq!(descriptor.max_anisotropy, 16);
    }
}

mod write_gl_custom_buffer {
    use super::*;

    #[test]
    fn writes_aligned_ranges_inside_the_buffer() {
        let state = make_state();
        let buffer = make_vertex_buffer(&state, 16);
        clear_calls();
        assert!(write_gl_custom_buffer(&state, &buffer, 4, &[1, 2, 3, 4]));
        assert_eq!(last_call("buffer_sub_data").bytes, vec![1, 2, 3, 4]);
        assert!(!write_gl_custom_buffer(&state, &buffer, 2, &[1, 2, 3, 4]));
        assert!(!write_gl_custom_buffer(&state, &buffer, 12, &[0; 8]));
        assert!(!write_gl_custom_buffer(&state, &buffer, 0, &[]));
    }
}

mod write_gl_custom_texture {
    use super::*;

    #[test]
    fn writes_a_region_inside_the_level_with_exactly_its_bytes() {
        let state = make_state();
        let texture = make_texture(&state, GlCustomTextureDimension::D2, 1, 2).unwrap();
        clear_calls();
        assert!(write_gl_custom_texture(
            &state,
            &texture,
            1,
            [0, 0, 0],
            [4, 4, 1],
            &[0; 64]
        ));
        assert_eq!(calls_named("tex_sub_image_2d"), 1);
        assert!(!write_gl_custom_texture(
            &state,
            &texture,
            1,
            [1, 0, 0],
            [4, 4, 1],
            &[0; 64]
        ));
        assert!(!write_gl_custom_texture(
            &state,
            &texture,
            0,
            [0, 0, 0],
            [2, 2, 1],
            &[0; 15]
        ));
        assert!(!write_gl_custom_texture(
            &state,
            &texture,
            2,
            [0, 0, 0],
            [1, 1, 1],
            &[0; 4]
        ));
        let cube = make_texture(&state, GlCustomTextureDimension::Cube, 6, 1).unwrap();
        clear_calls();
        assert!(write_gl_custom_texture(
            &state,
            &cube,
            0,
            [0, 0, 2],
            [8, 8, 2],
            &[0; 512]
        ));
        let faces: Vec<_> = calls_with("tex_sub_image_2d")
            .iter()
            .map(|call| call.integers[0])
            .collect();
        assert_eq!(
            faces,
            vec![
                i64::from(glow::TEXTURE_CUBE_MAP_POSITIVE_X + 2),
                i64::from(glow::TEXTURE_CUBE_MAP_POSITIVE_X + 3)
            ]
        );
    }

    #[test]
    fn writes_whole_blocks_of_a_compressed_format() {
        let state = make_bptc_state();
        let descriptor = make_descriptor(
            GlCustomTextureDimension::D2,
            GlCustomTextureFormat::Bc7RgbaUnorm,
            12,
            12,
            1,
            2,
        );
        let texture = create_gl_custom_texture(&state, &descriptor).unwrap();
        clear_calls();
        assert!(write_gl_custom_texture(
            &state,
            &texture,
            0,
            [4, 0, 0],
            [8, 4, 1],
            &[7; 32]
        ));
        let upload = last_call("compressed_tex_sub_image_2d");
        assert_eq!(
            upload.integers,
            vec![
                i64::from(glow::TEXTURE_2D),
                0,
                4,
                0,
                8,
                4,
                i64::from(glow::COMPRESSED_RGBA_BPTC_UNORM),
                32
            ]
        );
        // Level 1 is 6 x 6, two blocks a side; GL takes the size clipped to the level.
        assert!(write_gl_custom_texture(
            &state,
            &texture,
            1,
            [0, 0, 0],
            [8, 8, 1],
            &[0; 64]
        ));
        assert_eq!(
            last_call("compressed_tex_sub_image_2d").integers[4..6],
            [6, 6]
        );
        clear_calls();
        assert!(!write_gl_custom_texture(
            &state,
            &texture,
            0,
            [2, 0, 0],
            [8, 4, 1],
            &[0; 32]
        ));
        assert!(!write_gl_custom_texture(
            &state,
            &texture,
            0,
            [0, 0, 0],
            [6, 4, 1],
            &[0; 32]
        ));
        assert!(!write_gl_custom_texture(
            &state,
            &texture,
            0,
            [0, 0, 0],
            [8, 4, 1],
            &[0; 16]
        ));
        assert!(!write_gl_custom_texture(
            &state,
            &texture,
            0,
            [8, 0, 0],
            [8, 4, 1],
            &[0; 32]
        ));
        assert_eq!(calls_named("compressed_tex_sub_image_2d"), 0);
    }
}
