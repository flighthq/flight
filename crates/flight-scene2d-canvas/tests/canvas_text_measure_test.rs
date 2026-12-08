use flight_scene2d_canvas::create_canvas_text_measure;
use flight_text::{create_text_label, get_text_label_format};

use crate::text_support::create_test_text_canvas;

mod create_canvas_text_measure {
    use super::*;

    #[test]
    fn measures_with_the_font_registered_on_the_supplied_surface() {
        let (canvas, _text_host) = create_test_text_canvas(32.0, 24.0);
        let label = create_text_label(None);
        let format = get_text_label_format(&label.read().unwrap());
        let mut format = format.write().unwrap();
        format.font = Some("square".into());
        format.size = Some(20.0);

        let measure = create_canvas_text_measure(&canvas.surface.read().unwrap());
        assert_eq!(measure("A A", &format), 29.0);
    }
}
