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
