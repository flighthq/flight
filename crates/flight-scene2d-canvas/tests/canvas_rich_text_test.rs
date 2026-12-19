use flight_node::NodeRef;
use flight_scene2d_canvas::{draw_canvas_rich_text, end_canvas_render_pass};
use flight_text::{create_rich_text, get_rich_text_default_text_format, set_rich_text_string};

use crate::support::{begin_test_proxy_pass, create_test_scene_render_state, get_test_pixel};
use crate::text_support::create_test_text_canvas;

mod draw_canvas_rich_text {
    use super::*;

    // "A\tA" with a 30 px tab stop: the second 14 px square inks from x 30 (field at 0), and the
    // span the tab advanced over stays empty.
    #[test]
    fn draws_text_after_a_tab_at_the_layout_tab_stop() {
        let (canvas, _text_host) = create_test_text_canvas(60.0, 34.0);
        let mut state = create_test_scene_render_state(&canvas);
        let field = create_rich_text(None);
        {
            let mut field = field.write().unwrap();
            field.data.width = 60.0;
            field.data.height = 28.0;
            let format = get_rich_text_default_text_format(&field);
            let mut format = format.write().unwrap();
            format.color = Some(0xff0000ff);
            format.font = Some("square".into());
            format.size = Some(20.0);
            format.tab_stops = Some(vec![30.0]);
        }
        set_rich_text_string(&field, "A\tA");
        let root: NodeRef = field;
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_rich_text(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);

        assert_eq!(get_test_pixel(&canvas, 4, 12), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 22, 12), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 34, 12), [255, 0, 0, 255]);
    }

    #[test]
    fn paints_the_background_and_clips_formatted_glyphs_on_a_native_surface() {
        let (canvas, _text_host) = create_test_text_canvas(24.0, 34.0);
        let mut state = create_test_scene_render_state(&canvas);
        let field = create_rich_text(None);
        {
            let mut field = field.write().unwrap();
            field.x = 5.0;
            field.y = 3.0;
            field.data.width = 9.0;
            field.data.height = 28.0;
            field.data.background = true;
            field.data.background_color = 0x00ff00ff;
            let format = get_rich_text_default_text_format(&field);
            let mut format = format.write().unwrap();
            format.color = Some(0xff0000ff);
            format.font = Some("square".into());
            format.size = Some(20.0);
        }
        set_rich_text_string(&field, "A");
        let root: NodeRef = field;
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_rich_text(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);

        assert_eq!(get_test_pixel(&canvas, 6, 5), [0, 255, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 9, 15), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 15, 15), [0, 0, 0, 0]);
    }

    #[test]
    fn draws_glyphs_at_the_letter_spaced_advances_layout_measured() {
        // "A" advances 12px and inks 14px at size 20. With 10px of tracking the second glyph starts
        // 22px after the first, leaving a clear gap that drawing without tracking would fill.
        let (canvas, _text_host) = create_test_text_canvas(80.0, 34.0);
        let mut state = create_test_scene_render_state(&canvas);
        let field = create_rich_text(None);
        {
            let mut field = field.write().unwrap();
            field.x = 5.0;
            field.y = 3.0;
            field.data.width = 70.0;
            field.data.height = 28.0;
            let format = get_rich_text_default_text_format(&field);
            let mut format = format.write().unwrap();
            format.color = Some(0xff0000ff);
            format.font = Some("square".into());
            format.size = Some(20.0);
            format.letter_spacing = Some(10.0);
        }
        set_rich_text_string(&field, "AA");
        let root: NodeRef = field;
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_rich_text(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);

        let row: Vec<u8> = (0..60).map(|x| get_test_pixel(&canvas, x, 15)[0]).collect();
        let first_ink = row.iter().position(|value| *value == 255).unwrap();
        assert_eq!(
            get_test_pixel(&canvas, (first_ink + 18) as u32, 15),
            [0, 0, 0, 0],
            "{row:?}"
        );
        assert_eq!(
            get_test_pixel(&canvas, (first_ink + 26) as u32, 15),
            [255, 0, 0, 255],
            "{row:?}"
        );
    }
}

