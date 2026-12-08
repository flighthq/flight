use flight_node::{NodeRef, add_node_child};
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;
use flight_tilemap::create_tilemap;

use crate::support::*;

mod draw_canvas_tilemap {
    use super::*;

    fn create_test_tilemap(
        canvas: &TestCanvas,
        columns: i32,
        rows: i32,
        tiles: Vec<i16>,
    ) -> NodeRef {
        let tilemap = create_tilemap();
        {
            let mut tilemap = tilemap.write().unwrap();
            tilemap.data.atlas = Some(create_test_atlas(canvas));
            tilemap.data.columns = columns;
            tilemap.data.rows = rows;
            tilemap.data.tile_width = 2.0;
            tilemap.data.tile_height = 1.0;
            tilemap.data.tiles = tiles;
        }
        return tilemap;
    }

    #[test]
    fn draws_each_cell_scaled_into_its_tile() {
        let canvas = create_test_canvas(4.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_display_object();
        let tilemap = create_test_tilemap(&canvas, 2, 2, vec![1, -1, 2, 0]);
        add_node_child(&root, &tilemap);
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 2, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 3, 1), [255, 0, 0, 255]);
    }

    #[test]
    fn draws_nothing_without_cells() {
        let canvas = create_test_canvas(2.0, 1.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root = create_test_tilemap(&canvas, 0, 1, Vec::new());
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_tilemap(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
    }
}
