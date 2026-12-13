//! flight-compiler: target-native

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flight_node::{NodeRef, RendererDataRef, add_node_child};
use flight_render::{
    NodeRenderer, RenderProxies2D, RenderProxy2D, Scene2DClipHooks, get_or_create_render_proxy_2d,
    get_render_proxy_2d, prepare_scene_2d_render, register_node_renderer,
};
use flight_render_gl::{
    GlRenderPass, GlRenderState, acquire_gl_render_pass_handle, begin_gl_render_pass,
    create_gl_screen_render_target, end_gl_render_pass, register_gl_bitmap_texture_resolver,
    register_gl_custom_node_renderer,
};
use flight_scene2d::{DISPLAY_OBJECT_KIND, SPRITE_KIND, create_sprite};
use flight_scene2d_gl::contract::*;
use glow::HasContext;

use crate::gl_test_helper::{
    count_calls, create_gl_state, display_node, make_bitmap_texture, make_proxies, snapshot,
};

thread_local! {
    static SUBMITTED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

fn create_no_data(_state: &mut GlRenderState, _source: &NodeRef) -> Option<RendererDataRef> {
    return None;
}

fn record_submit(_state: &mut GlRenderState, proxy: &RenderProxy2D<GlRenderState>) {
    let id = flight_entity::get_entity_id(&*proxy.source.read().unwrap());
    SUBMITTED.with(|calls| calls.borrow_mut().push(id));
}

static RECORDING_RENDERER: NodeRenderer<GlRenderState> = NodeRenderer {
    format: None,
    create_data: create_no_data,
    destroy_data: None,
    is_dirty: None,
    submit: record_submit,
};

fn panic_submit(_state: &mut GlRenderState, _proxy: &RenderProxy2D<GlRenderState>) {
    panic!("draw failed");
}

static PANIC_RENDERER: NodeRenderer<GlRenderState> = NodeRenderer {
    format: None,
    create_data: create_no_data,
    destroy_data: None,
    is_dirty: None,
    submit: panic_submit,
};

static FINALIZED: AtomicUsize = AtomicUsize::new(0);

fn finalize_clip(_state: &mut GlRenderState) {
    FINALIZED.fetch_add(1, Ordering::Relaxed);
}

fn no_clip(_state: &mut GlRenderState, _proxy: &RenderProxy2D<GlRenderState>, _node: &NodeRef) {}

static CLIP_HOOKS: Scene2DClipHooks<GlRenderState> = Scene2DClipHooks {
    finalize: finalize_clip,
    pop_clip: no_clip,
    push_clip: no_clip,
};

fn submitted() -> Vec<u64> {
    return SUBMITTED.with(|calls| calls.borrow().clone());
}

fn reset_submitted() {
    SUBMITTED.with(|calls| calls.borrow_mut().clear());
}

fn mock_pass(state: &GlRenderState) -> GlRenderPass {
    let target = create_gl_screen_render_target(std::rc::Rc::clone(&state.gl), 200, 100);
    return acquire_gl_render_pass_handle(state, &target);
}

fn render(state: &mut GlRenderState, proxies: &mut RenderProxies2D<GlRenderState>, node: &NodeRef) {
    let pass = mock_pass(state);
    render_gl_scene2d(state, proxies, &pass, node, None);
}

mod draw_gl_scene2d {
    use super::*;

    #[test]
    fn does_not_draw_plain_display_object_geometry() {
        let mut state = create_gl_state();
        let proxy = crate::gl_test_helper::make_scene2d_proxy(&mut state, display_node());
        draw_gl_scene2d(&mut state, &proxy);
    }

    #[test]
    fn scene2d_renderer_has_draw_and_create_data_functions() {
        let mut state = create_gl_state();
        assert!((GL_SCENE2D_RENDERER.create_data)(&mut state, &display_node()).is_none());
        assert!(std::ptr::fn_addr_eq(
            GL_SCENE2D_RENDERER.submit,
            draw_gl_scene2d as fn(&mut GlRenderState, &RenderProxy2D<GlRenderState>)
        ));
    }
}

mod render_gl_scene2d {
    use super::*;

    #[test]
    fn custom_draw_splits_two_builtin_sprite_batches_in_one_pass() {
        let mut state = create_gl_state();
        register_gl_bitmap_texture_resolver(&mut state);
        register_gl_standard_material(&mut state);
        register_node_renderer(&mut state, SPRITE_KIND.to_string(), &GL_SPRITE_RENDERER);
        let root = display_node();
        let custom = display_node();
        let kind = "flight.test.CustomGlDraw";
        custom.write().unwrap().node_fields_mut().kind = kind.into();
        let texture = make_bitmap_texture(8, 8);
        let first = create_sprite();
        let last = create_sprite();
        first.write().unwrap().data.texture = Some(texture.clone());
        last.write().unwrap().data.texture = Some(texture);
        let first: NodeRef = first;
        let last: NodeRef = last;
        add_node_child(&root, &first);
        add_node_child(&root, &custom);
        add_node_child(&root, &last);

        let calls = Arc::new(AtomicUsize::new(0));
        let custom_calls = calls.clone();
        register_gl_custom_node_renderer(
            &mut state,
            kind.into(),
            Arc::new(move |gl, _| {
                assert_eq!(count_calls("draw_elements_instanced"), 1);
                custom_calls.fetch_add(1, Ordering::Relaxed);
                // SAFETY: this is the mock GL context lent by the active pass.
                unsafe {
                    gl.clear(glow::COLOR_BUFFER_BIT);
                    gl.use_program(None);
                }
            }),
        );
        let mut proxies = make_proxies();
        prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let target = create_gl_screen_render_target(state.gl.clone(), 200, 100);
        let pass = begin_gl_render_pass(&state, &target, None, None).unwrap();
        render_gl_scene2d(&mut state, &mut proxies, &pass, &root, None);
        end_gl_render_pass(&state, &pass).expect("end the custom-draw pass");

        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert_eq!(count_calls("draw_elements_instanced"), 2);
    }

    #[test]
    fn establishes_its_own_cull_depth_and_blend_state_rather_than_inheriting_it_from_a_previous_3d_pass()
     {
        let mut state = create_gl_state();
        let mut proxies = make_proxies();
        // SAFETY: test GL calls on the mock context's thread.
        unsafe {
            use glow::HasContext;
            state.gl.enable(glow::CULL_FACE);
            state.gl.enable(glow::DEPTH_TEST);
        }

        render(&mut state, &mut proxies, &display_node());

        let enabled = snapshot().enabled;
        assert!(!enabled.contains(&glow::CULL_FACE));
        assert!(!enabled.contains(&glow::DEPTH_TEST));
        assert!(enabled.contains(&glow::BLEND));
    }

    #[test]
    fn does_not_throw_for_an_empty_display_object() {
        let mut state = create_gl_state();
        let mut proxies = make_proxies();
        let node = display_node();
        prepare_scene_2d_render(&mut state, &mut proxies, &node);
        render(&mut state, &mut proxies, &node);
    }

    #[test]
    fn calls_renderer_submit_for_a_visible_object_with_a_renderer() {
        reset_submitted();
        let mut state = create_gl_state();
        let mut proxies = make_proxies();
        register_node_renderer(
            &mut state,
            DISPLAY_OBJECT_KIND.to_string(),
            &RECORDING_RENDERER,
        );
        let node = display_node();
        get_or_create_render_proxy_2d(&mut state, &mut proxies, &node);
        prepare_scene_2d_render(&mut state, &mut proxies, &node);

        render(&mut state, &mut proxies, &node);

        assert_eq!(
            submitted(),
            vec![flight_entity::get_entity_id(&*node.read().unwrap())]
        );

        register_node_renderer(&mut state, DISPLAY_OBJECT_KIND.to_string(), &PANIC_RENDERER);
        state.registries.clip_hooks = Some(&CLIP_HOOKS);
        prepare_scene_2d_render(&mut state, &mut proxies, &node);
        let original_transform = get_render_proxy_2d(&proxies, &node)
            .unwrap()
            .transform_2d
            .clone();
        FINALIZED.store(0, Ordering::Relaxed);
        let pass = mock_pass(&state);
        let render_transform = flight_geometry::create_matrix(2.0, 0.0, 0.0, 2.0, 10.0, 20.0);

        let result = catch_unwind(AssertUnwindSafe(|| {
            render_gl_scene2d(
                &mut state,
                &mut proxies,
                &pass,
                &node,
                Some(&render_transform),
            );
        }));

        assert!(result.is_err());
        assert_eq!(
            get_render_proxy_2d(&proxies, &node).unwrap().transform_2d,
            original_transform
        );
        assert_eq!(FINALIZED.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn skips_objects_with_zero_alpha() {
        reset_submitted();
        let mut state = create_gl_state();
        let mut proxies = make_proxies();
        register_node_renderer(
            &mut state,
            DISPLAY_OBJECT_KIND.to_string(),
            &RECORDING_RENDERER,
        );
        let object = flight_scene2d::create_display_object();
        object.write().unwrap().alpha = 0.0;
        let node: NodeRef = object;
        prepare_scene_2d_render(&mut state, &mut proxies, &node);

        render(&mut state, &mut proxies, &node);

        assert!(submitted().is_empty());
    }

    #[test]
    fn traverses_children_and_draws_visible_ones() {
        reset_submitted();
        let mut state = create_gl_state();
        let mut proxies = make_proxies();
        register_node_renderer(
            &mut state,
            DISPLAY_OBJECT_KIND.to_string(),
            &RECORDING_RENDERER,
        );
        let parent = display_node();
        let child = display_node();
        add_node_child(&parent, &child);
        prepare_scene_2d_render(&mut state, &mut proxies, &parent);

        render(&mut state, &mut proxies, &parent);

        assert_eq!(submitted().len(), 2);
    }
}
