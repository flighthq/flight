use std::sync::{Arc, Mutex};

use flight_render::RenderRegistryTable;
use flight_scene2d_canvas::*;

use crate::support::*;

mod acquire_canvas_texture_resolver_surface {
    use super::*;

    #[test]
    fn lends_surfaces_from_the_canvas_host() {
        let canvas = create_test_canvas(1.0, 1.0);
        let surface = acquire_canvas_texture_resolver_surface(&canvas.resolvers, 5.0, 3.0).unwrap();
        let context = surface.read().unwrap().context.handle.clone();
        assert_eq!(
            (context.get_canvas_width(), context.get_canvas_height()),
            (5, 3)
        );
        assert!(acquire_canvas_texture_resolver_surface(&canvas.resolvers, 0.0, 3.0).is_none());
    }
}

mod create_canvas_texture_resolvers {
    use super::*;

    #[test]
    fn holds_the_canvas_host_it_is_given() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host);
        let resolvers = create_canvas_texture_resolvers(host.clone());
        assert!(std::sync::Arc::ptr_eq(
            &resolvers.canvas_host.provider,
            &host.provider
        ));
        assert!(acquire_canvas_texture_resolver_surface(&resolvers, 2.0, 2.0).is_some());
    }
}

mod are_canvas_texture_resolver_guards_enabled {
    use super::*;

    #[test]
    fn reflects_enablement_through_the_shared_registry() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        assert!(!are_canvas_texture_resolver_guards_enabled(&state));
        flight_render::enable_render_registries_guards(&mut state, None);
        assert!(are_canvas_texture_resolver_guards_enabled(&state));
    }
}

mod destroy_canvas_texture_resolvers {
    use super::*;

    #[test]
    fn frees_every_lent_surface_and_keeps_lending() {
        let canvas = create_test_canvas(1.0, 1.0);
        let surface = acquire_canvas_texture_resolver_surface(&canvas.resolvers, 4.0, 4.0).unwrap();
        let context = surface.read().unwrap().context.handle.clone();
        destroy_canvas_texture_resolvers(&canvas.resolvers);
        assert_eq!(context.get_canvas_width(), 0);
        assert!(acquire_canvas_texture_resolver_surface(&canvas.resolvers, 2.0, 2.0).is_some());
    }
}

mod enable_canvas_texture_resolver_guards {
    use super::*;

    #[test]
    fn repeated_enable_records_one_miss_on_the_owning_state() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        enable_canvas_texture_resolver_guards(&mut state, None);
        enable_canvas_texture_resolver_guards(&mut state, None);
        assert!(flight_render::are_render_registries_guards_enabled(&state));
        let texture = create_test_image_texture(&canvas, 1, 1, &[0, 0, 0, 255]);
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_none());
        emit_canvas_render_state_texture_misses(&mut state);
        let report = flight_render::explain_render_registries_misses(&state);
        assert_eq!(report.misses.len(), 1);
    }
}

mod register_canvas_texture_resolver {
    use super::*;

    #[test]
    fn registers_replaces_and_removes_a_kind() {
        let canvas = create_test_canvas(1.0, 1.0);
        let texture = create_test_image_texture(&canvas, 1, 1, &[0, 0, 0, 255]);
        let resolver: CanvasTextureResolver = Arc::new(|_, _| None);
        register_canvas_texture_resolver(&canvas.resolvers, "image".to_string(), Some(resolver));
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_none());
        register_canvas_image_texture_resolver(&canvas.resolvers);
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_some());
        register_canvas_texture_resolver(&canvas.resolvers, "image".to_string(), None);
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_none());
    }
}

mod resolve_canvas_texture {
    use super::*;

    #[test]
    fn resolves_nothing_once_destroyed() {
        let canvas = create_test_canvas(1.0, 1.0);
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let texture = create_test_image_texture(&canvas, 1, 1, &[0, 0, 0, 255]);
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_some());
        destroy_canvas_texture_resolvers(&canvas.resolvers);
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_none());
    }
}

mod set_canvas_texture_resolver_miss {
    use super::*;

    #[test]
    fn reports_kinds_with_no_resolver() {
        let canvas = create_test_canvas(1.0, 1.0);
        let misses = Arc::new(Mutex::new(Vec::new()));
        let seen = misses.clone();
        let miss: CanvasTextureResolverMiss = Arc::new(move |table, kind| {
            seen.lock().unwrap().push((table, kind));
        });
        set_canvas_texture_resolver_miss(&canvas.resolvers, Some(miss));
        let texture = create_test_image_texture(&canvas, 1, 1, &[0, 0, 0, 255]);
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_none());
        set_canvas_texture_resolver_miss(&canvas.resolvers, None);
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_none());
        let misses = misses.lock().unwrap();
        assert_eq!(
            *misses,
            vec![(RenderRegistryTable::TextureResolver, "image".to_string())]
        );
    }
}
