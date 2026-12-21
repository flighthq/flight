//! flight-compiler: rust-only
//! TypeScript tests the recorder in glCustomDrawResources.test.ts.

use flight_render_gl::{
    GL_CUSTOM_BUFFER_USAGE, GlCustomAddressMode, GlCustomBuffer, GlCustomDrawRange,
    GlCustomDrawRecorder, GlCustomFilterMode, GlCustomIndexFormat, GlCustomIndexedDrawRange,
    GlCustomRenderPipeline, GlCustomTextureDimension, GlCustomTextureFormat, GlCustomVertexFormat,
    GlCustomVertexStepMode, GlRenderState, append_gl_custom_render_pipeline_vertex_attribute,
    append_gl_custom_render_pipeline_vertex_buffer, begin_gl_custom_draw, begin_gl_render_pass,
    create_gl_custom_buffer, create_gl_custom_draw_recorder, create_gl_custom_render_pipeline,
    create_gl_custom_render_pipeline_descriptor, create_gl_custom_sampler,
    create_gl_custom_sampler_descriptor, create_gl_custom_shader_program, create_gl_custom_texture,
    create_gl_custom_texture_descriptor, create_gl_custom_texture_view,
    create_gl_screen_render_target, draw_gl_custom_draw_recorder,
    draw_gl_custom_draw_recorder_batch, draw_gl_custom_draw_recorder_indexed,
    draw_gl_custom_draw_recorder_indexed_batch, encode_gl_custom_draw_recorder, end_gl_custom_draw,
    end_gl_render_pass, set_gl_custom_draw_recorder_blend_constant,
    set_gl_custom_draw_recorder_index_buffer, set_gl_custom_draw_recorder_pipeline,
    set_gl_custom_draw_recorder_scissor_rect, set_gl_custom_draw_recorder_stencil_reference,
    set_gl_custom_draw_recorder_texture, set_gl_custom_draw_recorder_uniform_buffer,
    set_gl_custom_draw_recorder_vertex_buffer, set_gl_custom_draw_recorder_viewport,
    set_gl_custom_render_pipeline_stencil_masks, write_gl_custom_buffer,
};

use crate::gl_test_helper::{calls_named, calls_with, clear_calls, make_state};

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

fn make_pipeline(state: &GlRenderState) -> GlCustomRenderPipeline {
    let program = create_gl_custom_shader_program(state, VERTEX, FRAGMENT).unwrap();
    let mut descriptor = create_gl_custom_render_pipeline_descriptor(&program);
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
    return create_gl_custom_render_pipeline(state, &descriptor).unwrap();
}

fn make_vertex_buffer(state: &GlRenderState, size: u64) -> GlCustomBuffer {
    return create_gl_custom_buffer(state, size, code(GL_CUSTOM_BUFFER_USAGE, "VERTEX")).unwrap();
}

// Records inside one custom draw, then replays into a second custom draw on the same pass.
fn record_and_encode(
    state: &mut GlRenderState,
    record: impl FnOnce(&mut GlCustomDrawRecorder),
) -> bool {
    let target = create_gl_screen_render_target(state.gl.clone(), 16, 12);
    let pass = begin_gl_render_pass(state, &target, None, None).unwrap();
    let draw = begin_gl_custom_draw(state).unwrap();
    let mut recorder = create_gl_custom_draw_recorder(&draw);
    end_gl_custom_draw(draw);
    record(&mut recorder);
    clear_calls();
    let mut draw = begin_gl_custom_draw(state).unwrap();
    let encoded = encode_gl_custom_draw_recorder(&mut draw, &mut recorder);
    end_gl_custom_draw(draw);
    end_gl_render_pass(state, &pass).unwrap();
    return encoded;
}

mod create_gl_custom_draw_recorder {
    use super::*;

