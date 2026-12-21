use std::sync::{Arc, Mutex};

use flight_geometry::{create_vector2, matrix_transform_point_xy};
use flight_node::{NodeRef, add_node_child};
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;
use flight_surface::{HostCanvasCapability, HostSurfaceResizeCapability, SurfaceRef};

use crate::support::*;

fn create_test_view(canvas: &TestCanvas, width: f64, height: f64, pixel_ratio: f64) -> CanvasView {
    let host: HostCanvasCapability =
        flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
    return create_canvas_view(&host, width, height, Some(pixel_ratio), None);
}

fn get_test_view_pixel(canvas: &TestCanvas, view: &CanvasView, x: u32, y: u32) -> [u8; 4] {
    let erased: SurfaceRef = view.surface.clone();
    let mut pixels = Vec::new();
    let (width, _) =
        flight_host_canvas::read_native_canvas_surface_pixels(&mut pixels, &canvas.host, &erased)
            .unwrap();
    let at = ((y * width + x) * 4) as usize;
    return [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]];
}

// Draws a 4x4 logical red square at logical (10, 20) under an unscaled root through the view.
fn render_test_view_square(view: &mut CanvasView) {
    let root: NodeRef = create_display_object();
    let square = create_test_filled_shape(0xff0000ff, 4.0, 4.0);
    {
        let mut square = square.write().unwrap();
        square.x = 10.0;
        square.y = 20.0;
    }
    let square: NodeRef = square;
    add_node_child(&root, &square);
    let mut proxies: flight_render::RenderProxies2D<CanvasRenderState> = test_default();
    flight_render::prepare_scene_2d_render(&mut view.state, &mut proxies, &root);
    let screen = view.screen.clone();
    let pass = begin_canvas_render_pass(&mut view.state, &screen, None);
    let transform = view.render_transform.clone();
    render_canvas_scene2d(
        &mut view.state,
        &mut proxies,
        &pass,
        &root,
        Some(&transform),
    );
    end_canvas_render_pass(&mut view.state, pass);
}

mod create_canvas_view {
    use super::*;

    #[test]
    fn rounds_a_fractional_backing_size_up() {
        let canvas = create_test_canvas(1.0, 1.0);
        let view = create_test_view(&canvas, 101.0, 51.0, 1.5);
        let screen = view.screen.read().unwrap();
        assert_eq!((screen.width, screen.height), (152, 77));
        assert_eq!(
            (view.width, view.height, view.pixel_ratio),
            (101.0, 51.0, 1.5)
        );
    }

    #[test]
    fn states_the_ratio_once_for_the_state_and_transform() {
        let canvas = create_test_canvas(1.0, 1.0);
        let view = create_test_view(&canvas, 480.0, 320.0, 2.0);
        assert_eq!(view.state.render.pixel_ratio, 2.0);
        let mut out = create_vector2(0.0, 0.0);
        matrix_transform_point_xy(&mut out, &view.render_transform, 10.0, 20.0);
        assert_eq!((out.x, out.y), (20.0, 40.0));
    }

    #[test]
    fn draws_logical_points_at_the_ratio_on_rounded_backings() {
        // At ratio r the square covers backing pixels [10r, 14r) x [20r, 24r).
        for (ratio, inside, outside) in [
            (1.0, (11, 21), (9, 19)),
            (1.5, (16, 31), (14, 29)),
            (1.25, (14, 26), (11, 24)),
            (2.0, (21, 41), (19, 39)),
        ] {
            let canvas = create_test_canvas(1.0, 1.0);
            let mut view = create_test_view(&canvas, 101.0, 51.0, ratio);
            render_test_view_square(&mut view);
            assert_eq!(
                (
                    ratio,
                    get_test_view_pixel(&canvas, &view, inside.0, inside.1)
                ),
                (ratio, [255, 0, 0, 255])
            );
            assert_eq!(
                (
                    ratio,
                    get_test_view_pixel(&canvas, &view, outside.0, outside.1)
                ),
                (ratio, [0, 0, 0, 0])
            );
            let far = ((14.0 * ratio).ceil() as u32, (24.0 * ratio).ceil() as u32);
            assert_eq!(
                (ratio, get_test_view_pixel(&canvas, &view, far.0, far.1)),
                (ratio, [0, 0, 0, 0])
            );
        }
    }
}

mod destroy_canvas_view {
    use super::*;

    #[test]
    fn disposes_the_screen_target() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host: HostCanvasCapability =
            flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let mut view = create_canvas_view(&host, 10.0, 10.0, Some(2.0), None);
        let mut proxies: flight_render::RenderProxies2D<CanvasRenderState> = test_default();
        destroy_canvas_view(&mut view, &mut proxies, &host);
        let screen = view.screen.read().unwrap();
        assert_eq!((screen.width, screen.height), (0, 0));
    }
}

mod resize_canvas_view {
    use super::*;

    fn create_recording_resize(seen: Arc<Mutex<Vec<(f32, f32)>>>) -> HostSurfaceResizeCapability {
        return HostSurfaceResizeCapability {
            provider: Arc::new(()),
            resize: Arc::new(move |_surface: &SurfaceRef, width: f32, height: f32| {
                seen.lock().unwrap().push((width, height));
            }),
        };
    }

    #[test]
    fn resizes_backing_target_state_and_transform_together() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut view = create_test_view(&canvas, 100.0, 50.0, 1.0);
        let seen = Arc::new(Mutex::new(Vec::new()));
        resize_canvas_view(
            &mut view,
            &create_recording_resize(seen.clone()),
            101.0,
            51.0,
            1.25,
        );
        assert_eq!(*seen.lock().unwrap(), vec![(127.0, 64.0)]);
        {
            let screen = view.screen.read().unwrap();
            assert_eq!((screen.width, screen.height), (127, 64));
        }
        assert_eq!(
            (view.pixel_ratio, view.state.render.pixel_ratio),
            (1.25, 1.25)
        );
        assert_eq!(
            (view.render_transform.a, view.render_transform.d),
            (1.25, 1.25)
        );
    }

    #[test]
    fn leaves_the_backing_alone_when_the_rounded_size_is_unchanged() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut view = create_test_view(&canvas, 100.0, 50.0, 2.0);
        let seen = Arc::new(Mutex::new(Vec::new()));
        resize_canvas_view(
            &mut view,
            &create_recording_resize(seen.clone()),
            99.9,
            49.9,
            2.0,
        );
        assert!(seen.lock().unwrap().is_empty());
        assert_eq!((view.width, view.height), (99.9, 49.9));
    }
}
