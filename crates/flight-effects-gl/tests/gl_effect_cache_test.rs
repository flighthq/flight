//! flight-compiler: target-native

use std::sync::Arc;

use flight_effects_gl::{bake_gl_effect_cache, invalidate_gl_effect_cache};
use flight_node::NodeRef;
use flight_render::{
    RenderCacheRefreshOptions, create_shared_render_cache, get_render_proxy_cache, use_render_cache,
};
use flight_render_gl::create_gl_render_texture_pool;
use flight_scene2d_gl::contract::{create_gl_cache_state, get_gl_render_cache_target};

fn cache_proxies() -> flight_render::RenderProxies2D<flight_render_gl::GlRenderState> {
    flight_render::RenderProxies2D {
        entries: Vec::new(),
        by_uid: std::collections::HashMap::new(),
        temp_stack: Vec::new(),
    }
}

fn source_node() -> NodeRef {
    flight_scene2d::create_display_object()
}

mod bake_gl_effect_cache {
    use super::*;
    #[test]
    fn reserves_padding_without_installing_a_proxy() {
        let mut state = crate::gl_test_helper::make_state();
        let mut other = create_gl_cache_state(&state, None);
        let source = source_node();
        let options = RenderCacheRefreshOptions {
            padding: Some(7.),
            min_width: None,
            min_height: None,
        };
        let cache = bake_gl_effect_cache(
            &mut state,
            &mut other,
            &mut cache_proxies(),
            &mut create_gl_render_texture_pool(),
            &source,
            &[],
            Some(&options),
        );
        let target = get_gl_render_cache_target(&state, &cache).unwrap();
        assert!(target.borrow().axes.width >= 14);
        assert!(get_render_proxy_cache(&state, &source).is_none());
        invalidate_gl_effect_cache(&mut state, &source, &create_shared_render_cache(cache));
    }
}
mod invalidate_gl_effect_cache {
    use super::*;
    #[test]
    fn preserves_a_newer_replacement() {
        let mut state = crate::gl_test_helper::make_state();
        let mut other = create_gl_cache_state(&state, None);
        let source = source_node();
        let mut pool = create_gl_render_texture_pool();
        let mut proxies = cache_proxies();
        let old = create_shared_render_cache(bake_gl_effect_cache(
            &mut state,
            &mut other,
            &mut proxies,
            &mut pool,
            &source,
            &[],
            None,
        ));
        use_render_cache(&mut state, &source, old.clone());
        let next = create_shared_render_cache(bake_gl_effect_cache(
            &mut state,
            &mut other,
            &mut proxies,
            &mut pool,
            &source,
            &[],
            None,
        ));
        use_render_cache(&mut state, &source, next.clone());
        invalidate_gl_effect_cache(&mut state, &source, &old);
        assert!(get_gl_render_cache_target(&state, &old.read().unwrap()).is_none());
        assert!(Arc::ptr_eq(
            &get_render_proxy_cache(&state, &source).unwrap(),
            &next
        ));
        invalidate_gl_effect_cache(&mut state, &source, &next);
        assert!(get_render_proxy_cache(&state, &source).is_none());
    }
}