    #[test]
    fn checks_commands_against_the_draws_limits_and_target() {
        let mut state = make_state();
        let buffer = make_vertex_buffer(&state, 16);
        record_and_encode(&mut state, |recorder| {
            assert!(set_gl_custom_draw_recorder_vertex_buffer(
                recorder, 15, &buffer, 0
            ));
            assert!(!set_gl_custom_draw_recorder_vertex_buffer(
                recorder, 16, &buffer, 0
            ));
            assert!(set_gl_custom_draw_recorder_scissor_rect(
                recorder, 0, 0, 16, 12
            ));
            assert!(!set_gl_custom_draw_recorder_scissor_rect(
                recorder, 0, 0, 17, 12
            ));
        });
    }
}

mod draw_gl_custom_draw_recorder {
    use super::*;

    #[test]
    fn records_only_draws_the_recorded_bindings_cover() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state);
        let buffer = make_vertex_buffer(&state, 24);
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(!draw_gl_custom_draw_recorder(recorder, 3, 1, 0, 0));
            set_gl_custom_draw_recorder_pipeline(recorder, &pipeline);
            set_gl_custom_draw_recorder_vertex_buffer(recorder, 0, &buffer, 0);
            assert!(!draw_gl_custom_draw_recorder(recorder, 4, 1, 0, 0));
            assert!(draw_gl_custom_draw_recorder(recorder, 3, 1, 0, 0));
        });
        assert!(encoded);
        assert_eq!(calls_named("draw_arrays_instanced"), 1);
    }
}

mod draw_gl_custom_draw_recorder_batch {
    use super::*;

    #[test]
    fn records_a_batch_the_bound_state_covers_and_draws_it_when_replayed() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state);
        let vertices = make_vertex_buffer(&state, 24);
        let ranges = [
            GlCustomDrawRange {
                first_instance: 0,
                first_vertex: 0,
                instance_count: 1,
                vertex_count: 3,
            },
            GlCustomDrawRange {
                first_instance: 0,
                first_vertex: 1,
                instance_count: 1,
                vertex_count: 2,
            },
        ];
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(!draw_gl_custom_draw_recorder_batch(recorder, &ranges, &[]));
            set_gl_custom_draw_recorder_pipeline(recorder, &pipeline);
            set_gl_custom_draw_recorder_vertex_buffer(recorder, 0, &vertices, 0);
            assert!(!draw_gl_custom_draw_recorder_batch(recorder, &ranges, &[0]));
            assert!(draw_gl_custom_draw_recorder_batch(recorder, &ranges, &[]));
        });
        assert!(encoded);
        assert_eq!(calls_named("draw_arrays_instanced"), 2);
    }
}

mod draw_gl_custom_draw_recorder_indexed {
    use super::*;

    #[test]
    fn checks_indices_when_recorded_and_again_when_replayed() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state);
        let vertices = make_vertex_buffer(&state, 32);
        let indices =
            create_gl_custom_buffer(&state, 8, code(GL_CUSTOM_BUFFER_USAGE, "INDEX")).unwrap();
        let in_range: Vec<u8> = [0u16, 1, 2, 3]
            .iter()
            .flat_map(|index| index.to_ne_bytes())
            .collect();
        let out_of_range: Vec<u8> = [0u16, 1, 2, 9]
            .iter()
            .flat_map(|index| index.to_ne_bytes())
            .collect();
        assert!(write_gl_custom_buffer(&state, &indices, 0, &in_range));
        let encoded = record_and_encode(&mut state, |recorder| {
            set_gl_custom_draw_recorder_pipeline(recorder, &pipeline);
            set_gl_custom_draw_recorder_vertex_buffer(recorder, 0, &vertices, 0);
            assert!(!draw_gl_custom_draw_recorder_indexed(
                recorder, 4, 1, 0, 0, 0
            ));
            set_gl_custom_draw_recorder_index_buffer(
                recorder,
                &indices,
                GlCustomIndexFormat::Uint16,
                0,
            );
            assert!(draw_gl_custom_draw_recorder_indexed(
                recorder, 4, 1, 0, 0, 0
            ));
            assert!(!draw_gl_custom_draw_recorder_indexed(
                recorder, 4, 1, 0, 1, 0
            ));
        });
        assert!(encoded);
        assert_eq!(calls_named("draw_elements_instanced"), 1);
        let target = create_gl_screen_render_target(state.gl.clone(), 16, 12);
        let pass = begin_gl_render_pass(&mut state, &target, None, None).unwrap();
        let draw = begin_gl_custom_draw(&mut state).unwrap();
        let mut recorder = create_gl_custom_draw_recorder(&draw);
        end_gl_custom_draw(draw);
        set_gl_custom_draw_recorder_pipeline(&mut recorder, &pipeline);
        set_gl_custom_draw_recorder_vertex_buffer(&mut recorder, 0, &vertices, 0);
        set_gl_custom_draw_recorder_index_buffer(
            &mut recorder,
            &indices,
            GlCustomIndexFormat::Uint16,
            0,
        );
        assert!(draw_gl_custom_draw_recorder_indexed(
            &mut recorder,
            4,
            1,
            0,
            0,
            0
        ));
        assert!(write_gl_custom_buffer(&state, &indices, 0, &out_of_range));
        clear_calls();
        let mut draw = begin_gl_custom_draw(&mut state).unwrap();
        assert!(!encode_gl_custom_draw_recorder(&mut draw, &mut recorder));
        end_gl_custom_draw(draw);
        assert_eq!(calls_named("draw_elements_instanced"), 0);
        end_gl_render_pass(&mut state, &pass).unwrap();
    }
}

