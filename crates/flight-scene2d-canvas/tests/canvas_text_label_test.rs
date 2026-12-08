use flight_node::NodeRef;
use flight_scene2d_canvas::{draw_canvas_text_label, end_canvas_render_pass};
use flight_text::{create_text_label, get_text_label_format, set_text_label_string};

use crate::support::{
    begin_test_proxy_pass, create_test_scene_render_state, get_test_pixel, render_test_scene,
};
use crate::text_support::create_test_text_canvas;

mod draw_canvas_text_label {
    use super::*;

    #[test]
    fn draws_native_glyphs_and_an_underline_with_the_proxy_transform_and_alpha() {
        let (canvas, _text_host) = create_test_text_canvas(40.0, 36.0);
        let mut state = create_test_scene_render_state(&canvas);
        let label = create_text_label(None);
        {
            let mut label = label.write().unwrap();
            label.x = 5.0;
            label.y = 6.0;
            label.alpha = 0.5;
            let format = get_text_label_format(&label);
            let mut format = format.write().unwrap();
            format.font = Some("square".into());
            format.size = Some(20.0);
            format.color = Some(0xff0000ff);
            format.underline = Some(true);
        }
        set_text_label_string(&label, "A");
        let root: NodeRef = label.clone();
        render_test_scene(&canvas, &mut state, &root, None);

        assert_eq!(get_test_pixel(&canvas, 9, 12), [255, 0, 0, 128]);
        assert_eq!(get_test_pixel(&canvas, 5, 12), [0, 0, 0, 0]);
        assert!((27..=29).any(|y| get_test_pixel(&canvas, 9, y)[3] > 0));

        set_text_label_string(&label, "");
        render_test_scene(&canvas, &mut state, &root, None);
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_text_label(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 9, 12), [0, 0, 0, 0]);
    }
}
