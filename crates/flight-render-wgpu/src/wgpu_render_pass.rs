//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17: render-wgpu contracts carry native wgpu values and Rust callback/trait-object forms of the TS GPU* and closure types
//! The render-pass bracket (TS `wgpuRenderPass.ts`). A pass handle borrows its state, so a nested
//! pass reborrows the enclosing one and brackets close innermost first by construction; the pass
//! data lives on the state's pass stack.

use flight_entity::EntityRuntimeSlot;
use flight_entity::Kind;
use flight_render::{RenderProxy2D, RenderTargetClear, register_retained_node_renderer};
use std::sync::Arc;

use crate::types::*;
use crate::wgpu_command_observer::{
    WgpuClearColorRecord, WgpuColorLoadRecord, WgpuCommandRecord, WgpuRenderPassBeginRecord,
    record_wgpu_command,
};
use crate::wgpu_frame::{begin_wgpu_frame, submit_wgpu_frame};
use crate::wgpu_render_state::get_wgpu_render_state_native_device;
use crate::wgpu_render_target::{
    get_wgpu_render_target_depth_stencil_view, get_wgpu_render_target_extent,
    get_wgpu_render_target_format, get_wgpu_render_target_supersample_scale,
};
use crate::wgpu_screen_render_target::bind_wgpu_screen_render_target;

/// Exclusively borrows the existing encoder for a custom draw in its active pass.
#[must_use = "keep the custom draw alive until the commands are recorded"]
pub struct WgpuCustomDraw<'a> {
    state: &'a mut WgpuRenderState,
    // What the draw's validated commands have bound, created on first use.
    recorder: Option<WgpuCustomDrawRecorder>,
    // A draw into a caller-owned target records into a pass and encoder of its own, submitted when
    // the draw ends; `None` for a draw lent from Flight's pass.
    caller: Option<WgpuCustomCallerPass>,
}

// The pass a caller-owned target draw records into. The pass is ended before its encoder finishes;
// both are `None` once submitted.
struct WgpuCustomCallerPass {
    encoder: Option<wgpu::CommandEncoder>,
    pass: Option<wgpu::RenderPass<'static>>,
    target: WgpuCustomDrawTarget,
}

/// A retained inline renderer receives a scoped encoder loan and its prepared node.
pub type WgpuCustomNodeRenderer =
    Arc<dyn Fn(&mut WgpuCustomDraw<'_>, &RenderProxy2D<WgpuRenderState>) + Send + Sync>;

/// Flushes the state owner's queued draws before lending the current pass encoder. A suspended
/// pass or a state without a pass cannot be lent.
pub fn begin_wgpu_custom_draw(state: &mut WgpuRenderState) -> Option<WgpuCustomDraw<'_>> {
    if state.runtime.render_pass.is_none() || state.runtime.pass_stack.is_empty() {
        return None;
    }
    if let Some(flush) = state.runtime.flush_pending_draws {
        flush(state);
    }
    if state.runtime.render_pass.is_none() || state.runtime.pass_stack.is_empty() {
        return None;
    }
    Some(WgpuCustomDraw {
        state,
        recorder: None,
        caller: None,
    })
}

