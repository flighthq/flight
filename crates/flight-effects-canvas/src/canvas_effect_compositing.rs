//! flight-compiler: target-native

//! Shared Canvas 2D draw helpers for effect recipes. They keep every recipe's compositing
//! boilerplate — save and restore, transform reset, alpha and filter reset, clearing — in one place
//! so each recipe is just its own filter string or draw-op logic.

// flight-lint: allow-file(contract-vocabulary) D17 recipes draw through the host Canvas 2D context trait object of a scene2d-canvas target
// flight-lint: allow-file(f64) D1: sample offsets and target extents are the TS Number device-pixel lane the Canvas 2D context carries

use flight_host::{Canvas2DContext, HostImageSource};
use flight_scene2d_canvas::CanvasRenderTarget;
use flight_surface::get_surface_handle;

/// Accumulates `samples` draws of `source` into `dest` with overlapping alpha, each positioned by
/// `per_sample_transform` (TS `drawCanvasAccumulationPass`): the shared primitive behind
/// directional, radial and motion blur. `dest` is cleared first, and each sample draws at alpha
/// `1 / samples` so the accumulated result integrates to about 1. `per_sample_transform` receives
/// the destination context, the zero-based sample index and the sample count, and applies any 2D
/// transform before the sample draws.
pub fn draw_canvas_accumulation_pass(
    dest: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    samples: f64,
    per_sample_transform: &dyn Fn(&dyn Canvas2DContext, u32, u32),
) {
    let clamped_samples = samples.round().max(1.0) as u32;
    let ctx = &*dest.context.handle;
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, f64::from(dest.width), f64::from(dest.height));
    ctx.set_global_alpha(1.0 / clamped_samples as f32);
    if let Some(image) = get_canvas_effect_target_image(source) {
        for index in 0..clamped_samples {
            ctx.save();
            per_sample_transform(ctx, index, clamped_samples);
            ctx.draw_image(&image, 0.0, 0.0);
            ctx.restore();
        }
    }
    ctx.restore();
}

/// Draws `source` into `dest` 1:1 under a CSS `filter` chain and `composite_operation`
/// (`source-over` when `None`), resetting transform, alpha and filter first so a recipe never
/// inherits a caller's canvas state (TS `drawCanvasEffectPass`). `dest` is cleared first, so the
/// result is exactly `source` under the filter rather than blended over stale pixels.
pub fn draw_canvas_effect_pass(
    dest: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    filter: &str,
    composite_operation: Option<&str>,
) {
    let ctx = &*dest.context.handle;
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_alpha(1.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, f64::from(dest.width), f64::from(dest.height));
    ctx.set_global_composite_operation(composite_operation.unwrap_or("source-over"));
    ctx.set_filter(filter);
    if let Some(image) = get_canvas_effect_target_image(source) {
        ctx.draw_image(&image, 0.0, 0.0);
    }
    ctx.restore();
}

/// Reads every pixel of `source`, lets `transform` rewrite the straight RGBA bytes in place, and
/// writes the result into `dest` (TS `drawCanvasImageDataPass`). `transform` receives the bytes and
/// the pixel count. `dest` is cleared first. This is the per-pixel primitive for effects no CSS
/// filter expresses. `dest` may be `source`.
pub fn draw_canvas_image_data_pass(
    dest: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    transform: &mut dyn FnMut(&mut [u8], usize),
) {
    let width = source.width;
    let height = source.height;
    if width == 0 || height == 0 {
        return;
    }
    let mut data = Vec::new();
    if !source
        .context
        .handle
        .get_image_data(&mut data, 0, 0, width, height)
    {
        return;
    }
    let pixel_count = (width as usize) * (height as usize);
    transform(&mut data, pixel_count);
    let ctx = &*dest.context.handle;
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_alpha(1.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, f64::from(dest.width), f64::from(dest.height));
    ctx.put_image_data(&data, width, height, 0, 0);
    ctx.restore();
}

// A CSS `blur()` for a positive radius, otherwise no filter.
pub(crate) fn get_canvas_blur_filter(radius: f64) -> String {
    if radius > 0.0 {
        return format!("blur({radius}px)");
    }
    return "none".to_string();
}

/// The image a recipe draws a target's pixels through: the target's own surface, or `None` for a
/// surface built around no drawable.
pub(crate) fn get_canvas_effect_target_image(
    target: &CanvasRenderTarget,
) -> Option<HostImageSource> {
    let handle = get_surface_handle(&*target.surface.read().unwrap())?;
    return Some(HostImageSource {
        provider: handle.provider,
        handle: handle.handle,
    });
}

/// Copies `source` into `dest` unchanged (TS `passthroughCanvasEffectPass`): the canvas
/// realization of an effect that is not carried out on Canvas 2D, so the chain still advances.
pub fn passthrough_canvas_effect_pass(dest: &CanvasRenderTarget, source: &CanvasRenderTarget) {
    draw_canvas_effect_pass(dest, source, "none", None);
}
