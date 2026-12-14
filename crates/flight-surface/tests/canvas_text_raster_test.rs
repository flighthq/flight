//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_font::{GlyphAntialiasing, GlyphHinting};
use flight_surface::contract::*;

use crate::flight_surface_canvas_surface_test::capability;

fn surface() -> SurfaceRef {
    return allocate_surface::<CanvasSurface>(None);
}

fn create_test_canvas_capability() -> HostCanvasCapability {
    return capability(
        None,
        None,
        Arc::new(Mutex::new(Vec::new())),
        Arc::new(Mutex::new(Vec::new())),
        Arc::new(Mutex::new(Vec::new())),
    );
}

mod create_canvas_text_raster {
    use super::*;

    #[test]
    fn defaults_to_greyscale_light_hinting_and_fractional_positioning() {
        assert_eq!(
            create_canvas_text_raster(),
            CanvasTextRaster {
                antialiasing: GlyphAntialiasing::Greyscale,
                fractional_positioning: true,
                hinting: GlyphHinting::Light,
            }
        );
    }
}

mod create_canvas_text_raster_explanation {
    use super::*;

    #[test]
    fn starts_applied_with_nothing_unsupported() {
        let explanation = create_canvas_text_raster_explanation();
        assert_eq!(
            explanation.reason,
            CanvasTextRasterExplanationReason::Applied
        );
        assert!(explanation.unsupported.is_empty());
    }
}

mod explain_canvas_text_raster {
    use super::*;

    #[test]
    fn names_every_setting_a_platform_rasterized_canvas_leaves_unapplied() {
        let mut explanation = create_canvas_text_raster_explanation();
        explanation.unsupported.push("stale".to_string());
        let host_canvas = create_test_canvas_capability();
        explain_canvas_text_raster(&mut explanation, &host_canvas, &create_canvas_text_raster());
        assert_eq!(
            explanation.reason,
            CanvasTextRasterExplanationReason::PlatformRasterizesText
        );
        assert_eq!(
            explanation.unsupported,
            vec!["antialiasing", "fractionalPositioning", "hinting"]
        );
    }

    #[test]
    fn reports_a_canvas_with_a_text_raster_seam_as_applied() {
        let mut explanation = create_canvas_text_raster_explanation();
        explanation.unsupported.push("stale".to_string());
        let mut host_canvas = create_test_canvas_capability();
        host_canvas.set_text_raster = Some(Arc::new(|_surface, _raster| true));
        explain_canvas_text_raster(&mut explanation, &host_canvas, &create_canvas_text_raster());
        assert_eq!(
            explanation.reason,
            CanvasTextRasterExplanationReason::Applied
        );
        assert!(explanation.unsupported.is_empty());
    }
}

mod set_canvas_text_raster {
    use super::*;

    #[test]
    fn forwards_the_surface_and_raster_to_the_host_seam() {
        let seen = Arc::new(Mutex::new(None));
        let recorded = seen.clone();
        let mut host_canvas = create_test_canvas_capability();
        host_canvas.set_text_raster = Some(Arc::new(move |_surface, raster| {
            *recorded.lock().unwrap() = Some(*raster);
            return true;
        }));
        let raster = CanvasTextRaster {
            antialiasing: GlyphAntialiasing::None,
            fractional_positioning: false,
            hinting: GlyphHinting::Full,
        };
        assert!(set_canvas_text_raster(&host_canvas, &surface(), &raster));
        assert_eq!(*seen.lock().unwrap(), Some(raster));
    }

    #[test]
    fn returns_false_on_a_host_whose_platform_rasterizes_text() {
        let host_canvas = create_test_canvas_capability();
        assert!(!set_canvas_text_raster(
            &host_canvas,
            &surface(),
            &create_canvas_text_raster()
        ));
    }
}
