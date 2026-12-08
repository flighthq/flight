use flight_node::{NodeRef, add_node_child};
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;
use flight_shape::{
    ShapeScale9Grid, append_shape_begin_fill, append_shape_rectangle, create_scale9_shape,
    create_shape,
};

use crate::support::*;

mod draw_canvas_scale9_shape {
    use super::*;

    #[test]
    fn keeps_the_border_at_its_authored_width() {
        let canvas = create_test_canvas(12.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        let authored = create_shape();
        append_shape_begin_fill(&authored, 0x0000ffff, None);
        append_shape_rectangle(&authored, 0.0, 0.0, 1.0, 4.0);
        append_shape_begin_fill(&authored, 0xff0000ff, None);
        append_shape_rectangle(&authored, 1.0, 0.0, 3.0, 4.0);
        let grid = ShapeScale9Grid {
            x: 1.0,
            y: 0.0,
            width: 2.0,
            height: 4.0,
        };
        let shape = create_scale9_shape(&grid);
        {
            let mut shape = shape.write().unwrap();
            shape.data.commands = authored.read().unwrap().data.commands.clone();
            shape.scale_x = 2.0;
        }
        let root: NodeRef = create_display_object();
        let shape: NodeRef = shape;
        add_node_child(&root, &shape);
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 7, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 8, 1), [0, 0, 0, 0]);
    }

    #[test]
    fn draws_nothing_without_commands() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_scale9_shape(&test_default::<ShapeScale9Grid>());
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_scale9_shape(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
    }
}
