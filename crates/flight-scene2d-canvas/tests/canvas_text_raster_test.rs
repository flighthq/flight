use flight_scene2d_canvas::*;
use flight_surface::{
    CanvasTextRasterExplanationReason, create_canvas_text_raster,
    create_canvas_text_raster_explanation,
};
use flight_text::contract::TextRasterScaleMode;

use crate::support::{create_test_canvas, create_test_canvas_render_state, test_default};

mod apply_canvas_text_raster {
    use super::*;

    #[test]
    fn does_nothing_outside_a_pass() {
        let canvas = create_test_canvas(4.0, 4.0);
        let state = create_test_canvas_render_state(&canvas);
        apply_canvas_text_raster(&state, &create_canvas_text_raster());
        assert!(get_canvas_active_render_target(&state).is_none());
    }
}

mod explain_canvas_scene2d_text_raster {
    use super::*;

    #[test]
    fn leaves_only_a_fixed_raster_scale_unapplied_on_a_native_canvas_host() {
        let canvas = create_test_canvas(4.0, 4.0);
        let state = create_test_canvas_render_state(&canvas);
        let mut out = create_canvas_text_raster_explanation();
        let raster = create_canvas_text_raster();
        explain_canvas_scene2d_text_raster(&mut out, &state, &raster, TextRasterScaleMode::Display);
        assert_eq!(out.reason, CanvasTextRasterExplanationReason::Applied);
        assert!(out.unsupported.is_empty());
        explain_canvas_scene2d_text_raster(&mut out, &state, &raster, TextRasterScaleMode::Fixed);
        assert_eq!(out.unsupported, vec!["rasterScale"]);
    }

    #[test]
    fn names_every_glyph_setting_without_a_canvas_host_to_apply_it() {
        let canvas = create_test_canvas(4.0, 4.0);
        let options = CanvasRenderStateOptions {
            canvas_texture_resolvers: Some(canvas.resolvers.clone()),
            ..test_default()
        };
        let state = create_canvas_render_state(Some(&options));
        let mut out = create_canvas_text_raster_explanation();
        explain_canvas_scene2d_text_raster(
            &mut out,
            &state,
            &create_canvas_text_raster(),
            TextRasterScaleMode::Fixed,
        );
        assert_eq!(
            out.reason,
            CanvasTextRasterExplanationReason::PlatformRasterizesText
        );
        assert_eq!(
            out.unsupported,
            vec![
                "antialiasing",
                "fractionalPositioning",
                "hinting",
                "rasterScale"
            ]
        );
    }
}
