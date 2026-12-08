//! flight-compiler: target-native

//! Opt-in Canvas 2D post-process pipeline — the parallel of the GL effect pipeline. The scene
//! renders into the pipeline's offscreen canvas between begin and end; end runs the effect list
//! through the per-state registry, ping-ponging pooled offscreen canvases through CSS filters,
//! draw-op compositing and image-data passes, then presents the result into the enclosing pass.
//! The default render loop uses none of this. Only the scene target and the pool are retained.
//! `options.sample_count`, `format` and `depth` are accepted for parity with the GL pipeline but
//! have no Canvas 2D realization and are ignored.

// flight-lint: allow-file(contract-vocabulary) D17 the canvas pipeline ping-pongs scene2d-canvas targets lent by the host canvas capability and dispatches the open Effect/Adjustment family
// flight-lint: allow-file(f64) D1: requested extents are the TS Number device-pixel lane the canvas host carries

use std::sync::{Arc, PoisonError};

use flight_adjustments::{
    Adjustment, bake_color_lut_for_run, create_color_lut_cache, fuse_color_matrices,
    get_adjustment_color_matrix, is_color_lut_adjustment,
};
use flight_effects::EffectStateOptions;
use flight_entity::Ref;
use flight_render::RenderTargetClear;
use flight_scene2d_canvas::{
    CanvasEffectContext, CanvasRenderPass, CanvasRenderState, CanvasRenderTarget,
    CanvasRenderTargetPool, begin_canvas_render_pass, create_canvas_texture_render_target,
    end_canvas_render_pass, get_canvas_active_render_target, get_canvas_host,
    resize_canvas_texture_render_target,
};
use flight_surface::HostCanvasCapability;

use crate::canvas_color_lut_pass::apply_color_lut_pass_to_canvas;
use crate::canvas_color_matrix_pass::apply_color_matrix_pass_to_canvas;
use crate::canvas_effect_compositing::{draw_canvas_effect_pass, get_canvas_effect_target_image};
use crate::canvas_effect_registry::get_canvas_effect_runner;
use crate::types::{CanvasEffectOperation, CanvasEffectState};

/// A pipeline over the state's canvas host with no scene target yet (TS
/// `createCanvasEffectState`).
pub fn create_canvas_effect_state(
    state: &CanvasRenderState,
    options: Option<&EffectStateOptions>,
) -> CanvasEffectState {
    return CanvasEffectState {
        options: options.copied().unwrap_or_default(),
        scene_target: None,
        pool: create_canvas_texture_render_target_pool(get_canvas_host(state)),
        lut_cache: create_color_lut_cache(),
    };
}

/// An empty scratch-target pool whose targets borrow surfaces from `canvas_host` (TS
/// `createCanvasTextureRenderTargetPool`).
pub fn create_canvas_texture_render_target_pool(
    canvas_host: &HostCanvasCapability,
) -> CanvasRenderTargetPool {
    // The scene2d-canvas render-texture pool is the one constructor of this entity; its effect
    // scratch pool is exactly an empty pool over the same host.
    let mut out =
        flight_scene2d_canvas::create_canvas_render_texture_pool(canvas_host).effect_targets;
    initialize_canvas_render_target_pool(&mut out, canvas_host);
    return out;
}

/// Points an empty pool at `canvas_host` (TS `initializeCanvasRenderTargetPool`).
pub fn initialize_canvas_render_target_pool(
    out: &mut CanvasRenderTargetPool,
    canvas_host: &HostCanvasCapability,
) {
    out.canvas_host = canvas_host.clone();
    out.free = Vec::new();
    out.in_use = Vec::new();
}

/// Borrows a scratch target of at least `width` x `height` device pixels from `pool`, resizing a
/// free one or creating one when none is free (TS `acquireCanvasRenderTarget`). Multi-pass recipes
/// borrow with this and return with `release_canvas_render_target`, like a bracket.
pub fn acquire_canvas_render_target(
    pool: &mut CanvasRenderTargetPool,
    width: f64,
    height: f64,
) -> Ref<CanvasRenderTarget> {
    let w = width.ceil().max(1.0);
    let h = height.ceil().max(1.0);
    let target = pool
        .free
        .pop()
        .unwrap_or_else(|| create_canvas_texture_render_target(&pool.canvas_host, w, h));
    {
        let mut guard = target.write().unwrap_or_else(PoisonError::into_inner);
        if f64::from(guard.width) != w || f64::from(guard.height) != h {
            resize_canvas_texture_render_target(&mut guard, w, h);
        }
    }
    pool.in_use.push(target.clone());
    return target;
}

