//! flight-compiler: target-native

use flight_clip::create_clip_region_from_rectangle;
use flight_geometry::{create_matrix, create_rectangle, multiply_matrix};
use flight_render::{
    RENDER_CACHE_KIND, RenderState, create_render_cache, create_shared_render_cache,
    use_render_cache,
};
use flight_render_wgpu::{get_wgpu_render_state_runtime, submit_wgpu_frame};
use flight_scene2d_wgpu::contract::*;

use crate::support::*;

mod enable_wgpu_clip_support {
    use super::*;

    #[test]
    fn sets_the_display_object_clip_hooks() {
        let mut state = create_wgpu_render_state_for_test(None);
        assert!(state.render_registries().clip_hooks.is_none());
        enable_wgpu_clip_support(&mut state);
        assert!(state.render_registries().clip_hooks.is_some());
    }

    #[test]
    fn maps_a_cached_node_clip_in_the_node_space_not_offset_by_its_cache_origin() {
        let mut state = create_test_state_in_pass();
        enable_wgpu_clip_support(&mut state);
        let object = flight_scene2d::create_display_object();
        object.write().unwrap().clip = Some(create_clip_region_from_rectangle(&create_rectangle(
            0.0, 0.0, 50.0, 50.0,
        )));
        let source: flight_node::NodeRef = object;
        // World transform under a translated and scaled parent, and a cache baked from a nonzero
        // origin.
        let world = create_matrix(1.5, 0.0, 0.0, 1.5, 20.0, 10.0);
        let mut cache = create_render_cache();
        cache.transform.tx = 20.0;
        cache.transform.ty = 30.0;
        let placement = cache.transform.clone();
        use_render_cache(&mut state, &source, create_shared_render_cache(cache));
        let mut cached = create_test_proxy_for(&mut state, &source);
        cached.clip_depth = 1;
        cached.kind = RENDER_CACHE_KIND.to_string();
        multiply_matrix(&mut cached.transform_2d, &world, &placement);
        let hooks = state.render_registries().clip_hooks.unwrap();

        (hooks.push_clip)(&mut state, &cached, &source);

        let current = get_wgpu_render_state_runtime(&state)
            .current_scissor_rect
            .unwrap();
        assert_eq!(
            (current.x, current.y, current.width, current.height),
            (20.0, 10.0, 75.0, 75.0)
        );
        submit_wgpu_frame(&mut state);
    }
}
