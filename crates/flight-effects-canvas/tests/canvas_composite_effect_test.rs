use flight_effects::{CompositeEffect, create_composite_effect};
use flight_effects_canvas::*;

use crate::support::*;

const LAYER: [u8; 4] = [0, 0, 255, 255];
const BACKDROP: [u8; 4] = [255, 0, 0, 255];

// The layer covers columns 1..3 and the backdrop columns 0..2 of a 3x1 target; reads back each column.
fn composite(operator: &str, with_backdrop: bool) -> [[u8; 4]; 3] {
    let mut canvas = create_test_canvas();
    let source = create_test_target_with_rect(&canvas, 3, 1, (1, 0, 2, 1), LAYER);
    let backdrop = create_test_target_with_rect(&canvas, 3, 1, (0, 0, 2, 1), BACKDROP);
    let dest = create_test_target_filled(&canvas, 3, 1, [9, 9, 9, 255]);
    if with_backdrop {
        register_canvas_blend_effect_backdrop(&mut canvas.state, "scene", &backdrop);
    }
    let mut effect: CompositeEffect = read_test_effect(&create_composite_effect());
    effect.operator = operator.to_string();
    effect.backdrop_key = Some("scene".to_string());
    apply_composite_effect_to_canvas(
        &canvas.state,
        &source.read().unwrap(),
        &dest.read().unwrap(),
        &effect,
    );
    return [0, 1, 2].map(|x| read_test_pixel(&dest, x, 0));
}

const CLEAR: [u8; 4] = [0, 0, 0, 0];

mod apply_composite_effect_to_canvas {
    use super::*;

    #[test]
    fn combines_coverage_with_the_operator() {
        assert_eq!(composite("SourceOver", true), [BACKDROP, LAYER, LAYER]);
        assert_eq!(
            composite("DestinationOver", true),
            [BACKDROP, BACKDROP, LAYER]
        );
        assert_eq!(composite("SourceIn", true), [CLEAR, LAYER, CLEAR]);
        assert_eq!(composite("Xor", true), [BACKDROP, CLEAR, LAYER]);
    }

    #[test]
    fn clears_both_inputs_for_clear() {
        assert_eq!(composite("Clear", true), [CLEAR, CLEAR, CLEAR]);
    }

    #[test]
    fn composites_against_transparency_without_a_backdrop() {
        assert_eq!(composite("SourceOver", false), [CLEAR, LAYER, LAYER]);
        assert_eq!(composite("SourceIn", false), [CLEAR, CLEAR, CLEAR]);
    }
}

mod canvas_composite_effect_runner {
    use super::*;

    #[test]
    fn composites_through_the_context_state() {
        let mut canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 3, 1, (1, 0, 2, 1), LAYER);
        let backdrop = create_test_target_with_rect(&canvas, 3, 1, (0, 0, 2, 1), BACKDROP);
        let dest = create_test_target(&canvas, 3, 1);
        register_canvas_blend_effect_backdrop(&mut canvas.state, "scene", &backdrop);
        let effect = create_composite_effect();
        {
            let mut guard = effect.write().unwrap();
            guard.operator = "DestinationOut".to_string();
            guard.backdrop_key = Some("scene".to_string());
        }
        let mut pool = create_test_pool(&canvas);
        canvas_composite_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert_eq!(read_test_pixel(&dest, 0, 0), BACKDROP);
        assert_eq!(read_test_pixel(&dest, 1, 0), CLEAR);
    }
}

mod get_canvas_composite_effect_operation {
    use super::*;

    #[test]
    fn renames_each_porter_duff_operator() {
        let expected = [
            ("Copy", "copy"),
            ("DestinationAtop", "destination-atop"),
            ("DestinationIn", "destination-in"),
            ("DestinationOut", "destination-out"),
            ("DestinationOver", "destination-over"),
            ("SourceAtop", "source-atop"),
            ("SourceIn", "source-in"),
            ("SourceOut", "source-out"),
            ("SourceOver", "source-over"),
            ("Xor", "xor"),
        ];
        for (operator, operation) in expected {
            assert_eq!(get_canvas_composite_effect_operation(operator), operation);
        }
        assert_eq!(
            get_canvas_composite_effect_operation("Clear"),
            "source-over"
        );
        assert_eq!(
            get_canvas_composite_effect_operation("vendor:Mask"),
            "source-over"
        );
    }
}

mod register_canvas_composite_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_composite_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "CompositeEffect"));
    }
}
