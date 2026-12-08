//! flight-compiler: target-native

//! Canvas render targets: the presentation surface a caller owns, and offscreen surfaces the
//! renderer borrows from a canvas host and returns.

// flight-lint: allow-file(contract-vocabulary) D17 targets carry the host Canvas 2D context their surface lends and the canvas host that lent it
// flight-lint: allow-file(f64) D1: requested extents are the TS Number device-pixel lane HostCanvasCapability carries

use std::sync::RwLock;

use flight_entity::{EntityRuntimeSlot, Ref};
use flight_surface::{CanvasSurface, HostCanvasCapability};

use crate::canvas_render_surface::{acquire_canvas_surface, destroy_canvas_surface_owned};
use crate::types::{CanvasRenderTarget, CanvasRenderTargetSurfaceOwnership};

/// The presentation surface as a render target (TS `createCanvasScreenRenderTarget`): it draws
/// through the surface's context at the context's canvas extent. The caller keeps the surface.
pub fn create_canvas_screen_render_target(surface: &Ref<CanvasSurface>) -> Ref<CanvasRenderTarget> {
    let context = surface.read().unwrap().context.clone();
    let width = context.handle.get_canvas_width();
    let height = context.handle.get_canvas_height();
    return Ref::new(RwLock::new(CanvasRenderTarget {
        runtime: EntityRuntimeSlot::default(),
        canvas_host: None,
        color_attachments: 1,
        context,
        height,
        surface: surface.clone(),
        surface_ownership: CanvasRenderTargetSurfaceOwnership::Caller,
        width,
    }));
}

/// An offscreen target of at least one device pixel each way, rounding `width` and `height` up,
/// on a surface borrowed from `canvas_host` (TS `createCanvasTextureRenderTarget`). A host that
/// lends no surface is a programmer error and throws.
pub fn create_canvas_texture_render_target(
    canvas_host: &HostCanvasCapability,
    width: f64,
    height: f64,
) -> Ref<CanvasRenderTarget> {
    let (surface, width, height) =
        acquire_canvas_texture_render_target_surface(canvas_host, width, height);
    let context = surface.read().unwrap().context.clone();
    return Ref::new(RwLock::new(CanvasRenderTarget {
        runtime: EntityRuntimeSlot::default(),
        canvas_host: Some(canvas_host.clone()),
        color_attachments: 1,
        context,
        height,
        surface,
        surface_ownership: CanvasRenderTargetSurfaceOwnership::Flight,
        width,
    }));
}

fn acquire_canvas_texture_render_target_surface(
    canvas_host: &HostCanvasCapability,
    width: f64,
    height: f64,
) -> (Ref<CanvasSurface>, u32, u32) {
    let width = width.ceil().max(1.0);
    let height = height.ceil().max(1.0);
    let Some(surface) = acquire_canvas_surface(canvas_host, width, height) else {
        flight_entity::throw_error("Failed to acquire Canvas render target surface.");
    };
    return (surface, width as u32, height as u32);
}

/// Returns an offscreen target's surface to the host that lent it and zeroes its extent (TS
/// `destroyCanvasTextureRenderTarget`). A screen target's surface stays with its caller.
pub fn destroy_canvas_texture_render_target(target: &mut CanvasRenderTarget) {
    if let Some(canvas_host) = &target.canvas_host {
        destroy_canvas_surface_owned(canvas_host, &target.surface);
    }
    target.width = 0;
    target.height = 0;
}

/// Unbinds a screen target from its surface by zeroing its extent (TS
/// `disposeCanvasScreenRenderTarget`); it frees nothing, since the caller owns the surface.
pub fn dispose_canvas_screen_render_target(target: &mut CanvasRenderTarget) {
    target.width = 0;
    target.height = 0;
}

/// Whether `target` presents a caller-owned surface (TS `isCanvasScreenRenderTarget`).
pub fn is_canvas_screen_render_target(target: &CanvasRenderTarget) -> bool {
    return target.surface_ownership == CanvasRenderTargetSurfaceOwnership::Caller;
}

/// Resizes an offscreen target to at least one device pixel each way, rounding up (TS
/// `resizeCanvasTextureRenderTarget`). A canvas resize discards its pixels, so the target takes a
/// fresh surface of the new extent from its host and returns the old one.
pub fn resize_canvas_texture_render_target(
    target: &mut CanvasRenderTarget,
    width: f64,
    height: f64,
) {
    let Some(canvas_host) = target.canvas_host.clone() else {
        flight_entity::throw_type_error("resizeCanvasTextureRenderTarget: not a texture target");
    };
    let (surface, width, height) =
        acquire_canvas_texture_render_target_surface(&canvas_host, width, height);
    destroy_canvas_surface_owned(&canvas_host, &target.surface);
    target.context = surface.read().unwrap().context.clone();
    target.surface = surface;
    target.width = width;
    target.height = height;
}
