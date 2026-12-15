//! flight-compiler: target-native

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flight_node::NodeRef;
use flight_render::{
    NodeRenderer, RenderProxies2D, RenderProxy2D, RenderState, Scene2DClipHooks,
    get_render_proxy_2d, noop_renderer_data, prepare_scene_2d_render, register_node_renderer,
};
use flight_render_wgpu::*;
use flight_scene2d::{DISPLAY_OBJECT_KIND, SPRITE_KIND};
use flight_scene2d_wgpu::contract::*;

use crate::support::*;

fn panic_submit(_state: &mut WgpuRenderState, _proxy: &RenderProxy2D<WgpuRenderState>) {
    panic!("draw failed");
}

static PANIC_RENDERER: NodeRenderer<WgpuRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<WgpuRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: panic_submit,
};

static FINALIZED: AtomicUsize = AtomicUsize::new(0);

fn finalize_clip(_state: &mut WgpuRenderState) {
    FINALIZED.fetch_add(1, Ordering::Relaxed);
}

fn no_clip(_state: &mut WgpuRenderState, _proxy: &RenderProxy2D<WgpuRenderState>, _node: &NodeRef) {
}

static CLIP_HOOKS: Scene2DClipHooks<WgpuRenderState> = Scene2DClipHooks {
    finalize: finalize_clip,
    pop_clip: no_clip,
    push_clip: no_clip,
};

mod draw_wgpu_scene2d {
    use super::*;

    #[test]
    fn is_a_no_op_since_plain_display_objects_have_no_geometry() {
        let mut state = create_test_state_in_pass();
        let proxy = create_test_proxy(&mut state);
        let before = get_wgpu_render_state_runtime(&state).uniform_offset;
        draw_wgpu_scene2d(&mut state, &proxy);
        assert_eq!(get_wgpu_render_state_runtime(&state).uniform_offset, before);
        submit_wgpu_frame(&mut state);
    }
}

mod render_wgpu_scene2d {
    use super::*;

    #[test]
    fn custom_draw_splits_two_builtin_sprite_batches_in_one_encoder() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_standard_material(&mut state);
        register_node_renderer(&mut state, SPRITE_KIND.into(), &WGPU_SPRITE_RENDERER);
        let root: NodeRef = flight_scene2d::create_display_object();
        let custom: NodeRef = flight_scene2d::create_display_object();
        let kind = "flight.test.CustomWgpuDraw";
        custom.write().unwrap().node_fields_mut().kind = kind.into();
        let texture = create_test_texture(8, 8);
        register_wgpu_image_texture_resolver(&mut state);
        let first = flight_scene2d::create_sprite();
        let last = flight_scene2d::create_sprite();
        first.write().unwrap().data.texture = Some(texture.clone());
        last.write().unwrap().data.texture = Some(texture);
        let first: NodeRef = first;
        let last: NodeRef = last;
        flight_node::add_node_child(&root, &first);
        flight_node::add_node_child(&root, &custom);
        flight_node::add_node_child(&root, &last);

