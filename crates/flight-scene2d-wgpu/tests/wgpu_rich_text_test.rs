//! flight-compiler: target-native

use std::sync::Arc;

use flight_entity::get_entity_id;
use flight_node::RendererDataRef;
use flight_render_wgpu::*;
use flight_scene2d_wgpu::contract::*;

use crate::support::*;
use flight_text::contract::RICH_TEXT_KIND;

fn rich_data<T>(data: &RendererDataRef, read: impl FnOnce(&WgpuRichTextData) -> T) -> T {
    let guard = data.read().unwrap();
    return read(get_wgpu_renderer_data::<WgpuRichTextData>(Some(&*guard)).unwrap());
}

mod create_wgpu_rich_text_data {
    use super::*;

    #[test]
    fn starts_without_a_raster_surface_until_the_node_first_draws() {
        let mut state = create_wgpu_render_state_for_test(None);
        let node: flight_node::NodeRef = create_test_rich_text("", 10.0, 10.0);
        let data = create_wgpu_rich_text_data(&mut state, &node).unwrap();
        assert!(rich_data(&data, |data| data.surface.is_none()));
    }
}

mod destroy_wgpu_rich_text_data {
    use super::*;

    #[test]
    fn removes_the_gpu_cache_entry_before_returning_the_node_surface_to_its_creator() {
        let mut state = create_test_state_in_pass();
        let record = set_test_hosts(&mut state);
        let source = create_test_rich_text("owned", 100.0, 40.0);
        let mut proxy = create_test_rich_text_proxy(&mut state, &source);
        draw_wgpu_rich_text(&mut state, &proxy);
        let data = proxy.renderer_data.take().unwrap();
        let image = rich_data(&data, |data| data.image.clone().unwrap());
        let image_id = get_entity_id(&*image.read().unwrap());
        let context = get_wgpu_render_state_runtime(&state).context.clone();
        let entry = context
            .read()
            .unwrap()
            .texture_source_premultiplied_texture_cache
            .get(&image_id)
            .cloned()
            .unwrap();
        submit_wgpu_frame(&mut state);
        let destroyed_before = record.destroyed_count();
        // A contained draw panic can leave the cache poisoned; teardown still frees everything.
        poison_test_lock(&data);

        destroy_wgpu_rich_text_data(&mut state, data);

        assert!(
            !context
                .read()
                .unwrap()
                .texture_source_premultiplied_texture_cache
                .contains_key(&image_id)
        );
        let native = get_wgpu_render_state_native_device(&state);
        assert!(is_test_texture_destroyed(
            &native,
            &entry.read().unwrap().texture
        ));
        assert_eq!(record.destroyed_count(), destroyed_before + 1);
    }

    #[test]
    fn is_a_no_op_when_no_surface_was_allocated() {
        let mut state = create_wgpu_render_state_for_test(None);
        let record = set_test_hosts(&mut state);
        let node: flight_node::NodeRef = create_test_rich_text("", 10.0, 10.0);
        let data = create_wgpu_rich_text_data(&mut state, &node).unwrap();
        destroy_wgpu_rich_text_data(&mut state, data);
        assert_eq!(record.destroyed_count(), 0);
    }
}

mod draw_wgpu_rich_text {
    use super::*;

    // Every fillText call as (text, x).
    fn fill_text_calls(calls: &[String]) -> Vec<(String, f64)> {
        return calls
            .iter()
            .filter_map(|call| call.strip_prefix("fillText("))
            .map(|rest| {
                let mut parts = rest.rsplitn(3, ',');
                let _y = parts.next();
                let x = parts.next().unwrap().parse::<f64>().unwrap();
                return (parts.next().unwrap().to_string(), x);
            })
            .collect();
    }

    // "ab\tcd" with a 40 px tab stop: "ab" at the group origin, "cd" on the stop, 38 px later
    // whatever the test font's advance, since the stop is absolute and the group starts at the gutter.
    fn assert_tab_stop_runs(calls: &[String]) {
        let fills = fill_text_calls(calls);
        assert_eq!(
            fills
                .iter()
                .map(|(text, _)| text.as_str())
                .collect::<Vec<_>>(),
            ["ab", "cd"]
        );
        assert_eq!(fills[1].1 - fills[0].1, 38.0);
    }

