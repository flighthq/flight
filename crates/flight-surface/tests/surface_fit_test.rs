//! flight-compiler: target-native

use flight_surface::*;

mod compute_surface_fit {
    use super::*;

    #[test]
    fn letterboxes_wide_content_under_contain() {
        let mut out = create_surface_fit();
        compute_surface_fit(
            &mut out,
            400.0,
            200.0,
            800.0,
            600.0,
            SurfaceFitMode::Contain,
        );
        assert_eq!(
            out,
            SurfaceFit {
                height: 400.0,
                scale: 2.0,
                width: 800.0,
                x: 0.0,
                y: 100.0
            }
        );
    }

    #[test]
    fn pillarboxes_tall_content_under_contain() {
        let mut out = create_surface_fit();
        compute_surface_fit(
            &mut out,
            300.0,
            600.0,
            800.0,
            600.0,
            SurfaceFitMode::Contain,
        );
        assert_eq!((out.scale, out.x, out.y), (1.0, 250.0, 0.0));
    }

    #[test]
    fn fills_and_crops_equally_under_cover() {
        let mut out = create_surface_fit();
        compute_surface_fit(&mut out, 400.0, 200.0, 800.0, 600.0, SurfaceFitMode::Cover);
        assert_eq!(
            out,
            SurfaceFit {
                height: 600.0,
                scale: 3.0,
                width: 1200.0,
                x: -200.0,
                y: 0.0
            }
        );
    }

    #[test]
    fn collapses_onto_the_centre_when_a_size_has_no_area() {
        let mut out = create_surface_fit();
        compute_surface_fit(&mut out, 0.0, 200.0, 800.0, 600.0, SurfaceFitMode::Contain);
        assert_eq!(
            (out.scale, out.width, out.x, out.y),
            (0.0, 0.0, 400.0, 300.0)
        );
    }
}

mod create_surface_fit {
    use super::*;

    #[test]
    fn starts_with_no_area_at_scale_one() {
        let out = create_surface_fit();
        assert_eq!((out.width, out.height, out.scale), (0.0, 0.0, 1.0));
    }
}