mod draw_gl_custom_draw_recorder_indexed_batch {
    use super::*;

    #[test]
    fn records_an_indexed_batch_and_draws_it_when_replayed() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state);
        let vertices = make_vertex_buffer(&state, 32);
        let indices =
            create_gl_custom_buffer(&state, 8, code(GL_CUSTOM_BUFFER_USAGE, "INDEX")).unwrap();
        let bytes: Vec<u8> = [0u16, 1, 2, 3]
            .iter()
            .flat_map(|index| index.to_ne_bytes())
            .collect();
        assert!(write_gl_custom_buffer(&state, &indices, 0, &bytes));
        let range = |first_index, base_vertex| GlCustomIndexedDrawRange {
            base_vertex,
            first_index,
            first_instance: 0,
            index_count: 3,
            instance_count: 1,
        };
        let encoded = record_and_encode(&mut state, |recorder| {
            set_gl_custom_draw_recorder_pipeline(recorder, &pipeline);
            set_gl_custom_draw_recorder_vertex_buffer(recorder, 0, &vertices, 0);
            set_gl_custom_draw_recorder_index_buffer(
                recorder,
                &indices,
                GlCustomIndexFormat::Uint16,
                0,
            );
            assert!(!draw_gl_custom_draw_recorder_indexed_batch(
                recorder,
                &[range(0, 0), range(1, 1)],
                &[]
            ));
            assert!(draw_gl_custom_draw_recorder_indexed_batch(
                recorder,
                &[range(0, 0), range(1, 0)],
                &[]
            ));
        });
        assert!(encoded);
        assert_eq!(calls_named("draw_elements_instanced"), 2);
    }
}

mod encode_gl_custom_draw_recorder {
    use super::*;

