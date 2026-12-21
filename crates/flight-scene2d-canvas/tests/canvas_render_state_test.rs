use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use flight_render::{RenderProxies2D, RenderRegistryTable, enable_render_registry_signals};
use flight_scene2d_canvas::*;
use flight_signals::connect_signal;
use flight_texture::TextureFilter;

use crate::support::*;

mod create_canvas_render_state {
    use super::*;

    #[test]
    fn reads_its_options_and_shares_their_resolver_set() {
        let canvas = create_test_canvas(2.0, 2.0);
        let options = CanvasRenderStateOptions {
            canvas_texture_resolvers: Some(canvas.resolvers.clone()),
            image_smoothing_enabled: Some(false),
            image_smoothing_quality: Some("low".to_string()),
            pixel_ratio: Some(2.0),
            round_pixels: Some(true),
            ..test_default()
        };
        let state = create_canvas_render_state(Some(&options));
        assert!(Arc::ptr_eq(
            get_canvas_render_state_texture_resolvers(&state),
            &canvas.resolvers
        ));
        assert_eq!(state.render.pixel_ratio, 2.0);
        assert!(state.render.round_pixels);
        assert!(!state.canvas_runtime.image_smoothing_enabled);
        assert_eq!(state.canvas_runtime.image_smoothing_quality, "low");
        assert!(state.context.is_none());
        assert!(state.canvas_runtime.canvas_host.is_none());
    }

    #[test]
    fn creates_a_resolver_set_over_the_canvas_host() {
        let canvas = create_test_canvas(2.0, 2.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let options = CanvasRenderStateOptions {
            canvas_host: Some(host.clone()),
            ..test_default()
        };
        let state = create_canvas_render_state(Some(&options));
        let resolvers = get_canvas_render_state_texture_resolvers(&state);
        assert!(!Arc::ptr_eq(resolvers, &canvas.resolvers));
        assert!(Arc::ptr_eq(&resolvers.canvas_host.provider, &host.provider));
        assert!(state.canvas_runtime.image_smoothing_enabled);
        assert_eq!(state.canvas_runtime.image_smoothing_quality, "high");
    }

    #[test]
    fn throws_without_resolvers_or_a_canvas_host() {
        let message = get_test_thrown_message(|| create_canvas_render_state(None)).unwrap();
        assert!(message.contains("canvasHost"));
    }
}

mod create_canvas_render_state_runtime {
    use super::*;

    #[test]
    fn starts_with_no_pass_and_nothing_composited() {
        let canvas = create_test_canvas(1.0, 1.0);
        let runtime = create_canvas_render_state_runtime(canvas.resolvers.clone());
        assert!(runtime.current_alpha.is_nan());
        assert!(runtime.current_blend_mode.is_none());
        assert!(runtime.current_render_target.is_none());
        assert!(runtime.image_smoothing_enabled);
        assert!(!runtime.destroyed);
        assert!(Arc::ptr_eq(
            &runtime.canvas_texture_resolvers,
            &canvas.resolvers
        ));
    }
}

mod destroy_canvas_render_state {
    use super::*;

    #[test]
    fn runs_teardowns_once_and_frees_resolver_surfaces() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let runs = Arc::new(AtomicU32::new(0));
        let counter = runs.clone();
        register_canvas_render_state_teardown(
            &mut state,
            Box::new(move |_| {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
        );
        let surface = acquire_canvas_texture_resolver_surface(&canvas.resolvers, 3.0, 3.0).unwrap();
        let mut proxies: RenderProxies2D<CanvasRenderState> = test_default();
        destroy_canvas_render_state(&mut state, &mut proxies);
        destroy_canvas_render_state(&mut state, &mut proxies);
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert!(state.canvas_runtime.destroyed);
        assert_eq!(surface.read().unwrap().context.handle.get_canvas_width(), 0);
    }
}

mod emit_canvas_render_state_texture_misses {
    use super::*;