    #[test]
    fn draws_text_after_a_tab_at_the_layout_tab_stop() {
        let mut state = create_test_state_in_pass();
        let record = set_test_hosts(&mut state);
        let source = create_test_rich_text("ab\tcd", 100.0, 40.0);
        {
            let source = source.read().unwrap();
            source.data.text_format.write().unwrap().tab_stops = Some(vec![40.0]);
            source.data.default_text_format.write().unwrap().tab_stops = Some(vec![40.0]);
        }
        let proxy = create_test_rich_text_proxy(&mut state, &source);
        draw_wgpu_rich_text(&mut state, &proxy);
        assert_tab_stop_runs(&record.last_context().calls());
        submit_wgpu_frame(&mut state);
    }

    // "aaaa bbbb" wraps after "aaaa " in a 50 px box at MEASURE_PER_CHAR a character.
    fn draw_wrapped_first_line(value: flight_textlayout::TextWrappedTrailingWhitespace) -> f32 {
        let mut state = create_test_state_in_pass();
        set_test_hosts(&mut state);
        let node = create_test_rich_text("aaaa bbbb", 50.0, 40.0);
        {
            let mut node = node.write().unwrap();
            node.data.multiline = true;
            node.data.word_wrap = true;
        }
        flight_text::set_rich_text_wrapped_trailing_whitespace(&node, value);
        let proxy = create_test_rich_text_proxy(&mut state, &node);
        draw_wgpu_rich_text(&mut state, &proxy);
        let node: flight_node::NodeRef = node;
        let layout = flight_text::get_text_layout(&node).unwrap();
        let layout = layout.read().unwrap();
        assert_eq!(layout.num_lines, 2);
        let width = layout.line_widths[0];
        drop(layout);
        submit_wgpu_frame(&mut state);
        return width;
    }

    #[test]
    fn lays_out_with_the_node_wrapped_trailing_whitespace() {
        let hung = draw_wrapped_first_line(flight_textlayout::TextWrappedTrailingWhitespace::Hang);
        let preserved =
            draw_wrapped_first_line(flight_textlayout::TextWrappedTrailingWhitespace::Preserve);
        assert_eq!(preserved - hung, MEASURE_PER_CHAR);
    }