    #[test]
    fn replays_in_order_and_empties_the_recording() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state);
        let buffer = make_vertex_buffer(&state, 24);
        let target = create_gl_screen_render_target(state.gl.clone(), 16, 12);
        let pass = begin_gl_render_pass(&mut state, &target, None, None).unwrap();
        let draw = begin_gl_custom_draw(&mut state).unwrap();
        let mut recorder = create_gl_custom_draw_recorder(&draw);
        end_gl_custom_draw(draw);
        set_gl_custom_draw_recorder_pipeline(&mut recorder, &pipeline);
        set_gl_custom_draw_recorder_vertex_buffer(&mut recorder, 0, &buffer, 0);
        draw_gl_custom_draw_recorder(&mut recorder, 3, 1, 0, 0);
        clear_calls();
        let mut draw = begin_gl_custom_draw(&mut state).unwrap();
        assert!(encode_gl_custom_draw_recorder(&mut draw, &mut recorder));
        assert!(encode_gl_custom_draw_recorder(&mut draw, &mut recorder));
        end_gl_custom_draw(draw);
        assert_eq!(calls_named("draw_arrays_instanced"), 1);
        end_gl_render_pass(&mut state, &pass).unwrap();
    }

    #[test]
    fn replays_nothing_into_a_draw_on_another_pass() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state);
        let target = create_gl_screen_render_target(state.gl.clone(), 16, 12);
        let pass = begin_gl_render_pass(&mut state, &target, None, None).unwrap();
        let draw = begin_gl_custom_draw(&mut state).unwrap();
        let mut recorder = create_gl_custom_draw_recorder(&draw);
        end_gl_custom_draw(draw);
        end_gl_render_pass(&mut state, &pass).unwrap();
        set_gl_custom_draw_recorder_pipeline(&mut recorder, &pipeline);
        let pass = begin_gl_render_pass(&mut state, &target, None, None).unwrap();
        clear_calls();
        let mut draw = begin_gl_custom_draw(&mut state).unwrap();
        assert!(!encode_gl_custom_draw_recorder(&mut draw, &mut recorder));
        assert_eq!(calls_named("use_program"), 0);
        end_gl_custom_draw(draw);
        end_gl_render_pass(&mut state, &pass).unwrap();
    }
}

mod set_gl_custom_draw_recorder_blend_constant {
    use super::*;

    #[test]
    fn refuses_a_non_finite_channel_and_sets_the_constant_when_replayed() {
        let mut state = make_state();
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(!set_gl_custom_draw_recorder_blend_constant(
                recorder,
                0.0,
                f32::NAN,
                0.0,
                1.0
            ));
            assert!(set_gl_custom_draw_recorder_blend_constant(
                recorder, 0.5, 0.25, 1.0, 0.75
            ));
        });
        assert!(encoded);
        let calls = calls_with("blend_color");
        assert_eq!(calls[0].floats, vec![0.5, 0.25, 1.0, 0.75]);
        assert_eq!(calls.last().unwrap().floats, vec![0.0, 0.0, 0.0, 0.0]);
    }
}

mod set_gl_custom_draw_recorder_index_buffer {
    use super::*;

    #[test]
    fn needs_index_usage_and_an_aligned_offset() {
        let mut state = make_state();
        let indices =
            create_gl_custom_buffer(&state, 8, code(GL_CUSTOM_BUFFER_USAGE, "INDEX")).unwrap();
        let vertices = make_vertex_buffer(&state, 8);
        record_and_encode(&mut state, |recorder| {
            assert!(set_gl_custom_draw_recorder_index_buffer(
                recorder,
                &indices,
                GlCustomIndexFormat::Uint16,
                2
            ));
            assert!(!set_gl_custom_draw_recorder_index_buffer(
                recorder,
                &indices,
                GlCustomIndexFormat::Uint32,
                2
            ));
            assert!(!set_gl_custom_draw_recorder_index_buffer(
                recorder,
                &vertices,
                GlCustomIndexFormat::Uint16,
                0
            ));
        });
    }
}

mod set_gl_custom_draw_recorder_pipeline {
    use super::*;

    #[test]
    fn applies_the_pipeline_when_replayed() {
        let mut state = make_state();
        let pipeline = make_pipeline(&state);
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(set_gl_custom_draw_recorder_pipeline(recorder, &pipeline));
        });
        assert!(encoded);
        let applied = calls_named("use_program");
        assert!(record_and_encode(&mut state, |_| {}));
        assert_eq!(applied, calls_named("use_program") + 1);
    }
}

mod set_gl_custom_draw_recorder_scissor_rect {
    use super::*;

    #[test]
    fn flips_the_rectangle_when_replayed() {
        let mut state = make_state();
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(set_gl_custom_draw_recorder_scissor_rect(
                recorder, 2, 3, 4, 5
            ));
        });
        assert!(encoded);
        let scissor = calls_with("scissor");
        assert_eq!(scissor[0].integers, vec![2, 4, 4, 5]);
    }
}

mod set_gl_custom_draw_recorder_stencil_reference {
    use super::*;

