//! flight-compiler: target-native

//! Drawing the field and formatted runs of a RichText node directly on a canvas.

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderer dispatch over the host Canvas 2D context
// flight-lint: allow-file(f64, f32) Canvas uses spatial f64 while text layout uses f32 metrics

use std::sync::Arc;

use flight_color::compute_rgba_css_string;
use flight_host::Canvas2DContext;
use flight_node::get_node_local_content_revision;
use flight_render::{NodeRenderer, RenderProxy2D, noop_renderer_data};
use flight_surface::{CanvasTextRaster, HostCanvasCapability, SurfaceRef, set_canvas_text_raster};
use flight_text::contract::{
    RichText, build_rich_text_layout_params, compute_text_format_font_string,
    compute_text_format_letter_spacing_string, get_rich_text_runtime,
    get_rich_text_scroll_y_offset, get_text_layout_result,
};
use flight_textlayout::contract::compute_text_layout_group_runs;
use flight_textlayout::{
    TextBoundsSpec, TextLayoutResult, compute_text_bounds_height, compute_text_bounds_width,
    compute_text_layout, create_text_layout_result, get_rich_text_selection_rectangles,
};

use crate::canvas_node2d::draw_canvas_scene2d;
use crate::canvas_render_state::set_canvas_global_alpha;
use crate::canvas_text_measure::canvas_text_measure;
use crate::canvas_text_raster::apply_canvas_text_raster;
use crate::canvas_transform::set_canvas_transform;
use crate::types::CanvasRenderState;

/// The static RichText renderer draws the field, selection, and formatted runs.
pub static CANVAS_RICH_TEXT_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<CanvasRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_rich_text,
};

pub(crate) struct CanvasRichTextViewport {
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) scroll_x: f64,
    pub(crate) scroll_y: f64,
    first_line: usize,
}

pub(crate) fn canvas_rich_text_viewport(
    field: &RichText,
    layout: &TextLayoutResult,
) -> CanvasRichTextViewport {
    let data = &field.data;
    let spec = TextBoundsSpec {
        auto_size: data.auto_size,
        height: data.height as f32,
        width: data.width as f32,
        word_wrap: Some(data.word_wrap),
    };
    let first_line = (data.scroll_v - 1.0).max(0.0) as usize;
    return CanvasRichTextViewport {
        width: f64::from(compute_text_bounds_width(&spec, layout)),
        height: f64::from(compute_text_bounds_height(&spec, layout)),
        scroll_x: data.scroll_h,
        scroll_y: get_rich_text_scroll_y_offset(&layout.line_heights, first_line),
        first_line,
    };
}

/// Draws a RichText field and clips its scrolled text and selection to the field bounds.
pub fn draw_canvas_rich_text(
    state: &mut CanvasRenderState,
    proxy: &RenderProxy2D<CanvasRenderState>,
) {
    draw_canvas_scene2d(state, proxy);
    let source = proxy.proxy.source.read().unwrap();
    let Some(field) = source.as_any().downcast_ref::<RichText>() else {
        return;
    };
    let Some(context) = state.context.clone() else {
        return;
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, proxy.proxy.blend_mode.as_deref());
    }
    let alpha = proxy.proxy.alpha;
    set_canvas_global_alpha(state, alpha);
    set_canvas_transform(state, &*context.handle, &proxy.transform_2d);

    let context = context.handle;
    context.save();
    apply_canvas_text_raster(state, &get_canvas_rich_text_raster(field));
    let layout = layout_and_paint_canvas_rich_text(&context, field, alpha);
    context.restore();

    let runtime = get_rich_text_runtime(field)
        .read()
        .unwrap()
        .text_label
        .clone();
    let mut runtime = runtime.write().unwrap();
    *get_text_layout_result(&mut runtime).write().unwrap() = layout;
    runtime.text_layout_using_content_id = get_node_local_content_revision(field) as i32;
    runtime.text_layout_using_text = Some(field.data.text.clone());
}

/// Lays out `field` and draws it into `pixels`, straight-alpha RGBA rows of `width`x`height` the
/// caller owns, with no scene render pass. The field draws at the pixels' origin in its own local
/// space at full alpha (no node transform, alpha, blend mode or effects apply) and composites over
/// what `pixels` already holds. `canvas` lends one temporary surface for the draw, so the glyphs are
/// the ones that host rasterizes. Layout and painting are the scene renderer's own: both call one
/// routine that measures through the context, lays out, and paints the background, border,
/// selection and formatted runs, so the two cannot drift. Returns `false`, with `pixels` unchanged,
/// when their length is not `width * height * 4` or the host cannot create a surface of that extent.
pub fn draw_canvas_rich_text_into_pixels(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    canvas: &HostCanvasCapability,
    field: &RichText,
) -> bool {
    let length = (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4));
    if width == 0 || height == 0 || length != Some(pixels.len()) {
        return false;
    }
    let Some(surface) = (canvas.create_surface)(f64::from(width), f64::from(height)) else {
        return false;
    };
    let context = surface.read().unwrap().context.handle.clone();
    context.put_image_data(pixels, width, height, 0, 0);
    let erased: SurfaceRef = surface.clone();
    context.save();
    set_canvas_text_raster(canvas, &erased, &get_canvas_rich_text_raster(field));
    layout_and_paint_canvas_rich_text(&context, field, 1.0);
    context.restore();
    let mut drawn = Vec::with_capacity(pixels.len());
    let read = context.get_image_data(&mut drawn, 0, 0, width, height);
    (canvas.destroy_surface)(&surface);
    if !read || drawn.len() != pixels.len() {
        return false;
    }
    pixels.copy_from_slice(&drawn);
    return true;
}