/// Opens a custom draw into a caller-owned target, in a pass and command encoder of its own (TS
/// `beginWgpuCustomRenderTargetDraw`). Aspects named in `clear` are overwritten and omitted ones
/// load; every aspect is stored. It runs inside or outside Flight's passes without touching them,
/// and its commands are submitted on the state's queue by `end_wgpu_custom_render_target_draw`,
/// ahead of Flight's open frame. A target made on another device or a contained panic returns
/// `None`.
pub fn begin_wgpu_custom_render_target_draw<'a>(
    state: &'a mut WgpuRenderState,
    target: &WgpuCustomRenderTarget,
    clear: Option<&RenderTargetClear>,
) -> Option<WgpuCustomDraw<'a>> {
    if !Arc::ptr_eq(&target.device_identity, &state.device.handle) {
        return None;
    }
    let device = get_wgpu_render_state_native_device(state).device;
    let has_color = clear.is_some_and(|clear| clear.color.is_some() || clear.colors.is_some());
    let color_load = if has_color {
        wgpu::LoadOp::Clear(resolve_wgpu_clear_color(clear))
    } else {
        wgpu::LoadOp::Load
    };
    let format = target.target.depth_stencil_format;
    let depth_ops = format.has_depth_aspect().then(|| wgpu::Operations {
        load: match clear.and_then(|clear| clear.depth) {
            Some(depth) => wgpu::LoadOp::Clear(depth),
            None => wgpu::LoadOp::Load,
        },
        store: wgpu::StoreOp::Store,
    });
    // TS `number`: WebGPU's stencilClearValue is an unsigned 32-bit integer, so negatives clamp to 0.
    let stencil_ops = format.has_stencil_aspect().then(|| wgpu::Operations {
        load: match clear.and_then(|clear| clear.stencil) {
            Some(stencil) => wgpu::LoadOp::Clear(stencil.max(0) as u32),
            None => wgpu::LoadOp::Load,
        },
        store: wgpu::StoreOp::Store,
    });
    let opened = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        let pass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.color_view,
                    depth_slice: None,
                    resolve_target: target.resolve_view.as_ref(),
                    ops: wgpu::Operations {
                        load: color_load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth_stencil_view,
                    depth_ops,
                    stencil_ops,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            })
            .forget_lifetime();
        return (encoder, pass);
    }))
    .ok()?;
    let (encoder, pass) = opened;
    return Some(WgpuCustomDraw {
        state,
        recorder: None,
        caller: Some(WgpuCustomCallerPass {
            encoder: Some(encoder),
            pass: Some(pass),
            target: target.target,
        }),
    });
}

/// Opens a render pass into `target` and returns the handle to draw through (TS
/// `beginWgpuRenderPass`). Aspects named in `clear` are overwritten; omitted aspects load. Passes
/// nest across targets: an offscreen pass opened inside a screen pass suspends it, and ending the
/// inner one resumes the outer with load. The pass opens the frame when none is open.
pub fn begin_wgpu_render_pass<'a>(
    state: &'a mut WgpuRenderState,
    target: &WgpuRenderTarget,
    clear: Option<&RenderTargetClear>,
) -> WgpuRenderPass<'a> {
    // A WebGPU pass encoder cannot be suspended, only ended; the enclosing pass is re-recorded from
    // its saved attachments when this one ends.
    state.runtime.render_pass = None;
    if let Some(enclosing) = state.runtime.pass_stack.last_mut() {
        enclosing.has_encoder = false;
    }

    let owns_frame = state.runtime.command_encoder.is_none();
    begin_wgpu_frame(state);

    let runtime = &mut state.runtime;
    let saved = WgpuSavedPassState {
        clip_forms: std::mem::take(&mut runtime.clip_forms),
        color_format: runtime.current_color_format,
        current_mask_depth: runtime.current_mask_depth,
        current_scissor_rect: runtime.current_scissor_rect,
        mask_write_mode: runtime.mask_write_mode,
        render_target: runtime.current_render_target.clone(),
        render_target_viewport: runtime.render_target_viewport,
        scissor_stack: std::mem::take(&mut runtime.scissor_stack),
    };

    let color_view = bind_wgpu_render_pass_target(state, target);
    let scale = get_wgpu_render_target_supersample_scale(target) as f32;
    let (width, height) = get_wgpu_render_target_extent(target);
    let viewport = WgpuRenderPassViewport {
        height: height as f32 / scale,
        width: width as f32 / scale,
    };
    let record = WgpuRenderPassRecord {
        runtime: EntityRuntimeSlot::default(),
        physical_scissor: [0, 0, width, height],
        color_view: color_view.clone(),
        has_encoder: false,
        owns_frame,
        saved,
        target: target.clone(),
        viewport,
    };

    let runtime = &mut state.runtime;
    runtime.pass_stack.push(record);
    runtime.current_render_target = Some(target.clone());
    runtime.current_color_format = Some(get_wgpu_render_target_format(target));
    runtime.render_target_viewport = Some(viewport);
    // A pass owns its logical clip unwind state. Inheriting the enclosing entries would let a nested
    // pass pop clips it never pushed.
    runtime.clip_forms = Vec::new();
    runtime.current_mask_depth = 0;
    runtime.mask_write_mode = false;
    runtime.current_scissor_rect = None;
    runtime.scissor_stack = Vec::new();

    let encoder = record_wgpu_render_pass_encoder(state, target, &color_view, clear, false);
    let index = state.runtime.pass_stack.len() - 1;
    state.runtime.pass_stack[index].has_encoder = true;
    state.runtime.render_pass = Some(encoder);
    return WgpuRenderPass { state, index };
}