    #[test]
    fn refuses_a_stencil_reference_and_pipeline_in_flights_pass() {
        let mut state = make_state();
        let program = create_gl_custom_shader_program(&state, VERTEX, FRAGMENT).unwrap();
        let mut descriptor = create_gl_custom_render_pipeline_descriptor(&program);
        assert!(set_gl_custom_render_pipeline_stencil_masks(
            &mut descriptor,
            0xff,
            0xff
        ));
        let stencil = create_gl_custom_render_pipeline(&state, &descriptor).unwrap();
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(!set_gl_custom_draw_recorder_stencil_reference(recorder, 1));
            assert!(!set_gl_custom_draw_recorder_pipeline(recorder, &stencil));
        });
        assert!(encoded);
    }
}

mod set_gl_custom_draw_recorder_texture {
    use super::*;

    #[test]
    fn binds_the_view_and_sampler_when_replayed() {
        let mut state = make_state();
        let texture = create_gl_custom_texture(
            &state,
            &create_gl_custom_texture_descriptor(
                GlCustomTextureDimension::D2,
                GlCustomTextureFormat::Rgba8Unorm,
                8,
                8,
                1,
                1,
            ),
        )
        .unwrap();
        let view = create_gl_custom_texture_view(&texture, 0, 1).unwrap();
        let sampler = create_gl_custom_sampler(
            &state,
            &create_gl_custom_sampler_descriptor(
                GlCustomFilterMode::Linear,
                GlCustomAddressMode::Repeat,
            ),
        )
        .unwrap();
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(set_gl_custom_draw_recorder_texture(
                recorder, 2, &view, &sampler
            ));
            assert!(!set_gl_custom_draw_recorder_texture(
                recorder, 1000, &view, &sampler
            ));
        });
        assert!(encoded);
        assert!(calls_named("bind_sampler") >= 1);
    }
}

mod set_gl_custom_draw_recorder_uniform_buffer {
    use super::*;

    #[test]
    fn checks_the_aligned_range_and_binds_it_when_replayed() {
        let mut state = make_state();
        let uniforms =
            create_gl_custom_buffer(&state, 512, code(GL_CUSTOM_BUFFER_USAGE, "UNIFORM")).unwrap();
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(set_gl_custom_draw_recorder_uniform_buffer(
                recorder, 1, &uniforms, 256, 64
            ));
            assert!(!set_gl_custom_draw_recorder_uniform_buffer(
                recorder, 1, &uniforms, 128, 64
            ));
        });
        assert!(encoded);
        assert_eq!(calls_named("bind_buffer_range"), 1);
    }
}

mod set_gl_custom_draw_recorder_vertex_buffer {
    use super::*;

    #[test]
    fn needs_vertex_usage_and_an_aligned_offset() {
        let mut state = make_state();
        let vertices = make_vertex_buffer(&state, 16);
        let uniforms =
            create_gl_custom_buffer(&state, 16, code(GL_CUSTOM_BUFFER_USAGE, "UNIFORM")).unwrap();
        record_and_encode(&mut state, |recorder| {
            assert!(set_gl_custom_draw_recorder_vertex_buffer(
                recorder, 0, &vertices, 4
            ));
            assert!(!set_gl_custom_draw_recorder_vertex_buffer(
                recorder, 0, &vertices, 2
            ));
            assert!(!set_gl_custom_draw_recorder_vertex_buffer(
                recorder, 0, &uniforms, 0
            ));
        });
    }
}

mod set_gl_custom_draw_recorder_viewport {
    use super::*;

    #[test]
    fn checks_the_depth_range_and_sets_it_when_replayed() {
        let mut state = make_state();
        let encoded = record_and_encode(&mut state, |recorder| {
            assert!(set_gl_custom_draw_recorder_viewport(
                recorder, 1.0, 2.0, 8.0, 6.0, 0.25, 0.75
            ));
            assert!(!set_gl_custom_draw_recorder_viewport(
                recorder, 0.0, 0.0, 8.0, 6.0, 0.8, 0.2
            ));
        });
        assert!(encoded);
        assert_eq!(calls_with("depth_range_f")[0].floats, vec![0.25, 0.75]);
    }
}