/// Opens the pass the scene draws into, sizing the pipeline's scene target to `pass` (TS
/// `beginCanvasEffectPass`). `clear` is the scene target's clear, transparent when `None`: the
/// background is a per-pass value, not a property the state carries. The pass `pass` belongs to
/// stays open beneath it, and is what the finished chain composites back onto.
// flight-lint: allow(conform-params) D17 the native pass bracket names the render state it opens on
pub fn begin_canvas_effect_pass(
    state: &mut CanvasRenderState,
    pass: &CanvasRenderPass,
    pipeline: &mut CanvasEffectState,
    clear: Option<&RenderTargetClear>,
) -> CanvasRenderPass {
    let width = f64::from(pass.viewport.width);
    let height = f64::from(pass.viewport.height);
    let scene = match &pipeline.scene_target {
        None => {
            let target = create_canvas_texture_render_target(get_canvas_host(state), width, height);
            pipeline.scene_target = Some(target.clone());
            target
        }
        Some(target) => {
            resize_canvas_texture_render_target(
                &mut target.write().unwrap_or_else(PoisonError::into_inner),
                width,
                height,
            );
            target.clone()
        }
    };
    let transparent = RenderTargetClear {
        color: Some([0.0, 0.0, 0.0, 0.0]),
        colors: None,
        depth: None,
        stencil: None,
    };
    return begin_canvas_render_pass(state, &scene, Some(clear.unwrap_or(&transparent)));
}

/// Drops the pipeline's scene target and pooled targets and clears its LUT memo (TS
/// `destroyCanvasEffectState`). Canvas surfaces hold no GPU handles, so there is nothing to free
/// beyond the references.
// flight-lint: allow(conform-params) D17 the native teardown names the render state it belongs to
pub fn destroy_canvas_effect_state(_state: &CanvasRenderState, pipeline: &mut CanvasEffectState) {
    pipeline.scene_target = None;
    pipeline.pool.free.clear();
    pipeline.pool.in_use.clear();
    pipeline.lut_cache.signature = None;
    pipeline.lut_cache.lut = None;
}

/// Ends the scene pass, runs `operations` over the scene in order, and presents the result into
/// the enclosing pass (TS `endCanvasEffectPass`). A maximal run of consecutive pointwise
/// adjustments fuses into one pass: all matrix-tier members fold to one 4x5 matrix, and any
/// LUT-tier member bakes the whole run into one color LUT. An effect, or the end of the list,
/// flushes the run first, so stack order holds. An operation with no registered runner copies its
/// input through unchanged, so a later stage never reads an uninitialized target. With no open
/// enclosing pass to present into, this throws.
// flight-lint: allow(conform-params) D17 the native pass bracket names the render state it closes on
pub fn end_canvas_effect_pass(
    state: &mut CanvasRenderState,
    scene_pass: CanvasRenderPass,
    pipeline: &mut CanvasEffectState,
    operations: &[CanvasEffectOperation],
) {
    let Some(scene) = pipeline.scene_target.clone() else {
        return;
    };
    end_canvas_render_pass(state, scene_pass);

    let (width, height) = {
        let guard = scene.read().unwrap_or_else(PoisonError::into_inner);
        (f64::from(guard.width), f64::from(guard.height))
    };
    let pool = &mut pipeline.pool;
    let lut_cache = &mut pipeline.lut_cache;
    let mut source = scene.clone();
    let mut scratch: Option<(Ref<CanvasRenderTarget>, Ref<CanvasRenderTarget>)> = None;
    let mut pending: Vec<Ref<dyn Adjustment>> = Vec::new();

    for operation in operations {
        let kind = match operation {
            CanvasEffectOperation::Adjustment(adjustment) => {
                let guard = adjustment.read().unwrap_or_else(PoisonError::into_inner);
                if get_adjustment_color_matrix(&*guard).is_some()
                    || is_color_lut_adjustment(&*guard)
                {
                    drop(guard);
                    pending.push(adjustment.clone());
                    continue;
                }
                guard.adjustment_fields().kind.clone()
            }
            CanvasEffectOperation::Effect(effect) => effect
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .effect_fields()
                .kind
                .clone(),
        };
        let runner = get_canvas_effect_runner(state, &kind);
        let (a, b) = scratch
            .get_or_insert_with(|| {
                let a = acquire_canvas_render_target(pool, width, height);
                let b = acquire_canvas_render_target(pool, width, height);
                (a, b)
            })
            .clone();
        source = flush_canvas_effect_adjustments(&mut pending, lut_cache, source, &a, &b);
        let dest = if Arc::ptr_eq(&source, &a) { b } else { a };
        match (runner, operation) {
            (Some(runner), CanvasEffectOperation::Effect(effect)) => {
                let effect = effect.read().unwrap_or_else(PoisonError::into_inner);
                let mut context = CanvasEffectContext {
                    state,
                    source: &source,
                    dest: &dest,
                    pool,
                };
                runner(&mut context, &*effect);
            }
            // A Rust runner receives an effect, which an adjustment is not; an adjustment that
            // reaches here passes through exactly as an unregistered kind does.
            _ => draw_canvas_effect_pass(
                &dest.read().unwrap_or_else(PoisonError::into_inner),
                &source.read().unwrap_or_else(PoisonError::into_inner),
                "none",
                None,
            ),
        }
        source = dest;
    }
    if !pending.is_empty() {
        let (a, b) = scratch
            .get_or_insert_with(|| {
                let a = acquire_canvas_render_target(pool, width, height);
                let b = acquire_canvas_render_target(pool, width, height);
                (a, b)
            })
            .clone();
        source = flush_canvas_effect_adjustments(&mut pending, lut_cache, source, &a, &b);
    }

    present_canvas_effect_result(
        state,
        &source.read().unwrap_or_else(PoisonError::into_inner),
    );

    if let Some((a, b)) = scratch {
        release_canvas_render_target(pool, &a);
        release_canvas_render_target(pool, &b);
    }
}