// The color view to attach: the swap-chain (or supersample) view for a screen target, the target's
// own view for a texture target. Screen storage is sized to its surface here.
fn bind_wgpu_render_pass_target(
    state: &mut WgpuRenderState,
    target: &WgpuRenderTarget,
) -> wgpu::TextureView {
    return match target {
        WgpuRenderTarget::Screen(screen) => {
            let view = bind_wgpu_screen_render_target(state, &mut screen.write().unwrap());
            state.runtime.frame_screen_target = Some(screen.clone());
            view
        }
        WgpuRenderTarget::Texture(texture) => texture.read().unwrap().view.clone(),
    };
}

/// Restores Flight's dynamic draw state in the same pass and frame.
pub fn end_wgpu_custom_draw(draw: WgpuCustomDraw<'_>) {
    drop(draw);
}

/// Ends a caller-owned target draw's pass and submits its commands on the state's queue (TS
/// `endWgpuCustomRenderTargetDraw`). Returns false when the device reports a validation error for
/// them, such as an attachment from another device, or a panic is contained; a draw lent from
/// Flight's pass is ended as `end_wgpu_custom_draw` ends it and returns false.
pub fn end_wgpu_custom_render_target_draw(mut draw: WgpuCustomDraw<'_>) -> bool {
    let device = get_wgpu_render_state_native_device(draw.state);
    let Some(caller) = draw.caller.as_mut() else {
        return false;
    };
    return submit_wgpu_custom_caller_pass(&device, caller);
}

/// Ends the pass (TS `endWgpuRenderPass`): closes its encoder, restores the enclosing pass state,
/// resumes the enclosing pass with load, and submits the frame when this pass opened it. The
/// handle is consumed, so ending twice or out of order cannot be written; a stack the borrow did not
/// keep in order is a programmer error and panics.
pub fn end_wgpu_render_pass(pass: WgpuRenderPass<'_>) {
    let state = pass.state;
    if state.runtime.pass_stack.len() != pass.index + 1 {
        panic!("endWgpuRenderPass: this pass is not the innermost open pass");
    }
    let record = state.runtime.pass_stack.pop().unwrap();
    state.runtime.render_pass = None;

    let saved = record.saved;
    let runtime = &mut state.runtime;
    runtime.current_render_target = saved.render_target;
    runtime.current_color_format = saved.color_format;
    runtime.render_target_viewport = saved.render_target_viewport;
    runtime.clip_forms = saved.clip_forms;
    runtime.current_mask_depth = saved.current_mask_depth;
    runtime.mask_write_mode = saved.mask_write_mode;
    runtime.current_scissor_rect = saved.current_scissor_rect;
    runtime.scissor_stack = saved.scissor_stack;

    if !state.runtime.pass_stack.is_empty() {
        let enclosing = state.runtime.pass_stack.len() - 1;
        resume_wgpu_render_pass_at(state, enclosing);
    }
    if record.owns_frame {
        submit_wgpu_frame(state);
    }
}

/// The innermost open pass, when a caller holds the state rather than the handle (TS
/// `getWgpuActiveRenderPass`); `None` outside any pass.
pub fn get_wgpu_active_render_pass(state: &WgpuRenderState) -> Option<&WgpuRenderPassRecord> {
    return state.runtime.pass_stack.last();
}