    #[test]
    fn reports_pending_resolver_misses_through_the_state_signal() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let signals = enable_render_registry_signals(&mut state);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        connect_signal(
            &signals.on_registry_miss,
            Arc::new(move |(table, kind): &(RenderRegistryTable, String)| {
                sink.lock().unwrap().push((*table, kind.clone()));
            }),
            None,
        );
        let texture = create_test_image_texture(&canvas, 1, 1, &[0, 0, 0, 255]);
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_none());
        assert!(seen.lock().unwrap().is_empty());
        emit_canvas_render_state_texture_misses(&mut state);
        emit_canvas_render_state_texture_misses(&mut state);
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].0, RenderRegistryTable::TextureResolver);
    }
}

mod get_canvas_render_state_runtime {
    use super::*;

    #[test]
    fn borrows_the_state_runtime() {
        let canvas = create_test_canvas(1.0, 1.0);
        let state = create_test_canvas_render_state(&canvas);
        let runtime = get_canvas_render_state_runtime(&state);
        assert!(std::ptr::eq(runtime, &state.canvas_runtime));
    }
}

mod get_canvas_render_state_texture_resolvers {
    use super::*;

    #[test]
    fn returns_the_state_resolver_set() {
        let canvas = create_test_canvas(1.0, 1.0);
        let state = create_test_canvas_render_state(&canvas);
        assert!(Arc::ptr_eq(
            get_canvas_render_state_texture_resolvers(&state),
            &canvas.resolvers
        ));
    }
}

mod register_canvas_render_state_teardown {
    use super::*;

    #[test]
    fn queues_teardowns_in_order() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let order = Arc::new(Mutex::new(Vec::new()));
        for index in 0..2 {
            let order = order.clone();
            register_canvas_render_state_teardown(
                &mut state,
                Box::new(move |_| order.lock().unwrap().push(index)),
            );
        }
        assert_eq!(state.canvas_runtime.teardowns.len(), 2);
        let mut proxies: RenderProxies2D<CanvasRenderState> = test_default();
        destroy_canvas_render_state(&mut state, &mut proxies);
        assert_eq!(*order.lock().unwrap(), vec![0, 1]);
    }
}

mod resolve_canvas_texture_smoothing {
    use super::*;

    #[test]
    fn smooths_only_when_allowed_and_not_nearest() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        assert!(resolve_canvas_texture_smoothing(
            &state,
            TextureFilter::Linear
        ));
        assert!(!resolve_canvas_texture_smoothing(
            &state,
            TextureFilter::Nearest
        ));
        state.render.allow_smoothing = false;
        assert!(!resolve_canvas_texture_smoothing(
            &state,
            TextureFilter::Linear
        ));
    }
}

mod set_canvas_global_alpha {
    use super::*;

    #[test]
    fn writes_alpha_only_when_it_changes() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let target = create_canvas_screen_render_target(&canvas.surface);
        let pass = begin_canvas_render_pass(&mut state, &target, None);
        set_canvas_global_alpha(&mut state, 0.5);
        assert_eq!(state.canvas_runtime.current_alpha, 0.5);
        fill_test_canvas(&state, "#ffffff");
        assert_eq!(get_test_pixel(&canvas, 0, 0)[3], 128);
        // A shadow that already reads the alpha skips the write, so the context keeps 0.5.
        state.canvas_runtime.current_alpha = 1.0;
        set_canvas_global_alpha(&mut state, 1.0);
        fill_test_canvas(&state, "#ffffff");
        assert_eq!(get_test_pixel(&canvas, 0, 0)[3], 192);
        end_canvas_render_pass(&mut state, pass);
    }
}

mod set_canvas_image_smoothing {
    use super::*;

    #[test]
    fn tracks_the_smoothing_switch() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        set_canvas_image_smoothing(&mut state, false);
        assert!(!state.canvas_runtime.image_smoothing_enabled);
        set_canvas_image_smoothing(&mut state, true);
        assert!(state.canvas_runtime.image_smoothing_enabled);
    }
}
