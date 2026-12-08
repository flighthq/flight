use flight_node::NodeRef;
use flight_scene2d_canvas::{
    draw_canvas_text_input_overlay, enable_canvas_text_input, end_canvas_render_pass,
};
use flight_text::{
    TextInputOptions, create_rich_text, get_rich_text_default_text_format, set_rich_text_string,
};
use flight_textinput::{enable_text_input, set_text_input_selection};

use crate::support::{
    begin_test_proxy_pass, create_test_scene_render_state, get_test_pixel, render_test_scene,
    test_default,
};
use crate::text_support::create_test_text_canvas;

mod draw_canvas_text_input_overlay {
    use super::*;

    #[test]
    fn paints_an_unfocused_selection_when_always_show_selection_is_enabled() {
        let (canvas, _text_host) = create_test_text_canvas(32.0, 28.0);
        let mut state = create_test_scene_render_state(&canvas);
        let field = create_rich_text(None);
        {
            let mut field = field.write().unwrap();
            field.data.width = 20.0;
            field.data.height = 25.0;
            let format = get_rich_text_default_text_format(&field);
            let mut format = format.write().unwrap();
            format.font = Some("square".into());
            format.size = Some(20.0);
        }
        set_rich_text_string(&field, "A");
        let options = TextInputOptions {
            always_show_selection: Some(true),
            selection_color: Some(0x00ff00ff),
            selection_alpha: Some(1.0),
            ..test_default()
        };
        enable_text_input(&field, Some(&options));
        set_text_input_selection(&field, 0, 1);
        let root: NodeRef = field;
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 4, 4), [0, 0, 0, 0]);

        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_text_input_overlay(
            &mut state,
            proxies.entries.iter().flatten().next().unwrap(),
        );
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 4, 4), [0, 255, 0, 255]);
    }
}

mod enable_canvas_text_input {
    use super::*;

    #[test]
    fn draws_a_focused_empty_fields_caret_then_removes_it_when_blurred() {
        let (canvas, _text_host) = create_test_text_canvas(28.0, 20.0);
        let mut state = create_test_scene_render_state(&canvas);
        enable_canvas_text_input(&mut state);
        let field = create_rich_text(None);
        {
            let mut field = field.write().unwrap();
            field.x = 4.0;
            field.y = 2.0;
            field.data.width = 22.0;
            field.data.height = 16.0;
        }
        let options = TextInputOptions {
            caret_color: Some(0xff00ffff),
            caret_width: Some(2.0),
            ..test_default()
        };
        let input = enable_text_input(&field, Some(&options));
        input.write().unwrap().focused = true;
        let root: NodeRef = field;
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 5, 5), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 6, 5), [255, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 7, 5), [255, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 8, 5), [0, 0, 0, 0]);

        input.write().unwrap().focused = false;
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 6, 5), [0, 0, 0, 0]);
    }
}