        let calls = Arc::new(AtomicUsize::new(0));
        let custom_calls = calls.clone();
        register_wgpu_custom_node_renderer(
            &mut state,
            kind.into(),
            Arc::new(move |draw, _| {
                let (device, format, stencil_depth) = get_wgpu_custom_draw_pipeline_target(draw);
                assert_eq!(stencil_depth, 0);
                let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: None,
                    source: wgpu::ShaderSource::Wgsl(r#"
                        @vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                            let p = array<vec2f, 3>(vec2f(-0.5, -0.5), vec2f(0.5, -0.5), vec2f(0.0, 0.5));
                            return vec4f(p[i], 0.0, 1.0);
                        }
                        @fragment fn fs_main() -> @location(0) vec4f {
                            return vec4f(0.0, 0.0, 1.0, 1.0);
                        }
                    "#.into()),
                });
                let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: None,
                    layout: None,
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        compilation_options: test_default(),
                        buffers: &[],
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some("fs_main"),
                        compilation_options: test_default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend: None,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: wgpu::TextureFormat::Depth24PlusStencil8,
                        depth_write_enabled: Some(false),
                        depth_compare: Some(wgpu::CompareFunction::Always),
                        stencil: test_default(),
                        bias: test_default(),
                    }),
                    primitive: test_default(),
                    multisample: test_default(),
                    multiview_mask: None,
                    cache: None,
                });
                // SAFETY: these commands leave the encoder in the pass's owning slot.
                let pass = unsafe { get_wgpu_custom_draw_pass(draw) };
                pass.set_pipeline(&pipeline);
                pass.draw(0..3, 0..1);
                custom_calls.fetch_add(1, Ordering::Relaxed);
            }),
        );
        let mut proxies: RenderProxies2D<WgpuRenderState> = test_default();
        prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let mut pass = begin_wgpu_screen_render_pass_for_test(&mut state, None, None, false);
        reset_wgpu_render_stats(pass.state);
        render_wgpu_scene2d(&mut pass, &mut proxies, &root, None);
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        let stats = get_wgpu_render_stats(pass.state);
        assert_eq!(stats.batch_flush_count, 2);
        assert_eq!(stats.instance_count, 2);
        end_wgpu_render_pass(pass);
    }

    #[test]
    fn traverses_a_display_object_without_error() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_node_renderer(
            &mut state,
            DISPLAY_OBJECT_KIND.to_string(),
            &WGPU_SCENE2D_RENDERER,
        );
        let mut proxies: RenderProxies2D<WgpuRenderState> = test_default();
        let root: NodeRef = flight_scene2d::create_display_object();
        prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let mut pass = begin_wgpu_screen_render_pass_for_test(&mut state, None, None, false);
        render_wgpu_scene2d(&mut pass, &mut proxies, &root, None);
        assert!(proxies.temp_stack.is_empty());
        submit_wgpu_frame(pass.state);
    }

    #[test]
    fn restores_draw_state_and_finalizes_clips_when_a_renderer_submit_panics() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_standard_material(&mut state);
        register_node_renderer(
            &mut state,
            DISPLAY_OBJECT_KIND.to_string(),
            &WGPU_SCENE2D_RENDERER,
        );
        register_node_renderer(&mut state, SPRITE_KIND.to_string(), &WGPU_SPRITE_RENDERER);
        let failing_kind = "flight.test.PanickingWgpuDraw";
        register_node_renderer(&mut state, failing_kind.to_string(), &PANIC_RENDERER);
        state.render_registries_mut().clip_hooks = Some(&CLIP_HOOKS);
        let mut proxies: RenderProxies2D<WgpuRenderState> = test_default();
        let root: NodeRef = flight_scene2d::create_display_object();
        let sprite: NodeRef = create_test_sprite(&mut state, 8, 8);
        let failing: NodeRef = flight_scene2d::create_display_object();
        failing.write().unwrap().node_fields_mut().kind = failing_kind.into();
        flight_node::add_node_child(&root, &sprite);
        flight_node::add_node_child(&root, &failing);
        prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let original_transform = get_render_proxy_2d(&proxies, &failing)
            .unwrap()
            .transform_2d
            .clone();
        FINALIZED.store(0, Ordering::Relaxed);
        let mut pass = begin_wgpu_screen_render_pass_for_test(&mut state, None, None, false);
        let render_transform = flight_geometry::create_matrix(2.0, 0.0, 0.0, 2.0, 10.0, 20.0);

        let result = catch_unwind(AssertUnwindSafe(|| {
            render_wgpu_scene2d(&mut pass, &mut proxies, &root, Some(&render_transform));
        }));

        assert!(result.is_err());
        assert_eq!(
            get_render_proxy_2d(&proxies, &failing)
                .unwrap()
                .transform_2d,
            original_transform
        );
        assert!(proxies.temp_stack.capacity() > 0);
        assert_eq!(
            get_wgpu_render_state_runtime(pass.state).quad_batch_writer_count,
            0
        );
        assert_eq!(FINALIZED.load(Ordering::Relaxed), 1);
        submit_wgpu_frame(pass.state);
    }

    #[test]
    fn submits_children_in_paint_order_and_flushes_the_batch_at_the_end() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_standard_material(&mut state);
        register_node_renderer(
            &mut state,
            DISPLAY_OBJECT_KIND.to_string(),
            &WGPU_SCENE2D_RENDERER,
        );
        register_node_renderer(&mut state, SPRITE_KIND.to_string(), &WGPU_SPRITE_RENDERER);
        reset_wgpu_render_stats(&mut state);
        let mut proxies: RenderProxies2D<WgpuRenderState> = test_default();
        let root: NodeRef = flight_scene2d::create_display_object();
        let sprite = create_test_sprite(&mut state, 8, 8);
        let sprite_node: NodeRef = sprite;
        flight_node::add_node_child(&root, &sprite_node);
        prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let mut pass = begin_wgpu_screen_render_pass_for_test(&mut state, None, None, false);

        render_wgpu_scene2d(&mut pass, &mut proxies, &root, None);

        let state = pass.state;
        assert_eq!(
            get_wgpu_render_state_runtime(state).quad_batch_writer_count,
            0
        );
        let stats = get_wgpu_render_stats(state);
        assert_eq!(stats.batch_flush_count, 1);
        assert_eq!(stats.instance_count, 1);
        submit_wgpu_frame(state);
    }
}

mod wgpu_scene2d_renderer {
    use super::*;

    #[test]
    fn registers_the_scene2d_renderer_under_display_object_kind() {
        let mut state = create_wgpu_render_state_for_test(None);
        flight_render::register_node_renderer(
            &mut state,
            flight_scene2d::DISPLAY_OBJECT_KIND.to_string(),
            &flight_scene2d_wgpu::WGPU_SCENE2D_RENDERER,
        );
        let registered = get_registered_node_renderer(&state, DISPLAY_OBJECT_KIND).unwrap();
        assert!(std::ptr::eq(registered, &WGPU_SCENE2D_RENDERER));
    }

    #[test]
    fn has_create_data_and_submit_functions() {
        assert!(WGPU_SCENE2D_RENDERER.format.is_none());
        assert!(std::ptr::fn_addr_eq(
            WGPU_SCENE2D_RENDERER.submit,
            draw_wgpu_scene2d as fn(_, _)
        ));
    }
}
