use flight_geometry::create_matrix;
use flight_node::{NodeRef, add_node_child};
use flight_render::RenderProxies2D;
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;

use crate::support::*;

mod draw_canvas_scene2d {
    use super::*;

    #[test]
    fn draws_nothing_for_a_plain_display_object() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_display_object();
        let mut proxies: RenderProxies2D<CanvasRenderState> = test_default();
        flight_render::prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let proxy = proxies.entries.iter().flatten().next().unwrap();
        draw_canvas_scene2d(&mut state, proxy);
        assert!((CANVAS_SCENE2D_RENDERER.create_data)(&mut state, &root).is_none());
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
    }
}

mod render_canvas_scene2d {
    use super::*;

    #[test]
    fn draws_children_in_order_under_their_transforms() {
        let canvas = create_test_canvas(8.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_display_object();
        let back = create_test_filled_shape(0xff0000ff, 4.0, 4.0);
        let front = create_test_filled_shape(0x0000ffff, 4.0, 4.0);
        front.write().unwrap().x = 2.0;
        let back: NodeRef = back;
        let front: NodeRef = front;
        add_node_child(&root, &back);
        add_node_child(&root, &front);
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 6, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn skips_hidden_disabled_and_degenerate_nodes() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_display_object();
        let hidden = create_test_filled_shape(0xff0000ff, 1.0, 1.0);
        hidden.write().unwrap().visible = false;
        let disabled = create_test_filled_shape(0x00ff00ff, 1.0, 1.0);
        disabled.write().unwrap().enabled = false;
        disabled.write().unwrap().x = 1.0;
        let flat = create_test_filled_shape(0x0000ffff, 1.0, 1.0);
        flat.write().unwrap().scale_y = 0.0;
        flat.write().unwrap().x = 2.0;
        for node in [hidden, disabled, flat] {
            let node: NodeRef = node;
            add_node_child(&root, &node);
        }
        render_test_scene(&canvas, &mut state, &root, None);
        for x in 0..3 {
            assert_eq!(get_test_pixel(&canvas, x, 0), [0, 0, 0, 0]);
        }
    }

    #[test]
    fn composes_the_render_transform() {
        let canvas = create_test_canvas(8.0, 8.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_test_filled_shape(0x00ff00ff, 2.0, 2.0);
        let transform = create_matrix(2.0, 0.0, 0.0, 2.0, 4.0, 4.0);
        let mut proxies: RenderProxies2D<CanvasRenderState> = test_default();
        flight_render::prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let target = create_canvas_screen_render_target(&canvas.surface);
        let pass = begin_canvas_render_pass(&mut state, &target, None);
        render_canvas_scene2d(&mut state, &mut proxies, &pass, &root, Some(&transform));
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 3, 3), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 7, 7), [0, 255, 0, 255]);
    }
}