// Runs the pending pointwise run as one color pass into whichever scratch target `source` is not,
// and returns the new source; an empty run returns `source` unchanged.
fn flush_canvas_effect_adjustments(
    pending: &mut Vec<Ref<dyn Adjustment>>,
    lut_cache: &mut flight_adjustments::ColorLutCache,
    source: Ref<CanvasRenderTarget>,
    a: &Ref<CanvasRenderTarget>,
    b: &Ref<CanvasRenderTarget>,
) -> Ref<CanvasRenderTarget> {
    if pending.is_empty() {
        return source;
    }
    let dest = if Arc::ptr_eq(&source, a) {
        b.clone()
    } else {
        a.clone()
    };
    {
        let source_guard = source.read().unwrap_or_else(PoisonError::into_inner);
        let dest_guard = dest.read().unwrap_or_else(PoisonError::into_inner);
        let uses_lut = pending.iter().any(|adjustment| {
            is_color_lut_adjustment(&*adjustment.read().unwrap_or_else(PoisonError::into_inner))
        });
        if uses_lut {
            let lut = bake_color_lut_for_run(lut_cache, pending, None);
            apply_color_lut_pass_to_canvas(&source_guard, &dest_guard, &lut);
        } else {
            let guards: Vec<_> = pending
                .iter()
                .map(|adjustment| adjustment.read().unwrap_or_else(PoisonError::into_inner))
                .collect();
            let matrices: Vec<&[f32; 20]> = guards
                .iter()
                .filter_map(|guard| get_adjustment_color_matrix(&**guard))
                .collect();
            apply_color_matrix_pass_to_canvas(
                &source_guard,
                &dest_guard,
                &fuse_color_matrices(&matrices),
            );
        }
    }
    pending.clear();
    return dest;
}

// The pool a recipe borrows scratch targets from: the caller's, or `owned`, a fresh pool over the
// host that lent `source` (TS: the overloads that take no pool). A source with no lending host is
// a screen target, which has no host to borrow scratch surfaces from, and throws.
pub(crate) fn get_canvas_effect_source_pool<'a>(
    pool: Option<&'a mut CanvasRenderTargetPool>,
    source: &CanvasRenderTarget,
    owned: &'a mut Option<CanvasRenderTargetPool>,
) -> &'a mut CanvasRenderTargetPool {
    if let Some(pool) = pool {
        return pool;
    }
    let Some(canvas_host) = &source.canvas_host else {
        flight_entity::throw_type_error(
            "a canvas effect source without a canvas host needs a pool",
        );
    };
    return owned.insert(create_canvas_texture_render_target_pool(canvas_host));
}

// Blits the final result into the pass that enclosed the chain — the screen, ordinarily — read from
// the pass stack rather than the state's current handles: ending the scene pass restores whatever
// was installed before it, which is nothing when a caller ran a chain outside any pass. Presenting
// there would draw through no context at all, so the pipeline says so instead.
fn present_canvas_effect_result(state: &CanvasRenderState, source: &CanvasRenderTarget) {
    let Some(target) = get_canvas_active_render_target(state) else {
        flight_entity::throw_error(
            "endCanvasEffectPass: no enclosing pass is open to present the result into",
        );
    };
    let target = target.read().unwrap_or_else(PoisonError::into_inner);
    let ctx = &*target.context.handle;
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_global_alpha(1.0);
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, f64::from(target.width), f64::from(target.height));
    if let Some(image) = get_canvas_effect_target_image(source) {
        ctx.draw_image(&image, 0.0, 0.0);
    }
    ctx.restore();
}

/// Returns a scratch target to the pool for a later acquire (TS `releaseCanvasRenderTarget`).
pub fn release_canvas_render_target(
    pool: &mut CanvasRenderTargetPool,
    target: &Ref<CanvasRenderTarget>,
) {
    if let Some(index) = pool
        .in_use
        .iter()
        .position(|used| Arc::ptr_eq(used, target))
    {
        pool.in_use.remove(index);
    }
    pool.free.push(target.clone());
}
