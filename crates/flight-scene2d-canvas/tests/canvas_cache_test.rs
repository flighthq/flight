use std::sync::{Arc, RwLock};

use flight_clip::create_clip_region_from_rectangle;
use flight_entity::Ref;
use flight_geometry::create_rectangle;
use flight_node::{NodeRef, add_node_child, remove_node_child};
use flight_render::{
    RENDER_CACHE_KIND, RenderCache, RenderCacheRefreshOptions, RenderProxies2D,
    Scene3DGraphSyncPolicy, create_render_cache, use_render_cache,
};
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;

use crate::support::*;

fn create_test_cache() -> Ref<RenderCache> {
    return Arc::new(RwLock::new(create_render_cache()));
}

// A container at x = 3 holding a 2x2 red shape that measures its bounds, under a root.
fn create_test_cached_scene() -> (NodeRef, NodeRef, NodeRef) {
    let root: NodeRef = create_display_object();
    let container = create_display_object();
    container.write().unwrap().x = 3.0;
    let container: NodeRef = container;
    let shape = create_test_filled_shape(0xff0000ff, 2.0, 2.0);
    let bounds_state = shape.read().unwrap().data.bounds_state.clone();
    flight_shape::register_default_shape_bounds_commands(&bounds_state);
    let shape: NodeRef = shape;
    add_node_child(&container, &shape);
    add_node_child(&root, &container);
    return (root, container, shape);
}

mod create_canvas_cache_state {
    use super::*;

    #[test]
    fn snapshots_renderers_and_policy_but_keeps_its_own_passes() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut owner = create_test_scene_render_state(&canvas);
        enable_canvas_clip(&mut owner);
        owner.render.pixel_ratio = 2.0;
        owner.render.round_pixels = true;
        let cache_state = create_canvas_cache_state(&owner);
        assert_eq!(
            cache_state.registries.node_renderers.entries.len(),
            owner.registries.node_renderers.entries.len()
        );
        assert!(cache_state.registries.clip_hooks.is_some());
        assert_eq!(cache_state.render.pixel_ratio, 2.0);
        assert!(cache_state.render.round_pixels);
        assert!(Arc::ptr_eq(
            get_canvas_render_state_texture_resolvers(&cache_state),
            get_canvas_render_state_texture_resolvers(&owner)
        ));
        assert!(cache_state.context.is_none());
        assert_eq!(
            cache_state.canvas_runtime.effects.entries.len(),
            owner.canvas_runtime.effects.entries.len()
        );
    }
}

mod destroy_canvas_cache_state {
    use super::*;

    #[test]
    fn leaves_the_shared_resolver_set_resolving_for_the_owner() {
        let canvas = create_test_canvas(6.0, 2.0);
        let mut owner = create_test_scene_render_state(&canvas);
        let mut cache_state = create_canvas_cache_state(&owner);
        let mut proxies: RenderProxies2D<CanvasRenderState> = test_default();
        destroy_canvas_cache_state(&mut cache_state, &mut proxies);
        destroy_canvas_cache_state(&mut cache_state, &mut proxies);
        assert!(cache_state.canvas_runtime.destroyed);
        let pixels = [255, 0, 0, 255];
        let texture = create_test_image_texture(&canvas, 1, 1, &pixels);
        let sprite = flight_scene2d::create_sprite();
        sprite.write().unwrap().data.texture = Some(texture);
        let sprite: NodeRef = sprite;
        render_test_scene(&canvas, &mut owner, &sprite, None);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [255, 0, 0, 255]);
    }
}

mod destroy_canvas_render_cache_target {
    use super::*;

    #[test]
    fn returns_the_surface_and_forgets_the_target() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        let cache = create_render_cache();
        let target = ensure_canvas_render_cache_target(&mut state, &cache, 4.0, 4.0);
        destroy_canvas_render_cache_target(&mut state, &cache);
        destroy_canvas_render_cache_target(&mut state, &cache);
        assert_eq!(target.read().unwrap().width, 0);
        assert!(get_canvas_render_cache_target(&state, &cache).is_none());
    }
}

mod enable_canvas_render_cache {
    use super::*;

    #[test]
    fn registers_the_renderer_for_the_render_cache_kind() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_canvas_render_state(&canvas);
        enable_canvas_render_cache(&mut state);
        let renderer = state
            .registries
            .node_renderers
            .entries
            .get(RENDER_CACHE_KIND);
        assert!(renderer.is_some_and(|value| std::ptr::eq(*value, &CANVAS_RENDER_CACHE_RENDERER)));
    }
}

