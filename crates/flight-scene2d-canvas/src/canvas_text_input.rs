//! flight-compiler: target-native

//! The opt-in caret and selection overlay for an editable RichText node.

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderer dispatch over the native canvas state

use std::sync::{Arc, RwLock};
use std::time::Instant;

use flight_color::compute_rgba_css_string;
use flight_entity::allocate_entity;
use flight_node::{NodeRef, RendererDataFields, RendererDataRef, downcast_node_ref};
use flight_render::{NodeRenderer, RenderProxy2D, register_node_renderer};
use flight_text::contract::{RICH_TEXT_KIND, RichText, get_rich_text_runtime};
use flight_textinput::{
    get_text_input_caret_rectangle, get_text_input_selection_begin_index,
    get_text_input_selection_end_index, get_text_input_selection_rectangles, get_text_input_state,
};
use flight_textlayout::TextSelectionRectangle;

use crate::canvas_rich_text::{canvas_rich_text_viewport, draw_canvas_rich_text};
use crate::canvas_transform::set_canvas_transform;
use crate::types::CanvasRenderState;

const CARET_BLINK_HALF_CYCLE_MS: u128 = 530;

#[derive(Default)]
struct CanvasTextInputRendererData {
    renderer_data: RendererDataFields,
    focused_since: Option<Instant>,
}

flight_node::impl_renderer_data!(CanvasTextInputRendererData);

/// A RichText renderer that also paints the overlay for nodes with text input enabled.
pub static CANVAS_TEXT_INPUT_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: create_canvas_text_input_renderer_data,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_rich_text_with_input,
};

fn create_canvas_text_input_renderer_data(
    _state: &mut CanvasRenderState,
    _source: &NodeRef,
) -> Option<RendererDataRef> {
    let data: CanvasTextInputRendererData = allocate_entity();
    return Some(Arc::new(RwLock::new(data)));
}

fn draw_canvas_rich_text_with_input(
    state: &mut CanvasRenderState,
    proxy: &RenderProxy2D<CanvasRenderState>,
) {
    draw_canvas_rich_text(state, proxy);
    draw_canvas_text_input_overlay(state, proxy);
}

/// Draws editable selection or a caret over the field's layout, even when its text is empty.
// flight-lint: allow(f64) selection and caret layout coordinates widen into Canvas geometry
// flight-lint: allow(hidden-state) the native drawing boundary samples the caret's monotonic clock
pub fn draw_canvas_text_input_overlay(
    state: &mut CanvasRenderState,
    proxy: &RenderProxy2D<CanvasRenderState>,
) {
    let Some(source) = downcast_node_ref::<RichText>(&proxy.proxy.source) else {
        return;
    };
    let data = proxy.proxy.renderer_data.as_ref();
    let Some(input) = get_text_input_state(&source) else {
        update_canvas_input_caret_blink(data, None);
        return;
    };
    let (
        focused,
        always_show_selection,
        selection_color,
        selection_alpha,
        caret_color,
        caret_width,
    ) = {
        let input = input.read().unwrap();
        (
            input.focused,
            input.always_show_selection,
            input.selection_color,
            input.selection_alpha,
            input.caret_color,
            input.caret_width,
        )
    };
    let now = if focused { Some(Instant::now()) } else { None };
    let caret_visible = update_canvas_input_caret_blink(data, now);
    if !focused && !always_show_selection {
        return;
    }
    let Some(context) = state.context.as_ref() else {
        return;
    };
    let label = get_rich_text_runtime(&source.read().unwrap())
        .read()
        .unwrap()
        .text_label
        .clone();
    let Some(layout) = label.read().unwrap().text_layout.clone() else {
        return;
    };
    let layout = layout.read().unwrap();
    let viewport = canvas_rich_text_viewport(&source.read().unwrap(), &layout);
    if viewport.width <= 0.0 || viewport.height <= 0.0 {
        return;
    }

    let context = &*context.handle;
    context.save();
    set_canvas_transform(state, context, &proxy.transform_2d);
    context.begin_path();
    context.rect(0.0, 0.0, viewport.width, viewport.height);
    context.clip("nonzero");

    let mut selection = Vec::new();
    get_text_input_selection_rectangles(&mut selection, &source, &layout);
    if !selection.is_empty() {
        context.set_fill_style(&compute_rgba_css_string(selection_color));
        context.set_global_alpha((proxy.proxy.alpha * selection_alpha).min(1.0));
        for rect in &selection {
            context.fill_rect(
                f64::from(rect.x) - viewport.scroll_x,
                f64::from(rect.y) - viewport.scroll_y,
                f64::from(rect.width),
                f64::from(rect.height),
            );
        }
    }
    if caret_visible
        && caret_width > 0.0
        && get_text_input_selection_begin_index(&source)
            == get_text_input_selection_end_index(&source)
    {
        let mut caret = TextSelectionRectangle::default();
        get_text_input_caret_rectangle(&mut caret, &source, &layout);
        context.set_fill_style(&compute_rgba_css_string(caret_color));
        context.set_global_alpha(proxy.proxy.alpha);
        context.fill_rect(
            f64::from(caret.x) - viewport.scroll_x,
            f64::from(caret.y) - viewport.scroll_y,
            caret_width,
            f64::from(caret.height),
        );
    }
    context.restore();
}

/// Installs text input drawing for RichText nodes in this render state.
pub fn enable_canvas_text_input(state: &mut CanvasRenderState) {
    register_node_renderer(
        state,
        RICH_TEXT_KIND.to_string(),
        &CANVAS_TEXT_INPUT_RENDERER,
    );
}

fn update_canvas_input_caret_blink(data: Option<&RendererDataRef>, now: Option<Instant>) -> bool {
    let Some(data) = data else {
        return now.is_some();
    };
    let mut data = data.write().unwrap();
    let Some(data) = data
        .as_any_mut()
        .downcast_mut::<CanvasTextInputRendererData>()
    else {
        return now.is_some();
    };
    let Some(now) = now else {
        data.focused_since = None;
        return false;
    };
    let since = *data.focused_since.get_or_insert(now);
    let elapsed = now.saturating_duration_since(since).as_millis();
    return elapsed % (CARET_BLINK_HALF_CYCLE_MS * 2) < CARET_BLINK_HALF_CYCLE_MS;
}
