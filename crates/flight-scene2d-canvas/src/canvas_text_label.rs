//! flight-compiler: target-native

//! Layout and drawing for the plain TextLabel node.

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderer dispatch over the host Canvas 2D context

use std::sync::{Arc, RwLock};

use flight_color::compute_rgba_css_string;
use flight_entity::{Ref, allocate_entity};
use flight_host::Canvas2DContext;
use flight_node::{NodeRef, RendererDataFields, RendererDataRef, get_node_local_content_revision};
use flight_render::{NodeRenderer, RenderProxy2D};
use flight_surface::CanvasTextRaster;
use flight_text::contract::{
    TextLabel, compute_text_format_font_string, compute_text_format_letter_spacing_string,
    get_text_label_runtime, get_text_layout_result,
};
use flight_textlayout::contract::compute_text_layout_group_runs;
use flight_textlayout::{TextLayoutResult, compute_text_layout, create_text_layout_result};

use crate::canvas_node2d::draw_canvas_scene2d;
use crate::canvas_render_state::set_canvas_global_alpha;
use crate::canvas_text_measure::canvas_text_measure;
use crate::canvas_text_raster::apply_canvas_text_raster;
use crate::canvas_transform::set_canvas_transform;
use crate::types::CanvasRenderState;

#[derive(Default)]
struct CanvasTextLabelData {
    renderer_data: RendererDataFields,
    last_content_id: Option<u32>,
}

flight_node::impl_renderer_data!(CanvasTextLabelData);

/// The plain text label renderer. Layout is refreshed when the label content changes.
pub static CANVAS_TEXT_LABEL_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: create_canvas_text_label_renderer_data,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_text_label,
};

fn create_canvas_text_label_renderer_data(
    _state: &mut CanvasRenderState,
    _source: &NodeRef,
) -> Option<RendererDataRef> {
    let data: CanvasTextLabelData = allocate_entity();
    return Some(Arc::new(RwLock::new(data)));
}

/// Draws a label's text runs and underline at the proxy transform and opacity.
pub fn draw_canvas_text_label(
    state: &mut CanvasRenderState,
    proxy: &RenderProxy2D<CanvasRenderState>,
) {
    draw_canvas_scene2d(state, proxy);
    let source = proxy.proxy.source.read().unwrap();
    let Some(label) = source.as_any().downcast_ref::<TextLabel>() else {
        return;
    };
    if label.data.text.is_empty() {
        return;
    }
    let Some(context) = state.context.clone() else {
        return;
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, proxy.proxy.blend_mode.as_deref());
    }
    set_canvas_global_alpha(state, proxy.proxy.alpha);
    set_canvas_transform(state, &*context.handle, &proxy.transform_2d);

    let mut renderer_data = proxy
        .proxy
        .renderer_data
        .as_ref()
        .map(|data| data.write().unwrap());
    let text_data = renderer_data
        .as_mut()
        .and_then(|data| data.as_any_mut().downcast_mut::<CanvasTextLabelData>());
    let context = context.handle;
    context.save();
    apply_canvas_text_raster(
        state,
        &CanvasTextRaster {
            antialiasing: label.data.antialiasing,
            fractional_positioning: label.data.fractional_positioning,
            hinting: label.data.hinting,
        },
    );
    if let Some(layout) = get_canvas_text_label_layout(label, text_data, context.clone()) {
        paint_canvas_text_label(&*context, &label.data.text, &layout.read().unwrap());
    }
    context.restore();
}

fn get_canvas_text_label_layout(
    source: &TextLabel,
    renderer_data: Option<&mut CanvasTextLabelData>,
    context: Arc<dyn Canvas2DContext>,
) -> Option<Ref<TextLayoutResult>> {
    let revision = get_node_local_content_revision(source);
    let runtime = get_text_label_runtime(source);
    let builder = {
        let runtime = runtime.read().unwrap();
        if renderer_data
            .as_ref()
            .is_some_and(|data| data.last_content_id == Some(revision))
            && runtime.text_layout_using_content_id == revision as i32
            && runtime.text_layout.is_some()
        {
            return runtime.text_layout.clone();
        }
        runtime.build_text_layout_params.clone()
    };
    let params = builder(source, canvas_text_measure(context))?;
    let mut layout = create_text_layout_result();
    compute_text_layout(&mut layout, &params);
    let result = {
        let mut runtime = runtime.write().unwrap();
        let result = get_text_layout_result(&mut runtime);
        *result.write().unwrap() = layout;
        runtime.text_layout_using_content_id = revision as i32;
        runtime.text_layout_using_text = Some(source.data.text.clone());
        result
    };
    if let Some(data) = renderer_data {
        data.last_content_id = Some(revision);
    }
    return Some(result);
}

// flight-lint: allow(f64) f32 text metrics widen into the Canvas spatial coordinate lane
fn paint_canvas_text_label(context: &dyn Canvas2DContext, text: &str, layout: &TextLayoutResult) {
    context.set_text_baseline("alphabetic");
    context.set_text_align("start");
    let text: Vec<u16> = text.encode_utf16().collect();
    let mut runs = Vec::new();
    for group in &layout.groups {
        let format = group.format.read().unwrap();
        let color = compute_rgba_css_string(format.color.unwrap_or(0x000000ff));
        context.set_font(&compute_text_format_font_string(&format));
        context.set_letter_spacing(&compute_text_format_letter_spacing_string(&format));
        context.set_fill_style(&color);
        let x = f64::from(group.offset_x);
        let y = f64::from(group.offset_y + group.ascent * 0.815);
        // Each tab-free run draws at its layout x, so text after a tab sits on the layout's tab stop.
        compute_text_layout_group_runs(&mut runs, &text, group);
        for run in &runs {
            let slice = String::from_utf16_lossy(&text[run.start..run.end]);
            context.fill_text(&slice, x + f64::from(run.x), y);
        }

        if format.underline.unwrap_or(false) {
            let line_y = y + f64::from(group.descent);
            context.set_stroke_style(&color);
            context.set_line_width(f64::from((format.size.unwrap_or(12.0) / 16.0).max(1.0)));
            context.begin_path();
            context.move_to(x, line_y);
            context.line_to(x + f64::from(group.width), line_y);
            context.stroke();
        }
    }
}
