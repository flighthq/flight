//! flight-compiler: rust-only
//! TypeScript callers supply option records directly.

//! Native constructors for GUI controller source objects whose required references and collection
//! defaults prevent a meaningful `Default` implementation.

use std::sync::{Arc, RwLock};

use crate::{
    ButtonController, ButtonControllerOptions, ComboBoxControllerOptions, ListController,
    ListControllerOptions, ProgressBarControllerOptions, RadioGroupControllerOptions,
    ScrollBarControllerOptions, ScrollViewControllerOptions, SliderControllerOptions,
    SplitPaneControllerOptions, TabBarControllerOptions, TextInputControllerOptions,
    ToggleControllerOptions, TooltipControllerOptions, TreeViewControllerOptions,
    WindowControllerOptions,
};
use flight_entity::Ref;
use flight_scene2d::Node2DRef;
use flight_text::RichText;

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates button options with the required up-state visual and every optional field absent.
// flight-ffi: root-state-seam
pub fn create_button_controller_options(up_state: Node2DRef) -> ButtonControllerOptions {
    return ButtonControllerOptions {
        disabled: None,
        down_state: None,
        hit_area: None,
        interactive_state_binding: None,
        over_state: None,
        up_state,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates progress-bar options with the required fill and track visuals.
// flight-ffi: root-state-seam
pub fn create_progress_bar_controller_options(
    fill: Node2DRef,
    track: Node2DRef,
) -> ProgressBarControllerOptions {
    return ProgressBarControllerOptions {
        fill,
        maximum: None,
        minimum: None,
        orientation: None,
        track,
        value: None,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates scroll-bar options with the required thumb and track visuals.
// flight-ffi: root-state-seam
pub fn create_scroll_bar_controller_options(
    thumb: Node2DRef,
    track: Node2DRef,
) -> ScrollBarControllerOptions {
    return ScrollBarControllerOptions {
        maximum: None,
        minimum: None,
        orientation: None,
        thumb,
        track,
        value: None,
        transition: None,
        down_button: None,
        up_button: None,
        line_size: None,
        page_size: None,
        repeat_interval: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates scroll-view options with the required content and viewport visuals.
// flight-ffi: root-state-seam
pub fn create_scroll_view_controller_options(
    content: Node2DRef,
    viewport: Node2DRef,
) -> ScrollViewControllerOptions {
    return ScrollViewControllerOptions {
        content,
        horizontal_scroll_bar: None,
        mouse_wheel_enabled: None,
        vertical_scroll_bar: None,
        viewport,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates slider options with the required thumb and track visuals.
// flight-ffi: root-state-seam
pub fn create_slider_controller_options(
    thumb: Node2DRef,
    track: Node2DRef,
) -> SliderControllerOptions {
    return SliderControllerOptions {
        maximum: None,
        minimum: None,
        orientation: None,
        thumb,
        track,
        value: None,
        transition: None,
        step: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates split-pane options with its three required visuals.
// flight-ffi: root-state-seam
pub fn create_split_pane_controller_options(
    divider: Node2DRef,
    first_region: Node2DRef,
    second_region: Node2DRef,
) -> SplitPaneControllerOptions {
    return SplitPaneControllerOptions {
        divider,
        first_region,
        maximum_first: None,
        minimum_first: None,
        minimum_second: None,
        orientation: None,
        position: None,
        second_region,
        total_size: None,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates toggle options with the required checked and unchecked visuals.
// flight-ffi: root-state-seam
pub fn create_toggle_controller_options(
    checked_state: Node2DRef,
    unchecked_state: Node2DRef,
) -> ToggleControllerOptions {
    return ToggleControllerOptions {
        checked: None,
        checked_state,
        label: None,
        over_state: None,
        unchecked_state,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates tooltip options with the required content and target visuals.
// flight-ffi: root-state-seam
pub fn create_tooltip_controller_options(
    content: Node2DRef,
    target: Node2DRef,
) -> TooltipControllerOptions {
    return TooltipControllerOptions {
        content,
        delay: None,
        offset: None,
        target,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates window options with the required frame visual.
// flight-ffi: root-state-seam
pub fn create_window_controller_options(frame: Node2DRef) -> WindowControllerOptions {
    return WindowControllerOptions {
        close_button: None,
        content: None,
        draggable: None,
        frame,
        minimum_height: None,
        minimum_width: None,
        resizable: None,
        resize_handle: None,
        title_bar: None,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates combo-box options by adopting the required button and list controllers.
// flight-ffi: root-state-seam
pub fn create_combo_box_controller_options(
    button: ButtonController,
    list: ListController,
) -> ComboBoxControllerOptions {
    return ComboBoxControllerOptions {
        button: Arc::new(RwLock::new(button)),
        display: None,
        list: Arc::new(RwLock::new(list)),
        open: None,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates list options with the required content and viewport and no initial items.
// flight-ffi: root-state-seam
pub fn create_list_controller_options(
    content: Node2DRef,
    viewport: Node2DRef,
) -> ListControllerOptions {
    return ListControllerOptions {
        content,
        items: Vec::new(),
        scroll_bar: None,
        selectable: None,
        selected_index: None,
        viewport,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates radio-group options with no toggles or initial selection.
// flight-ffi: root-state-seam
pub fn create_radio_group_controller_options() -> RadioGroupControllerOptions {
    return RadioGroupControllerOptions {
        selected_index: None,
        toggles: Vec::new(),
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates tab-bar options with no tabs or initial selection.
// flight-ffi: root-state-seam
pub fn create_tab_bar_controller_options() -> TabBarControllerOptions {
    return TabBarControllerOptions {
        selected_index: None,
        tabs: Vec::new(),
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates text-input options with the required rich-text field.
// flight-ffi: root-state-seam
pub fn create_text_input_controller_options(
    text_field: Ref<RichText>,
) -> TextInputControllerOptions {
    return TextInputControllerOptions {
        background: None,
        caret: None,
        input: None,
        manager: None,
        text_field,
        transition: None,
    };
}

// flight-lint: allow(conform-extra) D5 native callers need an authorable counterpart for the TS options literal
/// Creates tree-view options with no root items or initial selection.
// flight-ffi: root-state-seam
pub fn create_tree_view_controller_options() -> TreeViewControllerOptions {
    return TreeViewControllerOptions {
        items: Vec::new(),
        selected_item: None,
        transition: None,
    };
}