/// The innermost open pass as a drawing handle (TS `getWgpuActiveRenderPass`, whose result is the
/// pass handle a caller suspends and resumes); `None` outside any pass. Rust splits the record
/// (`get_wgpu_active_render_pass`) from the handle that borrows the state.
// flight-lint: allow(conform-extra) the handle form of the source getWgpuActiveRenderPass: Rust splits the pass record from the handle that borrows its state
pub fn get_wgpu_active_render_pass_handle(
    state: &mut WgpuRenderState,
) -> Option<WgpuRenderPass<'_>> {
    let index = state.runtime.pass_stack.len().checked_sub(1)?;
    return Some(WgpuRenderPass { state, index });
}

// The live pass encoder, without touching the draw's validated command state.
//
// SAFETY: the caller must leave the encoder in this slot.
pub(crate) unsafe fn get_wgpu_custom_draw_encoder<'scope>(
    draw: &'scope mut WgpuCustomDraw<'_>,
) -> &'scope mut wgpu::RenderPass<'static> {
    if let Some(caller) = draw.caller.as_mut() {
        return caller
            .pass
            .as_mut()
            .expect("an open caller target draw has its pass");
    }
    return draw
        .state
        .runtime
        .render_pass
        .as_mut()
        .expect("an active custom draw has a pass encoder");
}

/// Lends the live native pass encoder with its borrow bounded by the custom draw: the explicit
/// escape from the validated commands. Raw calls change what the pass has bound, so the draw's
/// validated commands forget their pipeline, bind groups and buffers, and must set them again
/// before their next draw.
///
/// # Safety
/// The caller may record commands into this encoder and must leave the encoder in this slot.
/// Moving, replacing, or ending the encoder would break the owning render pass's scope.
pub unsafe fn get_wgpu_custom_draw_pass<'scope>(
    draw: &'scope mut WgpuCustomDraw<'_>,
) -> &'scope mut wgpu::RenderPass<'static> {
    if let Some(recorder) = draw.recorder.as_mut() {
        recorder.pipeline = None;
        recorder.bind_groups.clear();
        recorder.dynamic_groups.clear();
        recorder.vertex_buffers.clear();
        recorder.index_buffer = None;
    }
    // SAFETY: the caller upholds this function's contract.
    return unsafe { get_wgpu_custom_draw_encoder(draw) };
}

/// Gets the device, attachment format and current stencil depth for a custom pipeline.
// flight-lint: allow(conform-extra) the native C recorder validates pipelines for the active pass
pub fn get_wgpu_custom_draw_pipeline_target(
    draw: &WgpuCustomDraw<'_>,
) -> (wgpu::Device, wgpu::TextureFormat, u32) {
    let state = &*draw.state;
    if let Some(caller) = draw.caller.as_ref() {
        return (
            get_wgpu_render_state_native_device(state).device,
            caller.target.color_format,
            caller.target.stencil_reference,
        );
    }
    let target = &state
        .runtime
        .pass_stack
        .last()
        .expect("an active custom draw has a target")
        .target;
    (
        get_wgpu_render_state_native_device(state).device,
        get_wgpu_render_target_format(target),
        state.runtime.current_mask_depth,
    )
}

pub(crate) fn get_wgpu_custom_draw_recorder_slot<'scope>(
    draw: &'scope mut WgpuCustomDraw<'_>,
) -> &'scope mut Option<WgpuCustomDrawRecorder> {
    return &mut draw.recorder;
}

pub(crate) fn get_wgpu_custom_draw_state<'scope>(
    draw: &'scope WgpuCustomDraw<'_>,
) -> &'scope WgpuRenderState {
    return draw.state;
}

/// The formats, sample count, physical extent and stencil reference a custom draw must match (TS
/// `getWgpuCustomDrawTarget`).
pub fn get_wgpu_custom_draw_target(draw: &WgpuCustomDraw<'_>) -> WgpuCustomDrawTarget {
    if let Some(caller) = draw.caller.as_ref() {
        return caller.target;
    }
    let state = &*draw.state;
    let target = &state
        .runtime
        .pass_stack
        .last()
        .expect("an active custom draw has a target")
        .target;
    // Attachments in one pass share a sample count, so the depth-stencil texture reports the pass's.
    let depth_stencil = get_wgpu_render_target_depth_stencil_view(target);
    let depth_stencil = depth_stencil.texture();
    return WgpuCustomDrawTarget {
        caller_owned: false,
        color_format: get_wgpu_render_target_format(target),
        depth_stencil_format: depth_stencil.format(),
        height: depth_stencil.height(),
        sample_count: depth_stencil.sample_count(),
        stencil_reference: state.runtime.current_mask_depth,
        width: depth_stencil.width(),
    };
}