mod ensure_canvas_render_cache_target {
    use super::*;

    #[test]
    fn allocates_then_resizes_the_same_target_per_state() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut first = create_test_scene_render_state(&canvas);
        let mut second = create_test_scene_render_state(&canvas);
        let cache = create_render_cache();
        let target = ensure_canvas_render_cache_target(&mut first, &cache, 3.5, 2.0);
        assert_eq!(
            (target.read().unwrap().width, target.read().unwrap().height),
            (4, 2)
        );
        let resized = ensure_canvas_render_cache_target(&mut first, &cache, 8.0, 6.0);
        assert!(Arc::ptr_eq(&target, &resized));
        assert_eq!(target.read().unwrap().width, 8);
        let other = ensure_canvas_render_cache_target(&mut second, &cache, 8.0, 6.0);
        assert!(!Arc::ptr_eq(&target, &other));
    }

    #[test]
    fn destroys_every_target_when_the_owning_state_is_destroyed() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        let first = ensure_canvas_render_cache_target(&mut state, &create_render_cache(), 2.0, 2.0);
        let second =
            ensure_canvas_render_cache_target(&mut state, &create_render_cache(), 3.0, 3.0);
        let mut proxies: RenderProxies2D<CanvasRenderState> = test_default();
        destroy_canvas_render_state(&mut state, &mut proxies);
        assert_eq!(first.read().unwrap().width, 0);
        assert_eq!(second.read().unwrap().width, 0);
    }
}

mod get_canvas_render_cache_target {
    use super::*;

    #[test]
    fn returns_nothing_until_a_target_is_allocated() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        let cache = create_render_cache();
        assert!(get_canvas_render_cache_target(&state, &cache).is_none());
        let target = ensure_canvas_render_cache_target(&mut state, &cache, 2.0, 2.0);
        let found = get_canvas_render_cache_target(&state, &cache).unwrap();
        assert!(Arc::ptr_eq(&target, &found));
    }
}

mod refresh_canvas_render_cache {
    use super::*;

