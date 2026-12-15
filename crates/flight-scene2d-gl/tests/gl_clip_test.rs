//! flight-compiler: target-native

use flight_clip::{create_clip_region_from_contours, create_clip_region_from_rectangle};
use flight_geometry::{create_matrix, create_rectangle, multiply_matrix};
use flight_node::NodeRef;
use flight_path::PathWinding;
use flight_render::{
    RENDER_CACHE_KIND, RenderProxy2D, create_render_cache, create_shared_render_cache,
    use_render_cache,
};
use flight_render_gl::{GlClipForm, GlRenderState};
use flight_scene2d_gl::contract::*;

use crate::gl_test_helper::{
    calls_with, create_gl_state, last_call, make_scene2d_proxy, set_integer,
};

fn make_source(contour: bool) -> NodeRef {
    let object = flight_scene2d::create_display_object();
    let clip = if contour {
        create_clip_region_from_contours(
            &[vec![0.0, 0.0, 50.0, 0.0, 50.0, 50.0, 0.0, 50.0]],
            PathWinding::NonZero,
        )
    } else {
        create_clip_region_from_rectangle(&create_rectangle(0.0, 0.0, 50.0, 50.0))
    };
    object.write().unwrap().clip = Some(clip);
    return object;
}

fn make_proxy(
    state: &mut GlRenderState,
    source: &NodeRef,
    clip_depth: u32,
) -> RenderProxy2D<GlRenderState> {
    let mut proxy = make_scene2d_proxy(state, source.clone());
    proxy.clip_depth = clip_depth;
    return proxy;
}

fn push(state: &mut GlRenderState, source: &NodeRef, depth: u32) {
    let proxy = make_proxy(state, source, depth);
    let hooks = state.registries.clip_hooks.unwrap();
    (hooks.push_clip)(state, &proxy, source);
}

mod enable_gl_clip_support {
    use super::*;

    #[test]
    fn installs_the_clip_hooks_on_the_render_state() {
        let mut state = create_gl_state();

        enable_gl_clip_support(&mut state);

        assert!(state.registries.clip_hooks.is_some());
    }

    #[test]
    fn push_clip_enables_the_scissor_test_for_a_rectangle_clip() {
        let mut state = create_gl_state();
        enable_gl_clip_support(&mut state);
        let source = make_source(false);

        push(&mut state, &source, 1);

        assert_eq!(
            last_call("enable").integers,
            vec![i64::from(glow::SCISSOR_TEST)]
        );
        assert_eq!(state.gl_runtime.borrow().clip_forms, vec![GlClipForm::Rect]);
    }

    #[test]
    fn push_clip_enables_the_stencil_test_for_a_contour_clip() {
        let mut state = create_gl_state();
        enable_gl_clip_support(&mut state);
        let source = make_source(true);

        assert_eq!(explain_gl_vector_clip(&state), None);
        push(&mut state, &source, 1);

        assert!(
            calls_with("enable")
                .iter()
                .any(|call| call.integers == vec![i64::from(glow::STENCIL_TEST)])
        );
        let runtime = state.gl_runtime.borrow();
        assert_eq!(runtime.clip_forms, vec![GlClipForm::Contour]);
        assert_eq!(runtime.current_mask_depth, 1);
    }

    #[test]
    fn explains_a_missing_stencil_attachment_and_suppresses_only_the_contour_subtree() {
        let mut state = create_gl_state();
        set_integer(glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE, glow::NONE as i32);
        enable_gl_clip_support(&mut state);
        let parent = make_source(false);
        let child = make_source(true);

        assert_eq!(
            explain_gl_vector_clip(&state).as_deref(),
            Some("GL vector clipping requires a stencil attachment")
        );
        push(&mut state, &parent, 1);
        let parent_scissor = state.gl_runtime.borrow().current_scissor_rect;
        let child_proxy = make_proxy(&mut state, &child, 2);
        let hooks = state.registries.clip_hooks.unwrap();
        (hooks.push_clip)(&mut state, &child_proxy, &child);

        assert!(
            !calls_with("enable")
                .iter()
                .any(|call| call.integers == vec![i64::from(glow::STENCIL_TEST)])
        );
        let scissor = state.gl_runtime.borrow().current_scissor_rect.unwrap();
        assert_eq!((scissor.width, scissor.height), (0, 0));
        (hooks.pop_clip)(&mut state, &child_proxy, &child);
        assert_eq!(
            state.gl_runtime.borrow().current_scissor_rect,
            parent_scissor
        );
    }

    #[test]
    fn maps_a_cached_node_clip_in_the_node_space_not_offset_by_its_cache_origin() {
        let mut state = create_gl_state();
        enable_gl_clip_support(&mut state);
        let source = make_source(false);
        // World transform under a translated and scaled parent, and a cache baked from a nonzero
        // origin.
        let world = create_matrix(1.5, 0.0, 0.0, 1.5, 20.0, 10.0);
        let mut cache = create_render_cache();
        cache.transform.tx = 20.0;
        cache.transform.ty = 30.0;
        let placement = cache.transform.clone();
        use_render_cache(&mut state, &source, create_shared_render_cache(cache));
        let hooks = state.registries.clip_hooks.unwrap();

        let mut uncached = make_proxy(&mut state, &source, 1);
        uncached.transform_2d = world.clone();
        (hooks.push_clip)(&mut state, &uncached, &source);
        let expected = last_call("scissor").integers;
        (hooks.finalize)(&mut state);

        let mut cached = make_proxy(&mut state, &source, 1);
        cached.kind = RENDER_CACHE_KIND.to_string();
        multiply_matrix(&mut cached.transform_2d, &world, &placement);
        (hooks.push_clip)(&mut state, &cached, &source);

        assert_eq!(expected[0], 20);
        assert_eq!(expected[2..], [75, 75]);
        assert_eq!(last_call("scissor").integers, expected);
    }

    #[test]
    fn push_clip_does_nothing_when_the_source_has_no_clip() {
        let mut state = create_gl_state();
        enable_gl_clip_support(&mut state);
        let source = crate::gl_test_helper::display_node();

        push(&mut state, &source, 0);

        assert!(state.gl_runtime.borrow().clip_forms.is_empty());
    }

    #[test]
    fn pop_clip_unwinds_forms_down_to_the_source_parent_depth() {
        let mut state = create_gl_state();
        enable_gl_clip_support(&mut state);
        let source = make_source(false);
        push(&mut state, &source, 1);

        let proxy = make_proxy(&mut state, &source, 1);
        let hooks = state.registries.clip_hooks.unwrap();
        (hooks.pop_clip)(&mut state, &proxy, &source);

        assert!(state.gl_runtime.borrow().clip_forms.is_empty());
    }

    #[test]
    fn finalize_pops_every_remaining_clip_form() {
        let mut state = create_gl_state();
        enable_gl_clip_support(&mut state);
        let rect_source = make_source(false);
        let contour_source = make_source(true);
        push(&mut state, &rect_source, 1);
        push(&mut state, &contour_source, 2);

        let hooks = state.registries.clip_hooks.unwrap();
        (hooks.finalize)(&mut state);

        assert!(state.gl_runtime.borrow().clip_forms.is_empty());
    }
}
