use std::sync::{Arc, RwLock};

use flight_bitmaptext::{create_bitmap_text, create_bitmap_text_guard_state, update_bitmap_text};
use flight_entity::{Ref, allocate_entity};
use flight_glyphatlas::contract::{GlyphEntry, GlyphMetrics, GlyphSource};
use flight_node::NodeRef;
use flight_texture::get_texture_source;

use crate::support::{
    TestCanvas, create_test_canvas, create_test_image_texture, create_test_scene_render_state,
    get_test_pixel, render_test_scene,
};

fn create_test_glyph_source(canvas: &TestCanvas) -> Ref<GlyphSource> {
    let red = create_test_image_texture(canvas, 1, 1, &[255, 0, 0, 255]);
    let green = create_test_image_texture(canvas, 1, 1, &[0, 255, 0, 255]);
    let mut source: GlyphSource = allocate_entity();
    source.get_glyph_atlas_image = Arc::new(move |page| match page.unwrap_or(0) {
        0 => get_texture_source(&*red.read().unwrap()),
        1 => get_texture_source(&*green.read().unwrap()),
        _ => None,
    });
    source.get_glyph_entry = Arc::new(|codepoint| {
        let page = match codepoint {
            65 => 0,
            66 => 1,
            _ => return None,
        };
        return Some(Arc::new(RwLock::new(GlyphEntry {
            advance: 2.0,
            bearing_x: 0,
            bearing_y: 1,
            height: 1,
            page,
            width: 1,
            x: 0,
            y: 0,
        })));
    });
    source.get_glyph_metrics = Arc::new(|| {
        return Arc::new(GlyphMetrics {
            ascent: 1.0,
            descent: 0.0,
            line_gap: 0.0,
        });
    });
    source.get_glyph_kerning = Arc::new(|_, _| 0.0);
    source.get_glyph_layout_version = Arc::new(|| 0);
    return Arc::new(RwLock::new(source));
}

mod draw_canvas_sprite_text {
    use super::*;

    #[test]
    fn draws_glyphs_from_different_pages_at_their_native_canvas_positions() {
        let canvas = create_test_canvas(8.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        state.render.allow_smoothing = false;
        let node = create_bitmap_text(Some(create_test_glyph_source(&canvas)));
        {
            let mut node = node.write().unwrap();
            node.x = 2.0;
            node.y = 1.0;
            node.data.text = "AB".into();
            update_bitmap_text(&mut node, &create_bitmap_text_guard_state());
        }
        let root: NodeRef = node;
        render_test_scene(&canvas, &mut state, &root, None);

        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 2, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 1), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 4, 1), [0, 255, 0, 255]);
    }
}
