//! flight-compiler: rust-only
//! These constructors initialize Rust references and collection defaults.

use flight_gui::contract::*;
use flight_scene2d::Node2D;
use std::sync::{Arc, RwLock};

#[test]
fn constructors_preserve_required_nodes_and_leave_optional_fields_absent() {
    let first: Arc<RwLock<dyn Node2D>> = create_gui_test_node(None, None);
    let second: Arc<RwLock<dyn Node2D>> = create_gui_test_node(None, None);
    let third: Arc<RwLock<dyn Node2D>> = create_gui_test_node(None, None);

    let button = create_button_controller_options(first.clone());
    assert!(Arc::ptr_eq(&button.up_state, &first));
    assert!(button.down_state.is_none());

    let progress = create_progress_bar_controller_options(first.clone(), second.clone());
    assert!(Arc::ptr_eq(&progress.fill, &first));
    assert!(Arc::ptr_eq(&progress.track, &second));
    assert!(progress.value.is_none());

    let scroll_bar = create_scroll_bar_controller_options(first.clone(), second.clone());
    assert!(Arc::ptr_eq(&scroll_bar.thumb, &first));
    assert!(Arc::ptr_eq(&scroll_bar.track, &second));
    assert!(scroll_bar.down_button.is_none());

    let scroll_view = create_scroll_view_controller_options(first.clone(), second.clone());
    assert!(Arc::ptr_eq(&scroll_view.content, &first));
    assert!(Arc::ptr_eq(&scroll_view.viewport, &second));
    assert!(scroll_view.horizontal_scroll_bar.is_none());

    let slider = create_slider_controller_options(first.clone(), second.clone());
    assert!(Arc::ptr_eq(&slider.thumb, &first));
    assert!(Arc::ptr_eq(&slider.track, &second));
    assert!(slider.step.is_none());

    let split = create_split_pane_controller_options(first.clone(), second.clone(), third.clone());
    assert!(Arc::ptr_eq(&split.divider, &first));
    assert!(Arc::ptr_eq(&split.first_region, &second));
    assert!(Arc::ptr_eq(&split.second_region, &third));
    assert!(split.position.is_none());

    let toggle = create_toggle_controller_options(first.clone(), second.clone());
    assert!(Arc::ptr_eq(&toggle.checked_state, &first));
    assert!(Arc::ptr_eq(&toggle.unchecked_state, &second));
    assert!(toggle.checked.is_none());

    let tooltip = create_tooltip_controller_options(first.clone(), second.clone());
    assert!(Arc::ptr_eq(&tooltip.content, &first));
    assert!(Arc::ptr_eq(&tooltip.target, &second));
    assert!(tooltip.delay.is_none());

    let window = create_window_controller_options(first.clone());
    assert!(Arc::ptr_eq(&window.frame, &first));
    assert!(window.close_button.is_none());

    let list = create_list_controller_options(first.clone(), second.clone());
    assert!(Arc::ptr_eq(&list.content, &first));
    assert!(Arc::ptr_eq(&list.viewport, &second));
    assert!(list.items.is_empty());

    let radio_group = create_radio_group_controller_options();
    assert!(radio_group.toggles.is_empty());
    assert!(radio_group.selected_index.is_none());

    let tab_bar = create_tab_bar_controller_options();
    assert!(tab_bar.tabs.is_empty());
    assert!(tab_bar.selected_index.is_none());

    let text_field = flight_text::create_rich_text(None);
    let text_input = create_text_input_controller_options(text_field.clone());
    assert!(Arc::ptr_eq(&text_input.text_field, &text_field));
    assert!(text_input.input.is_none());

    let tree_view = create_tree_view_controller_options();
    assert!(tree_view.items.is_empty());
    assert!(tree_view.selected_item.is_none());

    let button_controller = create_button_controller(&button);
    let list_controller = create_list_controller(&list);
    let combo_box = create_combo_box_controller_options(button_controller, list_controller);
    assert!(combo_box.display.is_none());
    assert!(combo_box.open.is_none());
}