/// The logical extent of the innermost open pass (TS `getWgpuRenderPassViewport`). Panics outside
/// a pass: a draw with no target bound is API misuse.
pub fn get_wgpu_render_pass_viewport(state: &WgpuRenderState) -> WgpuRenderPassViewport {
    let Some(viewport) = state.runtime.render_target_viewport else {
        panic!("No Wgpu render pass is open — call beginWgpuRenderPass first");
    };
    return viewport;
}

fn record_wgpu_render_pass_encoder(
    state: &mut WgpuRenderState,
    target: &WgpuRenderTarget,
    color_view: &wgpu::TextureView,
    clear: Option<&RenderTargetClear>,
    resume: bool,
) -> wgpu::RenderPass<'static> {
    let has_color = clear.is_some_and(|clear| clear.color.is_some() || clear.colors.is_some());
    let depth_stencil_view = get_wgpu_render_target_depth_stencil_view(target);
    let (width, height) = get_wgpu_render_target_extent(target);
    let color_load = if has_color {
        wgpu::LoadOp::Clear(resolve_wgpu_clear_color(clear))
    } else {
        wgpu::LoadOp::Load
    };
    let depth_clear = clear.and_then(|clear| clear.depth);
    // TS `number`: WebGPU's stencilClearValue is an unsigned 32-bit integer, so negatives clamp to 0.
    let stencil_clear = clear.and_then(|clear| clear.stencil).unwrap_or(0).max(0) as u32;
    let native = get_wgpu_render_state_native_device(state);
    record_wgpu_command(&native, || {
        return WgpuCommandRecord::BeginRenderPass(WgpuRenderPassBeginRecord {
            color: match color_load {
                wgpu::LoadOp::Clear(color) => WgpuColorLoadRecord::Clear(WgpuClearColorRecord {
                    a: color.a,
                    b: color.b,
                    g: color.g,
                    r: color.r,
                }),
                _ => WgpuColorLoadRecord::Load,
            },
            color_view: color_view.clone(),
            depth_clear,
            stencil_clear,
            stencil_load: resume,
        });
    });
    let encoder = state
        .runtime
        .command_encoder
        .as_mut()
        .expect("a pass records into the frame's command encoder");
    let mut pass = encoder
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: color_load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_stencil_view,
                depth_ops: Some(wgpu::Operations {
                    load: match depth_clear {
                        Some(depth) => wgpu::LoadOp::Clear(depth),
                        None => wgpu::LoadOp::Load,
                    },
                    store: wgpu::StoreOp::Discard,
                }),
                // The stencil holds the open contour clips, so it survives a suspend or an inner
                // pass: stored by every encoder and loaded by a resumed one.
                stencil_ops: Some(wgpu::Operations {
                    load: if resume {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(stencil_clear)
                    },
                    store: wgpu::StoreOp::Store,
                }),
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
        .forget_lifetime();
    pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
    return pass;
}

/// Registers a caller-defined kind in the ordinary scene draw order. Its callback records into
/// the encoder already owned by the enclosing Flight pass.
pub fn register_wgpu_custom_node_renderer(
    state: &mut WgpuRenderState,
    kind: Kind,
    renderer: WgpuCustomNodeRenderer,
) {
    register_retained_node_renderer(
        state,
        kind,
        Arc::new(move |state, proxy| {
            if let Some(mut draw) = begin_wgpu_custom_draw(state) {
                renderer(&mut draw, proxy);
                end_wgpu_custom_draw(draw);
            }
        }),
    );
}

