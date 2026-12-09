//! flight-compiler: target-native

use flight_render::get_or_create_render_proxy_2d;
use flight_scene2d_wgpu::contract::*;
use flight_trianglebatch::create_triangle_batch;

use crate::support::*;

mod get_wgpu_render_proxy_2d_color_matrix {
    use super::*;

    #[test]
    fn returns_none_without_a_color_adjustment() {
        let mut state = create_wgpu_render_state_for_test(None);
        let node: flight_node::NodeRef = create_triangle_batch();
        let mut proxies = prepare_test_scene(&mut state, &node);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &node);
        assert!(get_wgpu_render_proxy_2d_color_matrix(proxy).is_none());
    }
}

mod write_wgpu_render_proxy_2d_clip_matrix {
    use super::*;

    #[test]
    fn maps_local_origin_to_the_top_left_of_the_open_pass() {
        let mut state = create_wgpu_render_state_for_test(None);
        open_test_screen_pass(&mut state);
        let node: flight_node::NodeRef = create_triangle_batch();
        let mut proxies = prepare_test_scene(&mut state, &node);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &node);
        let matrix = write_wgpu_render_proxy_2d_clip_matrix(&state, proxy);
        assert_eq!((matrix[6], matrix[7], matrix[8]), (-1.0, 1.0, 1.0));
    }
}
