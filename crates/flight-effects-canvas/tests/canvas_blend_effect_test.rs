use flight_effects::{BlendEffect, create_blend_effect};
use flight_effects_canvas::*;

use crate::support::*;

const LAYER: [u8; 4] = [150, 100, 250, 255];
const BACKDROP: [u8; 4] = [100, 200, 50, 255];

fn blend(mode: &str, opacity: Option<f32>, with_backdrop: bool) -> [u8; 4] {
    let mut canvas = create_test_canvas();
    let source = create_test_target_filled(&canvas, 2, 2, LAYER);
    let dest = create_test_target(&canvas, 2, 2);
    let backdrop = create_test_target_filled(&canvas, 2, 2, BACKDROP);
    if with_backdrop {
        register_canvas_blend_effect_backdrop(&mut canvas.state, "scene", &backdrop);
    }
    let mut effect: BlendEffect = read_test_effect(&create_blend_effect());
    effect.mode = mode.to_string();
    effect.backdrop_key = Some("scene".to_string());
    effect.opacity = opacity;
    apply_blend_effect_to_canvas(
        &canvas.state,
        &source.read().unwrap(),
        &dest.read().unwrap(),
        &effect,
    );
    return read_test_pixel(&dest, 1, 1);
}

mod apply_blend_effect_to_canvas {
    use super::*;

    #[test]
    fn blends_the_layer_over_the_backdrop_with_the_mode() {
        assert_eq!(blend("Darken", None, true), [100, 100, 50, 255]);
        assert_eq!(blend("Lighten", None, true), [150, 200, 250, 255]);
        assert_eq!(blend("Difference", None, true), [50, 100, 200, 255]);
    }

    #[test]
    fn scales_the_layer_by_opacity() {
        assert_test_channel_near(blend("Darken", Some(0.5), true), [100, 150, 50, 255], 1);
    }

    #[test]
    fn passes_through_without_a_backdrop_and_for_an_unknown_mode() {
        assert_eq!(blend("Darken", None, false), LAYER);
        assert_eq!(blend("vendor:Glow", None, true), LAYER);
    }
}

mod canvas_blend_effect_runner {
    use super::*;

    #[test]
    fn blends_through_the_context_state() {
        let mut canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 1, 1, LAYER);
        let dest = create_test_target(&canvas, 1, 1);
        let backdrop = create_test_target_filled(&canvas, 1, 1, BACKDROP);
        register_canvas_blend_effect_backdrop(&mut canvas.state, "scene", &backdrop);
        let effect = create_blend_effect();
        {
            let mut guard = effect.write().unwrap();
            guard.mode = "Darken".to_string();
            guard.backdrop_key = Some("scene".to_string());
        }
        let mut pool = create_test_pool(&canvas);
        canvas_blend_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert_eq!(read_test_pixel(&dest, 0, 0), [100, 100, 50, 255]);
    }
}

mod get_canvas_blend_effect_backdrop {
    use super::*;

    #[test]
    fn finds_only_a_registered_key() {
        let mut canvas = create_test_canvas();
        let backdrop = create_test_target(&canvas, 1, 1);
        assert!(get_canvas_blend_effect_backdrop(&canvas.state, Some("scene")).is_none());
        register_canvas_blend_effect_backdrop(&mut canvas.state, "scene", &backdrop);
        let found = get_canvas_blend_effect_backdrop(&canvas.state, Some("scene")).unwrap();
        assert!(std::sync::Arc::ptr_eq(&found, &backdrop));
        assert!(get_canvas_blend_effect_backdrop(&canvas.state, None).is_none());
        assert!(get_canvas_blend_effect_backdrop(&canvas.state, Some("other")).is_none());
    }
}

mod get_canvas_blend_effect_composite_operation {
    use super::*;

    #[test]
    fn maps_every_advanced_mode_to_its_native_operation() {
        let expected = [
            ("Color", "color"),
            ("ColorBurn", "color-burn"),
            ("ColorDodge", "color-dodge"),
            ("Darken", "darken"),
            ("Difference", "difference"),
            ("Exclusion", "exclusion"),
            ("HardLight", "hard-light"),
            ("Hue", "hue"),
            ("Lighten", "lighten"),
            ("Luminosity", "luminosity"),
            ("Overlay", "overlay"),
            ("Saturation", "saturation"),
            ("SoftLight", "soft-light"),
        ];
        for (mode, operation) in expected {
            assert_eq!(get_canvas_blend_effect_composite_operation(mode), operation);
        }
        assert_eq!(
            get_canvas_blend_effect_composite_operation("vendor:Glow"),
            "source-over"
        );
    }
}

mod register_canvas_blend_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_blend_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "BlendEffect"));
    }
}

mod register_canvas_blend_effect_backdrop {
    use super::*;

    #[test]
    fn is_last_write_wins() {
        let mut canvas = create_test_canvas();
        let first = create_test_target(&canvas, 1, 1);
        let second = create_test_target(&canvas, 1, 1);
        register_canvas_blend_effect_backdrop(&mut canvas.state, "scene", &first);
        register_canvas_blend_effect_backdrop(&mut canvas.state, "scene", &second);
        let found = get_canvas_blend_effect_backdrop(&canvas.state, Some("scene")).unwrap();
        assert!(std::sync::Arc::ptr_eq(&found, &second));
    }
}

mod unregister_canvas_blend_effect_backdrop {
    use super::*;

    #[test]
    fn reports_whether_a_backdrop_was_present() {
        let mut canvas = create_test_canvas();
        let backdrop = create_test_target(&canvas, 1, 1);
        assert!(!unregister_canvas_blend_effect_backdrop(
            &mut canvas.state,
            "scene"
        ));
        register_canvas_blend_effect_backdrop(&mut canvas.state, "scene", &backdrop);
        assert!(unregister_canvas_blend_effect_backdrop(
            &mut canvas.state,
            "scene"
        ));
        assert!(get_canvas_blend_effect_backdrop(&canvas.state, Some("scene")).is_none());
    }
}
