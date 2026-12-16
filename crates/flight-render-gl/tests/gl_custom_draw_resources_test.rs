//! flight-compiler: target-native

use flight_render_gl::{
    GL_CUSTOM_BUFFER_USAGE_INDEX, GL_CUSTOM_BUFFER_USAGE_UNIFORM, GL_CUSTOM_BUFFER_USAGE_VERTEX,
    GL_CUSTOM_COLOR_WRITE_ALL, GlCustomAddressMode, GlCustomBlendComponent, GlCustomBlendFactor,
    GlCustomBlendOperation, GlCustomBlendState, GlCustomBuffer, GlCustomCompareFunction,
    GlCustomFilterMode, GlCustomFrontFace, GlCustomIndexFormat, GlCustomPrimitiveTopology,
    GlCustomRenderPipeline, GlCustomRenderPipelineDescriptor, GlCustomSampler,
    GlCustomSamplerDescriptor, GlCustomShaderProgram, GlCustomTexture, GlCustomTextureDescriptor,
    GlCustomTextureDimension, GlCustomTextureFormat, GlCustomVertexAttribute,
    GlCustomVertexBufferLayout, GlCustomVertexFormat, GlCustomVertexStepMode, GlRenderState,
    begin_gl_custom_draw, begin_gl_render_pass, create_gl_custom_buffer,
    create_gl_custom_render_pipeline, create_gl_custom_sampler, create_gl_custom_shader_program,
    create_gl_custom_texture, create_gl_custom_texture_view, create_gl_screen_render_target,
    destroy_gl_custom_buffer, destroy_gl_custom_render_pipeline, destroy_gl_custom_sampler,
    destroy_gl_custom_shader_program, destroy_gl_custom_texture, destroy_gl_custom_texture_view,
    draw_gl_custom, draw_gl_custom_indexed, end_gl_custom_draw, end_gl_render_pass,
    explain_gl_custom_shader_program, flush_gl_delete_queue, generate_gl_custom_texture_mipmaps,
    get_gl_custom_texture_descriptor, set_gl_custom_draw_index_buffer, set_gl_custom_draw_pipeline,
    set_gl_custom_draw_scissor_rect, set_gl_custom_draw_texture, set_gl_custom_draw_uniform_buffer,
    set_gl_custom_draw_vertex_buffer, set_gl_custom_draw_viewport, write_gl_custom_buffer,
    write_gl_custom_texture,
};

use crate::gl_test_helper::{
    calls_named, calls_with, clear_calls, last_call, make_state, set_integer, set_shader_compile,
};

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
        cull_mode: None,
        front_face: GlCustomFrontFace::Ccw,
        depth_write: false,
        depth_compare: GlCustomCompareFunction::Always,
        blend: None,
        color_write_mask: GL_CUSTOM_COLOR_WRITE_ALL,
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
            max_anisotropy: 1.0,
            lod_min_clamp: 0.0,
            lod_max_clamp: 1000.0,
            lod_bias: 0.0,
        },
    )
    .unwrap();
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
    return create_gl_custom_buffer(state, size, GL_CUSTOM_BUFFER_USAGE_VERTEX).unwrap();
}

