use flight_effects::Effect;
use flight_effects_canvas::*;

use crate::support::*;

fn first_runner(_ctx: &mut CanvasEffectContext<'_>, _effect: &dyn Effect) {}

fn second_runner(_ctx: &mut CanvasEffectContext<'_>, _effect: &dyn Effect) {}

mod get_canvas_effect_runner {
    use super::*;

    #[test]
    fn returns_none_for_an_unregistered_kind() {
        let canvas = create_test_canvas();
        assert!(get_canvas_effect_runner(&canvas.state, "BlurEffect").is_none());
    }
}

mod has_canvas_effect_runner {
    use super::*;

    #[test]
    fn reports_only_registered_kinds() {
        let mut canvas = create_test_canvas();
        assert!(!has_canvas_effect_runner(&canvas.state, "BlurEffect"));
        register_canvas_effect(&mut canvas.state, "BlurEffect", first_runner);
        assert!(has_canvas_effect_runner(&canvas.state, "BlurEffect"));
        assert!(!has_canvas_effect_runner(&canvas.state, "BloomEffect"));
    }
}

mod register_canvas_effect {
    use super::*;

    #[test]
    fn replaces_the_table_and_is_last_write_wins() {
        let mut canvas = create_test_canvas();
        register_canvas_effect(&mut canvas.state, "BlurEffect", first_runner);
        let snapshot = canvas.state.canvas_runtime.effects.clone();
        register_canvas_effect(&mut canvas.state, "BlurEffect", second_runner);
        let registered = get_canvas_effect_runner(&canvas.state, "BlurEffect").unwrap();
        assert_eq!(registered as usize, second_runner as *const () as usize);
        assert_eq!(
            *snapshot.entries.get("BlurEffect").unwrap() as usize,
            first_runner as *const () as usize
        );
    }
}
