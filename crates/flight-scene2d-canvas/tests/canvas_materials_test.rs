use flight_scene2d_canvas::*;

use crate::support::*;

mod apply_canvas_blend_mode {
    use super::*;

    #[test]
    fn composites_the_mode_and_skips_an_unchanged_one() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let target = create_canvas_screen_render_target(&canvas.surface);
        let pass = begin_canvas_render_pass(&mut state, &target, None);
        fill_test_canvas(&state, "#808080");
        apply_canvas_blend_mode(&mut state, Some("Add"));
        assert_eq!(
            state.canvas_runtime.current_blend_mode.as_deref(),
            Some("Add")
        );
        fill_test_canvas(&state, "#404040");
        assert_eq!(get_test_pixel(&canvas, 0, 0), [192, 192, 192, 255]);
        apply_canvas_blend_mode(&mut state, Some("Vendor.Unknown"));
        fill_test_canvas(&state, "#102030");
        assert_eq!(get_test_pixel(&canvas, 0, 0), [16, 32, 48, 255]);
        end_canvas_render_pass(&mut state, pass);
    }
}

mod enable_canvas_blend_mode {
    use super::*;

    #[test]
    fn installs_the_canvas_application() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        assert!(state.apply_blend_mode.is_none());
        enable_canvas_blend_mode(&mut state);
        assert!(state.apply_blend_mode.is_some());
    }
}

mod get_canvas_blend_mode_composite_operation {
    use super::*;

    #[test]
    fn maps_fixed_and_advanced_modes() {
        assert_eq!(
            get_canvas_blend_mode_composite_operation("Add"),
            Some("lighter")
        );
        assert_eq!(
            get_canvas_blend_mode_composite_operation("Normal"),
            Some("source-over")
        );
        assert_eq!(
            get_canvas_blend_mode_composite_operation("SoftLight"),
            Some("soft-light")
        );
        assert_eq!(get_canvas_blend_mode_composite_operation("Nope"), None);
    }
}