    // The cached node's own clip maps in its own space: a nonzero cache origin under a scaled parent
    // must not shift it.
    #[test]
    fn composites_a_cached_clip_in_the_node_space_under_a_scaled_parent() {
        let canvas = create_test_canvas(100.0, 8.0);
        let mut screen = create_test_scene_render_state(&canvas);
        enable_canvas_render_cache(&mut screen);
        enable_canvas_clip(&mut screen);
        let mut cache_state = create_canvas_cache_state(&screen);
        let mut cache_proxies: RenderProxies2D<CanvasRenderState> = test_default();
        let cache = create_test_cache();
        let root: NodeRef = create_display_object();
        let parent = create_display_object();
        parent.write().unwrap().scale_x = 2.0;
        parent.write().unwrap().scale_y = 2.0;
        let parent: NodeRef = parent;
        let container = create_display_object();
        container.write().unwrap().clip = Some(create_clip_region_from_rectangle(
            &create_rectangle(10.0, 0.0, 20.0, 2.0),
        ));
        let container: NodeRef = container;
        // A 40x2 red shape at local x = 5, so the cache origin is (5, 0).
        let shape = create_test_filled_shape(0xff0000ff, 40.0, 2.0);
        shape.write().unwrap().x = 5.0;
        let bounds_state = shape.read().unwrap().data.bounds_state.clone();
        flight_shape::register_default_shape_bounds_commands(&bounds_state);
        let shape: NodeRef = shape;
        add_node_child(&container, &shape);
        add_node_child(&parent, &container);
        add_node_child(&root, &parent);
        refresh_canvas_render_cache(
            &mut screen,
            &mut cache_state,
            &mut cache_proxies,
            &cache,
            &container,
            None,
        );
        use_render_cache(&mut screen, &container, cache.clone());
        render_test_scene(&canvas, &mut screen, &root, None);
        // Local clip x 10..30 under scale 2 is device x 20..60. A clip shifted by the cache origin
        // would cover device 30..70 instead.
        assert_eq!(get_test_pixel(&canvas, 15, 1), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 25, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 55, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 65, 1), [0, 0, 0, 0]);
    }

    // The bake leaves out the node's own alpha and the composite applies node times parent alpha
    // once, as group opacity: 0.5 under a 0.8 parent is 0.4, not 0.5 * 0.4.
    #[test]
    fn composites_a_cached_node_alpha_once_with_its_parent_alpha() {
        let canvas = create_test_canvas(8.0, 4.0);
        let mut screen = create_test_scene_render_state(&canvas);
        enable_canvas_render_cache(&mut screen);
        let mut cache_state = create_canvas_cache_state(&screen);
        let mut cache_proxies: RenderProxies2D<CanvasRenderState> = test_default();
        let cache = create_test_cache();
        let root = create_display_object();
        root.write().unwrap().alpha = 0.8;
        let root: NodeRef = root;
        let container = create_display_object();
        container.write().unwrap().alpha = 0.5;
        container.write().unwrap().x = 3.0;
        let container: NodeRef = container;
        let shape = create_test_filled_shape(0xff0000ff, 2.0, 2.0);
        let bounds_state = shape.read().unwrap().data.bounds_state.clone();
        flight_shape::register_default_shape_bounds_commands(&bounds_state);
        let shape: NodeRef = shape;
        add_node_child(&container, &shape);
        add_node_child(&root, &container);
        refresh_canvas_render_cache(
            &mut screen,
            &mut cache_state,
            &mut cache_proxies,
            &cache,
            &container,
            None,
        );
        use_render_cache(&mut screen, &container, cache.clone());
        render_test_scene(&canvas, &mut screen, &root, None);
        let alpha = i32::from(get_test_pixel(&canvas, 3, 0)[3]);
        assert!(
            (alpha - 102).abs() <= 2,
            "composited alpha {alpha}, expected about 102"
        );
    }

    #[test]
    fn bakes_the_subtree_and_composites_it_in_place() {
        let canvas = create_test_canvas(8.0, 4.0);
        let mut screen = create_test_scene_render_state(&canvas);
        enable_canvas_render_cache(&mut screen);
        let mut cache_state = create_canvas_cache_state(&screen);
        let mut cache_proxies: RenderProxies2D<CanvasRenderState> = test_default();
        let cache = create_test_cache();
        let (root, container, shape) = create_test_cached_scene();
        let options = RenderCacheRefreshOptions {
            padding: Some(1.0),
            min_width: None,
            min_height: None,
        };
        let baked = refresh_canvas_render_cache(
            &mut screen,
            &mut cache_state,
            &mut cache_proxies,
            &cache,
            &container,
            Some(&options),
        );
        assert!(baked);
        let target = get_canvas_render_cache_target(&screen, &cache.read().unwrap()).unwrap();
        assert_eq!(target.read().unwrap().width, 4);
        // The live child is gone, so whatever draws is the baked content.
        remove_node_child(&container, &shape);
        use_render_cache(&mut screen, &container, cache.clone());
        render_test_scene(&canvas, &mut screen, &root, None);
        assert_eq!(get_test_pixel(&canvas, 2, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 4, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 5, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 3, 2), [0, 0, 0, 0]);
    }

    #[test]
    fn skips_the_bake_under_requires_invalidation_when_nothing_changed() {
        let canvas = create_test_canvas(8.0, 4.0);
        let mut screen = create_test_scene_render_state(&canvas);
        screen.render.scene_graph_sync_policy = Scene3DGraphSyncPolicy::RequiresInvalidation;
        let mut cache_state = create_canvas_cache_state(&screen);
        let mut cache_proxies: RenderProxies2D<CanvasRenderState> = test_default();
        let cache = create_test_cache();
        let (_root, container, _shape) = create_test_cached_scene();
        let mut refresh = || {
            return refresh_canvas_render_cache(
                &mut screen,
                &mut cache_state,
                &mut cache_proxies,
                &cache,
                &container,
                None,
            );
        };
        assert!(refresh());
        assert!(!refresh());
    }
}

mod release_canvas_render_cache {
    use super::*;

    #[test]
    fn returns_the_surface_and_forgets_the_target() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        let cache = create_render_cache();
        let target = ensure_canvas_render_cache_target(&mut state, &cache, 4.0, 4.0);
        release_canvas_render_cache(&mut state, &cache);
        assert_eq!(target.read().unwrap().height, 0);
        assert!(get_canvas_render_cache_target(&state, &cache).is_none());
    }
}