mod draw_canvas_rich_text_into_pixels {
    use super::*;
    use flight_entity::Ref;
    use flight_host_canvas::{
        get_native_canvas_host_capability, read_native_canvas_surface_pixels,
    };
    use flight_scene2d_canvas::draw_canvas_rich_text_into_pixels;
    use flight_surface::SurfaceRef;
    use flight_text::RichText;

    // A bordered field on a green background with tabbed, letter-spaced red glyphs: every paint step
    // the scene renderer takes except selection.
    fn create_field(background: bool) -> Ref<RichText> {
        let field = create_rich_text(None);
        {
            let mut field = field.write().unwrap();
            field.data.width = 70.0;
            field.data.height = 28.0;
            field.data.background = background;
            field.data.background_color = 0x00ff00ff;
            field.data.border = background;
            field.data.border_color = 0x0000ffff;
            let format = get_rich_text_default_text_format(&field);
            let mut format = format.write().unwrap();
            format.color = Some(0xff0000ff);
            format.font = Some("square".into());
            format.size = Some(20.0);
            format.letter_spacing = Some(3.0);
            format.tab_stops = Some(vec![40.0]);
        }
        set_rich_text_string(&field, "A\tAA");
        return field;
    }

    #[test]
    fn matches_the_scene_renderer_pixel_for_pixel() {
        let (canvas, _text_host) = create_test_text_canvas(80.0, 34.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_field(true);
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_rich_text(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);
        let mut scene = Vec::new();
        let erased: SurfaceRef = canvas.surface.clone();
        read_native_canvas_surface_pixels(&mut scene, &canvas.host, &erased).unwrap();

        let mut pixels = vec![0; 80 * 34 * 4];
        let capability = get_native_canvas_host_capability(&canvas.host);
        let field = create_field(true);
        assert!(draw_canvas_rich_text_into_pixels(
            &mut pixels,
            80,
            34,
            capability,
            &field.read().unwrap()
        ));
        assert!(scene.iter().any(|value| *value != 0));
        assert_eq!(pixels, scene);
    }

    #[test]
    fn composites_the_field_over_the_callers_pixels() {
        let (canvas, _text_host) = create_test_text_canvas(1.0, 1.0);
        let opaque_white: Vec<u8> = [255, 255, 255, 255].repeat(80 * 34);
        let mut pixels = opaque_white.clone();
        let capability = get_native_canvas_host_capability(&canvas.host);
        let field = create_field(false);
        assert!(draw_canvas_rich_text_into_pixels(
            &mut pixels,
            80,
            34,
            capability,
            &field.read().unwrap()
        ));
        let at = |x: usize, y: usize| pixels[(y * 80 + x) * 4..(y * 80 + x) * 4 + 4].to_vec();
        assert_eq!(at(4, 12), [255, 0, 0, 255]);
        assert_eq!(at(25, 12), [255, 255, 255, 255]);
        assert_eq!(at(78, 32), [255, 255, 255, 255]);
    }

    #[test]
    fn refuses_pixels_that_do_not_fill_the_extent() {
        let (canvas, _text_host) = create_test_text_canvas(1.0, 1.0);
        let capability = get_native_canvas_host_capability(&canvas.host);
        let field = create_field(true);
        let mut short = vec![7; 80 * 34 * 4 - 1];
        assert!(!draw_canvas_rich_text_into_pixels(
            &mut short,
            80,
            34,
            capability,
            &field.read().unwrap()
        ));
        assert!(short.iter().all(|value| *value == 7));
        let mut empty: Vec<u8> = Vec::new();
        assert!(!draw_canvas_rich_text_into_pixels(
            &mut empty,
            0,
            0,
            capability,
            &field.read().unwrap()
        ));
    }
}

mod draw_canvas_rich_text_mask {
    use super::*;
    use flight_scene2d_canvas::draw_canvas_rich_text_mask;

    #[test]
    fn contributes_no_shape_mask_geometry() {
        let (canvas, _text_host) = create_test_text_canvas(8.0, 8.0);
        let mut state = create_test_scene_render_state(&canvas);
        let field = create_rich_text(None);
        field.write().unwrap().data.background = true;
        let root: NodeRef = field;
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_rich_text_mask(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 3, 3), [0, 0, 0, 0]);
    }
}
