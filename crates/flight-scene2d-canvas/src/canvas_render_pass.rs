//! flight-compiler: target-native

//! Opening and closing a render pass into a canvas target.

// flight-lint: allow-file(contract-vocabulary) D17 a pass installs the target's host Canvas 2D context on the state it draws through
// flight-lint: allow-file(f64) D1: clear rectangles are the TS Number device-pixel lane the Canvas 2D context carries

use flight_entity::{EntityRuntimeSlot, Ref};
use flight_render::RenderTargetClear;

use crate::canvas_render_state::emit_canvas_render_state_texture_misses;
use crate::types::{
    CanvasActiveRenderPass, CanvasRenderPass, CanvasRenderPassViewport, CanvasRenderState,
    CanvasRenderTarget, CanvasSavedPassState,
};

/// Opens a pass into `target` (TS `beginCanvasRenderPass`): installs the target's context on the
/// state and resets compositing to source-over, alpha 1, the identity transform and the state's
/// smoothing policy, since a fresh context starts at its own defaults and a reused one carries
/// whatever the last draw left. `clear` names what the target starts from: an opaque color fills
/// it, a transparent one erases it, depth and stencil are ignored, and `None` keeps its pixels.
pub fn begin_canvas_render_pass(
    state: &mut CanvasRenderState,
    target: &Ref<CanvasRenderTarget>,
    clear: Option<&RenderTargetClear>,
) -> CanvasRenderPass {
    let runtime = &mut state.canvas_runtime;
    let id = runtime.next_pass_id;
    runtime.next_pass_id += 1;
    let previous_alpha = runtime.current_alpha;
    let previous_blend_mode = runtime.current_blend_mode.take();
    let guard = target.read().unwrap();
    let context = guard.context.clone();
    let handle = &context.handle;
    handle.set_global_composite_operation("source-over");
    handle.set_global_alpha(1.0);
    runtime.current_alpha = 1.0;
    handle.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    handle.set_image_smoothing_enabled(runtime.image_smoothing_enabled);
    handle.set_image_smoothing_quality(&runtime.image_smoothing_quality);
    clear_canvas_render_pass_target(&guard, clear);
    let viewport = CanvasRenderPassViewport {
        height: guard.height,
        width: guard.width,
    };
    drop(guard);
    let pass = CanvasRenderPass {
        runtime: EntityRuntimeSlot::default(),
        context,
        id,
        target: target.clone(),
        viewport,
    };
    runtime.pass_stack.push(CanvasSavedPassState {
        context: state.context.replace(pass.context.clone()),
        current_alpha: previous_alpha,
        current_blend_mode: previous_blend_mode,
        id,
        viewport,
        target: runtime.current_render_target.replace(target.clone()),
    });
    return pass;
}

// Canvas clears by painting: an opaque color fills, a transparent one erases.
fn clear_canvas_render_pass_target(target: &CanvasRenderTarget, clear: Option<&RenderTargetClear>) {
    let Some(clear) = clear else {
        return;
    };
    let first = clear
        .colors
        .as_ref()
        .and_then(|colors| colors.first().copied().flatten());
    let Some(rgba) = first.or(clear.color) else {
        return;
    };
    let width = f64::from(target.width);
    let height = f64::from(target.height);
    let context = &target.context.handle;
    if rgba[3] <= 0.0 {
        context.clear_rect(0.0, 0.0, width, height);
        return;
    }
    context.set_fill_style(&get_canvas_clear_color_string(rgba));
    context.fill_rect(0.0, 0.0, width, height);
}

/// Ends `pass` (TS `endCanvasRenderPass`): restores the enclosing pass's context, target and
/// compositing shadow, then reports the texture source kinds the pass found no resolver for.
/// Ending a pass that is not the innermost open one is a programmer error and throws.
pub fn end_canvas_render_pass(state: &mut CanvasRenderState, pass: CanvasRenderPass) {
    let runtime = &mut state.canvas_runtime;
    if runtime.pass_stack.last().map(|saved| saved.id) != Some(pass.id) {
        flight_entity::throw_error("endCanvasRenderPass: this pass is not the innermost open pass");
    }
    let saved = runtime.pass_stack.pop().unwrap();
    runtime.current_alpha = saved.current_alpha;
    runtime.current_blend_mode = saved.current_blend_mode;
    runtime.current_render_target = saved.target;
    state.context = saved.context;
    emit_canvas_render_state_texture_misses(state);
}

/// Borrows the innermost open pass, including its original viewport, until the state changes.
pub fn get_canvas_active_render_pass(
    state: &CanvasRenderState,
) -> Option<CanvasActiveRenderPass<'_>> {
    let runtime = &state.canvas_runtime;
    let saved = runtime.pass_stack.last()?;
    return Some(CanvasActiveRenderPass {
        context: state.context.as_ref()?,
        target: runtime.current_render_target.as_ref()?,
        viewport: saved.viewport,
    });
}

/// The target the innermost open pass binds (TS `getCanvasActiveRenderPass`, read through its
/// target), or `None` outside any pass.
pub fn get_canvas_active_render_target(
    state: &CanvasRenderState,
) -> Option<&Ref<CanvasRenderTarget>> {
    return state.canvas_runtime.current_render_target.as_ref();
}

// Linear float RGBA, the clear every backend takes, as the CSS color a canvas fills with.
fn get_canvas_clear_color_string(rgba: [f32; 4]) -> String {
    let channel = |value: f32| (value * 255.0).round().clamp(0.0, 255.0) as u8;
    let alpha = rgba[3].clamp(0.0, 1.0);
    return format!(
        "rgba({}, {}, {}, {alpha})",
        channel(rgba[0]),
        channel(rgba[1]),
        channel(rgba[2])
    );
}
