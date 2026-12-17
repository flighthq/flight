//! flight-compiler: target-native

use std::sync::Arc;

use flight_effects_wgpu::{bake_wgpu_effect_cache, invalidate_wgpu_effect_cache};
use flight_node::NodeRef;
use flight_render::{
    RenderCacheRefreshOptions, create_shared_render_cache, get_render_proxy_cache, use_render_cache,
};
use flight_render_wgpu::create_wgpu_render_texture_pool;
use flight_scene2d_wgpu::contract::{create_wgpu_cache_state_value, get_wgpu_render_cache_target};

fn source_node() -> NodeRef {
    flight_scene2d::create_display_object()
}

mod bake_wgpu_effect_cache {
    use super::*;
    #[test]
    fn reserves_padding_without_installing_a_proxy() {
        let mut state = crate::support::create_wgpu_render_state_for_test(None);
        let device = state.device_state.clone();
        let mut other = create_wgpu_cache_state_value(&mut state, &device, None);
        let source = source_node();
        let options = RenderCacheRefreshOptions {
            padding: Some(7.),
            min_width: None,
            min_height: None,
        };
        let cache = bake_wgpu_effect_cache(
            &mut state,
            &mut other,
            &mut crate::support::test_default(),
            &mut create_wgpu_render_texture_pool(),
            &source,
            &[],
            Some(&options),
        );
        let target = get_wgpu_render_cache_target(&mut state, &cache).unwrap();
        assert!(target.read().unwrap().width >= 14);
        assert!(get_render_proxy_cache(&state, &source).is_none());
        invalidate_wgpu_effect_cache(&mut state, &source, &create_shared_render_cache(cache));
    }
}
mod invalidate_wgpu_effect_cache {
    use super::*;
    #[test]
    fn preserves_a_newer_replacement() {
        let mut state = crate::support::create_wgpu_render_state_for_test(None);
        let device = state.device_state.clone();
        let mut other = create_wgpu_cache_state_value(&mut state, &device, None);
        let source = source_node();
        let mut pool = create_wgpu_render_texture_pool();
        let mut proxies = crate::support::test_default();
        let old = create_shared_render_cache(bake_wgpu_effect_cache(
            &mut state,
            &mut other,
            &mut proxies,
            &mut pool,
            &source,
            &[],
            None,
        ));
        use_render_cache(&mut state, &source, old.clone());
        let next = create_shared_render_cache(bake_wgpu_effect_cache(
            &mut state,
            &mut other,
            &mut proxies,
            &mut pool,
            &source,
            &[],
            None,
        ));
        use_render_cache(&mut state, &source, next.clone());
        invalidate_wgpu_effect_cache(&mut state, &source, &old);
        assert!(get_wgpu_render_cache_target(&mut state, &old.read().unwrap()).is_none());
        assert!(Arc::ptr_eq(
            &get_render_proxy_cache(&state, &source).unwrap(),
            &next
        ));
        invalidate_wgpu_effect_cache(&mut state, &source, &next);
        assert!(get_render_proxy_cache(&state, &source).is_none());
    }
}