// One color broadcasts to every attachment; `colors` selects per attachment. Only attachment 0 is
// expressible through the load operation, so both resolve to the same value here.
// flight-lint: allow(f64) wgpu::Color carries doubles; the f32 clear widens exactly
fn resolve_wgpu_clear_color(clear: Option<&RenderTargetClear>) -> wgpu::Color {
    // TS `clear?.colors?.[0] ?? clear?.color`: an omitted first entry falls back to the broadcast color.
    let rgba = clear.and_then(|clear| {
        return clear
            .colors
            .as_ref()
            .and_then(|colors| colors.first().copied().flatten())
            .or(clear.color);
    });
    let Some(rgba) = rgba else {
        return wgpu::Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
    };
    return wgpu::Color {
        r: f64::from(rgba[0]),
        g: f64::from(rgba[1]),
        b: f64::from(rgba[2]),
        a: f64::from(rgba[3]),
    };
}

/// Re-records the pass's encoder over the same attachments with load, after a suspend or an inner
/// pass (TS `resumeWgpuRenderPass`). A new encoder starts with a full-target scissor, so the open
/// clip's scissor is re-issued, and the stencil loads what the earlier encoder stored, so contour
/// clips stamped before the break still gate draws.
pub fn resume_wgpu_render_pass(pass: &mut WgpuRenderPass<'_>) {
    let index = pass.index;
    resume_wgpu_render_pass_at(pass.state, index);
}

fn resume_wgpu_render_pass_at(state: &mut WgpuRenderState, index: usize) {
    let target = state.runtime.pass_stack[index].target.clone();
    let color_view = bind_wgpu_render_pass_target(state, &target);
    state.runtime.pass_stack[index].color_view = color_view.clone();
    let encoder = record_wgpu_render_pass_encoder(state, &target, &color_view, None, true);
    state.runtime.pass_stack[index].has_encoder = true;
    let (width, height) = get_wgpu_render_target_extent(&target);
    state.runtime.pass_stack[index].physical_scissor = [0, 0, width, height];
    state.runtime.render_pass = Some(encoder);
    // Only a state that has set a scissor carries the restore (TS parity with the shakeable slot).
    if let Some(scissor_resume) = state.runtime.scissor_resume {
        scissor_resume(state);
    }
}

// Ends the caller pass, finishes its encoder and submits it under a validation scope.
fn submit_wgpu_custom_caller_pass(
    native: &WgpuNativeDevice,
    caller: &mut WgpuCustomCallerPass,
) -> bool {
    drop(caller.pass.take());
    let Some(encoder) = caller.encoder.take() else {
        return false;
    };
    let device = &native.device;
    let queue = &native.queue;
    return crate::wgpu_custom_draw_resources::validate_wgpu_device_call(device, || {
        queue.submit([encoder.finish()]);
    })
    .is_some();
}

/// Ends the pass's encoder while leaving the pass open, so a caller can record its own passes into
/// the same frame (TS `suspendWgpuRenderPass`). Pair with `resume_wgpu_render_pass`.
pub fn suspend_wgpu_render_pass(pass: &mut WgpuRenderPass<'_>) {
    let record = &mut pass.state.runtime.pass_stack[pass.index];
    if !record.has_encoder {
        return;
    }
    record.has_encoder = false;
    pass.state.runtime.render_pass = None;
}

impl Drop for WgpuCustomDraw<'_> {
    fn drop(&mut self) {
        // A caller target draw dropped without its end still submits; only the end reports errors.
        if let Some(caller) = self.caller.as_mut() {
            let device = get_wgpu_render_state_native_device(self.state);
            submit_wgpu_custom_caller_pass(&device, caller);
            return;
        }
        let runtime = &mut self.state.runtime;
        let record = runtime
            .pass_stack
            .last()
            .expect("a custom draw has an active pass");
        let (width, height) = get_wgpu_render_target_extent(&record.target);
        let [x, y, scissor_width, scissor_height] = record.physical_scissor;
        let mask_depth = runtime.current_mask_depth;
        let pass = runtime
            .render_pass
            .as_mut()
            .expect("an active custom draw has a pass encoder");
        pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
        pass.set_stencil_reference(mask_depth);
        pass.set_blend_constant(wgpu::Color::TRANSPARENT);
        pass.set_scissor_rect(x, y, scissor_width, scissor_height);
    }
}