    #[test]
    fn keeps_different_text_nodes_on_distinct_surfaces_and_gpu_textures_in_one_frame() {
        let mut state = create_test_state_in_pass();
        set_test_hosts(&mut state);
        let first = create_test_rich_text("first", 100.0, 40.0);
        let second = create_test_rich_text("second", 100.0, 40.0);
        let first_proxy = create_test_rich_text_proxy(&mut state, &first);
        let second_proxy = create_test_rich_text_proxy(&mut state, &second);

        draw_wgpu_rich_text(&mut state, &first_proxy);
        draw_wgpu_rich_text(&mut state, &second_proxy);

        let first_data = first_proxy.renderer_data.clone().unwrap();
        let second_data = second_proxy.renderer_data.clone().unwrap();
        let (first_surface, first_image) = rich_data(&first_data, |data| {
            (data.surface.clone().unwrap(), data.image.clone().unwrap())
        });
        let (second_surface, second_image) = rich_data(&second_data, |data| {
            (data.surface.clone().unwrap(), data.image.clone().unwrap())
        });
        assert!(!Arc::ptr_eq(&first_surface, &second_surface));
        assert!(!Arc::ptr_eq(&first_image, &second_image));
        let context = get_wgpu_render_state_runtime(&state).context.clone();
        let context = context.read().unwrap();
        let cache = &context.texture_source_premultiplied_texture_cache;
        let first_entry = cache
            .get(&get_entity_id(&*first_image.read().unwrap()))
            .unwrap();
        let second_entry = cache
            .get(&get_entity_id(&*second_image.read().unwrap()))
            .unwrap();
        assert_ne!(
            first_entry.read().unwrap().texture,
            second_entry.read().unwrap().texture
        );
        drop(context);
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn does_nothing_for_empty_rich_text() {
        let mut state = create_test_state_in_pass();
        let record = set_test_hosts(&mut state);
        let source = create_test_rich_text("", 100.0, 40.0);
        let proxy = create_test_rich_text_proxy(&mut state, &source);
        let before = get_wgpu_render_state_runtime(&state).uniform_offset;
        draw_wgpu_rich_text(&mut state, &proxy);
        assert_eq!(record.created_count(), 0);
        assert_eq!(get_wgpu_render_state_runtime(&state).uniform_offset, before);
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn does_nothing_when_render_pass_is_none() {
        let mut state = create_wgpu_render_state_for_test(None);
        let record = set_test_hosts(&mut state);
        let source = create_test_rich_text("text", 100.0, 40.0);
        let proxy = create_test_rich_text_proxy(&mut state, &source);
        draw_wgpu_rich_text(&mut state, &proxy);
        assert_eq!(record.created_count(), 0);
    }

    #[test]
    fn subtracts_the_horizontal_scroll_in_f64_and_passes_it_straight_to_the_canvas() {
        // The f32 layout offset widens exactly and the 0.1 scroll is subtracted in f64: the text
        // moves by exactly -0.1. An f32 round trip would land on a different, f32-rounded x.
        let text_x = |scroll_h: f64| -> f64 {
            let mut state = create_test_state_in_pass();
            let record = set_test_hosts(&mut state);
            let source = create_test_rich_text("hello", 100.0, 40.0);
            source.write().unwrap().data.scroll_h = scroll_h;
            let proxy = create_test_rich_text_proxy(&mut state, &source);
            draw_wgpu_rich_text(&mut state, &proxy);
            let call = record
                .last_context()
                .calls()
                .into_iter()
                .find(|call| call.starts_with("fillText(hello,"))
                .unwrap();
            submit_wgpu_frame(&mut state);
            let x = call["fillText(hello,".len()..].split(',').next().unwrap();
            return x.parse::<f64>().unwrap();
        };
        let unscrolled = text_x(0.0);
        assert_eq!(text_x(0.1), unscrolled - 0.1);
    }

    #[test]
    fn draws_each_run_with_its_own_letter_spacing_resetting_it_for_a_run_that_sets_none() {
        let mut state = create_test_state_in_pass();
        let record = set_test_hosts(&mut state);
        let source = create_test_rich_text("widenarrow", 200.0, 40.0);
        let mut wide: flight_textformat::TextFormat = test_default();
        wide.letter_spacing = Some(4.0);
        source.write().unwrap().data.text_format_ranges = vec![
            flight_textformat::create_text_format_range(
                Arc::new(std::sync::RwLock::new(wide)),
                0,
                4,
            ),
            flight_textformat::create_text_format_range(
                Arc::new(std::sync::RwLock::new(test_default())),
                4,
                10,
            ),
        ];
        let proxy = create_test_rich_text_proxy(&mut state, &source);

        draw_wgpu_rich_text(&mut state, &proxy);

        assert_eq!(
            letter_spacing_at_each_fill_text(&record.last_context().calls()),
            ["letterSpacing=4px", "letterSpacing=0px"]
        );
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn rasterizes_at_a_fixed_raster_scale_instead_of_the_display_ratio() {
        let mut state = create_test_state_in_pass();
        set_test_hosts(&mut state);
        let display = create_test_rich_text("hello", 100.0, 40.0);
        let fixed = create_test_rich_text("hello", 100.0, 40.0);
        {
            let ratio = flight_render::RenderState::render_state(&state).pixel_ratio;
            let mut fixed = fixed.write().unwrap();
            fixed.data.raster_scale_mode = flight_scene2d::RasterScaleMode::Fixed;
            fixed.data.raster_scale = 3.0 * ratio;
        }
        let display_proxy = create_test_rich_text_proxy(&mut state, &display);
        let fixed_proxy = create_test_rich_text_proxy(&mut state, &fixed);
        draw_wgpu_rich_text(&mut state, &display_proxy);
        draw_wgpu_rich_text(&mut state, &fixed_proxy);
        let display_w = rich_data(&display_proxy.renderer_data.clone().unwrap(), |data| {
            data.alloc_w
        });
        let fixed_w = rich_data(&fixed_proxy.renderer_data.clone().unwrap(), |data| {
            data.alloc_w
        });
        assert_eq!(fixed_w, display_w * 3.0);
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn rasterizes_the_glyph_runs_background_and_border() {
        let mut state = create_test_state_in_pass();
        let record = set_test_hosts(&mut state);
        let source = create_test_rich_text("hello", 100.0, 40.0);
        {
            let mut source = source.write().unwrap();
            source.data.background = true;
            source.data.border = true;
        }
        let proxy = create_test_rich_text_proxy(&mut state, &source);

        draw_wgpu_rich_text(&mut state, &proxy);

        let context = record.last_context();
        assert_eq!(context.count("fillText(hello"), 1);
        assert_eq!(context.count("strokeRect("), 1);
        assert!(context.count("fillRect(0,0,") >= 1);
        submit_wgpu_frame(&mut state);
    }
}

mod draw_wgpu_rich_text_with_overlay {
    use super::*;

    #[test]
    fn rasterizes_the_given_overlay_onto_the_field_canvas() {
        let mut state = create_test_state_in_pass();
        let record = set_test_hosts(&mut state);
        let source = create_test_rich_text("x", 100.0, 40.0);
        let proxy = create_test_rich_text_proxy(&mut state, &source);
        draw_wgpu_rich_text_with_overlay(&mut state, &proxy, Some(stamp_test_overlay));
        assert_eq!(record.last_context().count(TEST_OVERLAY_STAMP), 1);
        submit_wgpu_frame(&mut state);
    }
}

mod register_wgpu_text_input_overlay {
    use super::*;

    #[test]
    fn invokes_the_registered_overlay_only_for_a_rich_text_with_an_input_slot() {
        let mut state = create_test_state_in_pass();
        let record = set_test_hosts(&mut state);
        register_wgpu_text_input_overlay(&mut state, stamp_test_overlay);

        let plain = create_test_rich_text("x", 100.0, 40.0);
        let plain_proxy = create_test_rich_text_proxy(&mut state, &plain);
        draw_wgpu_rich_text(&mut state, &plain_proxy);
        assert_eq!(record.last_context().count(TEST_OVERLAY_STAMP), 0);

        let editable = create_test_rich_text("x", 100.0, 40.0);
        flight_textinput::enable_text_input(&editable, None);
        let editable_proxy = create_test_rich_text_proxy(&mut state, &editable);
        draw_wgpu_rich_text(&mut state, &editable_proxy);
        assert_eq!(record.last_context().count(TEST_OVERLAY_STAMP), 1);
        submit_wgpu_frame(&mut state);
    }
}

mod wgpu_rich_text_renderer {
    use super::*;

    #[test]
    fn registers_the_rich_text_renderer_under_rich_text_kind() {
        let mut state = create_wgpu_render_state_for_test(None);
        flight_render::register_node_renderer(
            &mut state,
            flight_text::contract::RICH_TEXT_KIND.to_string(),
            &flight_scene2d_wgpu::WGPU_RICH_TEXT_RENDERER,
        );
        let registered = get_registered_node_renderer(&state, RICH_TEXT_KIND).unwrap();
        assert!(std::ptr::eq(registered, &WGPU_RICH_TEXT_RENDERER));
    }

    #[test]
    fn has_create_data_destroy_data_and_submit_functions() {
        assert!(WGPU_RICH_TEXT_RENDERER.destroy_data.is_some());
        assert!(std::ptr::fn_addr_eq(
            WGPU_RICH_TEXT_RENDERER.submit,
            draw_wgpu_rich_text as fn(_, _)
        ));
    }
}