/// Rich text contributes no geometry to a Canvas shape mask.
pub fn draw_canvas_rich_text_mask(
    state: &mut CanvasRenderState,
    proxy: &RenderProxy2D<CanvasRenderState>,
) {
    draw_canvas_scene2d(state, proxy);
}

fn get_canvas_rich_text_raster(field: &RichText) -> CanvasTextRaster {
    return CanvasTextRaster {
        antialiasing: field.data.antialiasing,
        fractional_positioning: field.data.fractional_positioning,
        hinting: field.data.hinting,
    };
}

// The one layout-and-paint step the scene renderer and the scene-free pixel draw share: measure
// through `context`, lay the field out at its own width, and paint it in the context's current space.
fn layout_and_paint_canvas_rich_text(
    context: &Arc<dyn Canvas2DContext>,
    field: &RichText,
    alpha: f32,
) -> TextLayoutResult {
    let mut params = build_rich_text_layout_params(field, canvas_text_measure(context.clone()));
    params.width = field.data.width as f32;
    let mut layout = create_text_layout_result();
    compute_text_layout(&mut layout, &params);
    paint_canvas_rich_text(&**context, field, &params.text, &layout, alpha);
    return layout;
}

fn paint_canvas_rich_text(
    context: &dyn Canvas2DContext,
    field: &RichText,
    text: &str,
    layout: &TextLayoutResult,
    alpha: f32,
) {
    let data = &field.data;
    let viewport = canvas_rich_text_viewport(field, layout);
    if viewport.width <= 0.0 || viewport.height <= 0.0 {
        return;
    }
    if data.background {
        context.set_fill_style(&compute_rgba_css_string(data.background_color));
        context.fill_rect(0.0, 0.0, viewport.width, viewport.height);
    }
    if data.border {
        context.set_stroke_style(&compute_rgba_css_string(data.border_color));
        context.set_line_width(1.0);
        context.stroke_rect(0.0, 0.0, viewport.width, viewport.height);
    }
    if text.is_empty() {
        return;
    }

    context.begin_path();
    context.rect(0.0, 0.0, viewport.width, viewport.height);
    context.clip("nonzero");
    if data.selectable {
        paint_canvas_rich_text_selection(context, field, layout, &viewport, alpha);
    }
    paint_canvas_rich_text_runs(context, data.text_color, text, layout, &viewport);
}

fn paint_canvas_rich_text_runs(
    context: &dyn Canvas2DContext,
    text_color: u32,
    text: &str,
    layout: &TextLayoutResult,
    viewport: &CanvasRichTextViewport,
) {
    context.set_text_baseline("alphabetic");
    context.set_text_align("start");
    let utf16: Vec<u16> = text.encode_utf16().collect();
    let mut last_bullet_line = None;
    let mut runs = Vec::new();
    for group in &layout.groups {
        if group.line_index < viewport.first_line {
            continue;
        }
        let format = group.format.read().unwrap();
        let color = compute_rgba_css_string(format.color.unwrap_or(text_color));
        context.set_font(&compute_text_format_font_string(&format));
        context.set_letter_spacing(&compute_text_format_letter_spacing_string(&format));
        context.set_fill_style(&color);
        let x = f64::from(group.offset_x) - viewport.scroll_x;
        let y = f64::from(group.offset_y + group.ascent) - viewport.scroll_y;

        if format.bullet.unwrap_or(false) && last_bullet_line != Some(group.line_index) {
            last_bullet_line = Some(group.line_index);
            let bullet = "\u{2022}";
            let bullet_width = f64::from(context.measure_text(bullet).width);
            context.fill_text(bullet, x - bullet_width - 4.0, y);
        }
        // Each tab-free run draws at its layout x, so text after a tab sits on the layout's tab stop.
        compute_text_layout_group_runs(&mut runs, &utf16, group);
        for run in &runs {
            let slice = String::from_utf16_lossy(&utf16[run.start..run.end]);
            context.fill_text(&slice, x + f64::from(run.x), y);
        }

        let underline = format.underline.unwrap_or(false);
        let strike = format.strikethrough.unwrap_or(false);
        if underline || strike {
            context.set_stroke_style(&color);
            context.set_line_width(f64::from((format.size.unwrap_or(12.0) / 16.0).max(1.0)));
            let end_x = x + f64::from(group.width);
            if underline {
                stroke_canvas_text_decoration(context, x, end_x, y + f64::from(group.descent));
            }
            if strike {
                stroke_canvas_text_decoration(
                    context,
                    x,
                    end_x,
                    y - f64::from(group.ascent) * 0.35,
                );
            }
        }
    }
}

fn paint_canvas_rich_text_selection(
    context: &dyn Canvas2DContext,
    source: &RichText,
    layout: &TextLayoutResult,
    viewport: &CanvasRichTextViewport,
    alpha: f32,
) {
    let runtime = get_rich_text_runtime(source);
    let (begin, end) = {
        let runtime = runtime.read().unwrap();
        (runtime.selection_begin_index, runtime.selection_end_index)
    };
    if begin == end {
        return;
    }
    let mut selection = Vec::new();
    get_rich_text_selection_rectangles(&mut selection, begin, end, layout);
    context.set_fill_style("#0078d7");
    context.set_global_alpha((alpha * 0.35).min(1.0));
    for rect in &selection {
        context.fill_rect(
            f64::from(rect.x) - viewport.scroll_x,
            f64::from(rect.y) - viewport.scroll_y,
            f64::from(rect.width),
            f64::from(rect.height),
        );
    }
    context.set_global_alpha(alpha);
}

fn stroke_canvas_text_decoration(context: &dyn Canvas2DContext, start_x: f64, end_x: f64, y: f64) {
    context.begin_path();
    context.move_to(start_x, y);
    context.line_to(end_x, y);
    context.stroke();
}