fn with_draw(state: &mut GlRenderState, run: impl FnOnce(&mut flight_render_gl::GlCustomDraw<'_>)) {
    let target = create_gl_screen_render_target(state.gl.clone(), 16, 12);
    let pass = begin_gl_render_pass(state, &target, None, None).unwrap();
    let mut draw = begin_gl_custom_draw(state).unwrap();
    run(&mut draw);
    end_gl_custom_draw(draw);
    end_gl_render_pass(state, &pass).unwrap();
}

mod create_gl_custom_buffer {
    use super::*;

    #[test]
    fn allocates_through_the_copy_write_target_and_refuses_bad_sizes_and_usages() {
        let state = make_state();
        clear_calls();
        assert!(create_gl_custom_buffer(&state, 16, GL_CUSTOM_BUFFER_USAGE_VERTEX).is_some());
        let binds = calls_with("bind_buffer");
        assert!(
            binds
                .iter()
                .all(|call| call.integers[0] == i64::from(glow::COPY_WRITE_BUFFER))
        );
        assert!(create_gl_custom_buffer(&state, 0, GL_CUSTOM_BUFFER_USAGE_VERTEX).is_none());
        assert!(create_gl_custom_buffer(&state, 6, GL_CUSTOM_BUFFER_USAGE_VERTEX).is_none());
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
            max_anisotropy: 4.0,
            lod_min_clamp: 0.0,
            lod_max_clamp: 1000.0,
            lod_bias: 0.5,
        };
        assert!(create_gl_custom_sampler(&state, &anisotropic).is_none());
        let biased = create_gl_custom_sampler(
            &state,
            &GlCustomSamplerDescriptor {
                max_anisotropy: 1.0,
                ..anisotropic
            },
        );
        assert!(biased.is_some());
        assert_eq!(last_call("sampler_parameter_f").floats, vec![0.5]);
        assert!(
            create_gl_custom_sampler(
                &state,
                &GlCustomSamplerDescriptor {
                    lod_min_clamp: 2.0,
                    lod_max_clamp: 1.0,
                    max_anisotropy: 1.0,
                    ..anisotropic
                }
            )
            .is_none()
        );
        assert!(
            create_gl_custom_sampler(
                &state,
                &GlCustomSamplerDescriptor {
                    lod_bias: f32::NAN,
                    max_anisotropy: 1.0,
                    ..anisotropic
                }
            )
            .is_none()
        );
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
    fn restores_sampler_uniform_and_depth_range_bindings_and_deletes_its_vertex_array() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        let uniforms =
            create_gl_custom_buffer(&state, 256, GL_CUSTOM_BUFFER_USAGE_UNIFORM).unwrap();
        let texture = make_texture(&state, GlCustomTextureDimension::D2, 1, 1).unwrap();
        let view = create_gl_custom_texture_view(&texture, 0, 1).unwrap();
        let sampler = make_sampler(&state);
        clear_calls();
        with_draw(&mut state, |draw| {
            assert!(set_gl_custom_draw_pipeline(draw, &pipeline));
            assert!(set_gl_custom_draw_vertex_buffer(draw, 0, &vertices, 0));
            assert!(set_gl_custom_draw_uniform_buffer(draw, 2, &uniforms, 0, 64));
            assert!(set_gl_custom_draw_texture(draw, 3, &view, &sampler));
            assert!(draw_gl_custom(draw, 3, 1, 0, 0));
        });
        assert_eq!(last_call("bind_sampler").integers, vec![3, 0]);
        assert_eq!(
            last_call("bind_buffer_base").integers,
            vec![i64::from(glow::UNIFORM_BUFFER), 2, 0]
        );
        assert_eq!(last_call("depth_range_f").floats, vec![0.0, 1.0]);
        clear_calls();
        flush_gl_delete_queue(&state.context_state);
        assert_eq!(calls_named("delete_vertex_arrays"), 1);
    }
}

mod draw_gl_custom_indexed {
    use super::*;

    #[test]
    fn checks_every_index_against_the_vertex_buffers() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state, 8);
        let vertices = make_vertex_buffer(&state, 24);
        let indices = create_gl_custom_buffer(&state, 8, GL_CUSTOM_BUFFER_USAGE_INDEX).unwrap();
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

mod set_gl_custom_draw_index_buffer {
    use super::*;

    #[test]
    fn needs_index_usage_and_an_aligned_offset() {
        let mut state = make_state();
        let indices = create_gl_custom_buffer(&state, 8, GL_CUSTOM_BUFFER_USAGE_INDEX).unwrap();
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
            create_gl_custom_buffer(&state, 512, GL_CUSTOM_BUFFER_USAGE_UNIFORM).unwrap();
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
        let uniforms = create_gl_custom_buffer(&state, 16, GL_CUSTOM_BUFFER_USAGE_UNIFORM).unwrap();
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
}
