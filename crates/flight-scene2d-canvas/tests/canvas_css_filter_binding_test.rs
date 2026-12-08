use flight_node::{NodeRef, add_node_child};
use flight_render::RenderProxies2D;
use flight_scene2d_canvas::*;

use crate::support::*;

fn find_test_proxy<'a>(
    proxies: &'a RenderProxies2D<CanvasRenderState>,
    node: &NodeRef,
) -> &'a flight_render::RenderProxy2D<CanvasRenderState> {
    let id = flight_entity::get_entity_id(&*node.read().unwrap());
    let index = proxies.by_uid[&id];
    return proxies.entries[index].as_ref().unwrap();
}

// A red 2x2 shape at the origin with a green 2x2 child shape at x = 2.
fn create_test_filtered_scene() -> (NodeRef, NodeRef) {
    let parent: NodeRef = create_test_filled_shape(0xff0000ff, 2.0, 2.0);
    let child = create_test_filled_shape(0x00ff00ff, 2.0, 2.0);
    child.write().unwrap().x = 2.0;
    let child: NodeRef = child;
    add_node_child(&parent, &child);
    return (parent, child);
}

mod enable_canvas_css_filter {
    use super::*;

    #[test]
    fn filters_only_the_bound_node_draw() {
        let canvas = create_test_canvas(4.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        enable_canvas_css_filter(&mut state);
        let (parent, _child) = create_test_filtered_scene();
        set_canvas_css_filter(&mut state, &parent, Some("invert(1)"));
        render_test_scene(&canvas, &mut state, &parent, None);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 255, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 2, 0), [0, 255, 0, 255]);
    }

    #[test]
    fn ignores_bindings_until_enabled() {
        let canvas = create_test_canvas(4.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let (parent, _child) = create_test_filtered_scene();
        set_canvas_css_filter(&mut state, &parent, Some("invert(1)"));
        render_test_scene(&canvas, &mut state, &parent, None);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [255, 0, 0, 255]);
        assert!(state.css_filter_resolver.is_none());
    }
}

mod get_canvas_css_filter {
    use super::*;

    #[test]
    fn reads_the_binding_for_the_proxy_node_on_this_state_only() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let other = create_test_scene_render_state(&canvas);
        let (parent, _child) = create_test_filtered_scene();
        set_canvas_css_filter(&mut state, &parent, Some("blur(1px)"));
        let mut proxies: RenderProxies2D<CanvasRenderState> = test_default();
        flight_render::prepare_scene_2d_render(&mut state, &mut proxies, &parent);
        let proxy = proxies.entries.iter().flatten().next().unwrap();
        assert_eq!(get_canvas_css_filter(&state, proxy), Some("blur(1px)"));
        assert_eq!(get_canvas_css_filter(&other, proxy), None);
    }
}

mod resolve_canvas_css_filter {
    use super::*;

    #[test]
    fn returns_the_bound_filter_or_nothing() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let (parent, child) = create_test_filtered_scene();
        set_canvas_css_filter(&mut state, &parent, Some("grayscale(1)"));
        let mut proxies: RenderProxies2D<CanvasRenderState> = test_default();
        flight_render::prepare_scene_2d_render(&mut state, &mut proxies, &parent);
        let parent_proxy = find_test_proxy(&proxies, &parent);
        let child_proxy = find_test_proxy(&proxies, &child);
        assert_eq!(
            resolve_canvas_css_filter(&state, parent_proxy),
            Some("grayscale(1)".to_string())
        );
        assert_eq!(resolve_canvas_css_filter(&state, child_proxy), None);
    }
}

mod set_canvas_css_filter {
    use super::*;

    #[test]
    fn clears_a_binding_with_none() {
        let canvas = create_test_canvas(4.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        enable_canvas_css_filter(&mut state);
        let (parent, _child) = create_test_filtered_scene();
        set_canvas_css_filter(&mut state, &parent, Some("invert(1)"));
        set_canvas_css_filter(&mut state, &parent, None);
        render_test_scene(&canvas, &mut state, &parent, None);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [255, 0, 0, 255]);
    }
}
