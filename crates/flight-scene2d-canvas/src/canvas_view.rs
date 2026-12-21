//! flight-compiler: target-native

//! A canvas, its render state and screen target at one stated logical size and pixel ratio (TS
//! `canvasView.ts`).

// flight-lint: allow-file(f64) D1: logical sizes and the pixel ratio are the TS Number lane, like the render state's pixel ratio

use flight_entity::{EntityRuntimeSlot, throw_type_error};
use flight_geometry::create_matrix;
use flight_render::RenderProxies2D;
use flight_surface::{
    HostCanvasCapability, HostSurfaceResizeCapability, SurfaceRef, resize_surface,
};

use crate::canvas_render_state::{create_canvas_render_state, destroy_canvas_render_state};
use crate::canvas_render_target::{
    create_canvas_screen_render_target, dispose_canvas_screen_render_target,
};
use crate::scene2d_canvas_pipeline::canvas_scene2d_render_preset;
use crate::types::{CanvasRenderState, CanvasRenderStateOptions, CanvasView};

/// Creates a canvas of `width` x `height` logical units at `pixel_ratio` (1 when `None`), the render
/// state that draws into it and its screen target (TS `createCanvasView`). `options` configures the
/// state, the complete standard 2D preset when `None`; its canvas host and pixel ratio are taken
/// from the arguments. A host that lends no surface is a programmer error and throws.
pub fn create_canvas_view(
    canvas_host: &HostCanvasCapability,
    width: f64,
    height: f64,
    pixel_ratio: Option<f64>,
    options: Option<CanvasRenderStateOptions>,
) -> CanvasView {
    let pixel_ratio = pixel_ratio.unwrap_or(1.0);
    let surface = match (canvas_host.create_surface)(
        (width * pixel_ratio).ceil(),
        (height * pixel_ratio).ceil(),
    ) {
        Some(surface) => surface,
        None => throw_type_error("createCanvasView: the canvas host lent no surface"),
    };
    let mut options = options.unwrap_or_else(canvas_scene2d_render_preset);
    options.canvas_host = Some(canvas_host.clone());
    options.pixel_ratio = Some(pixel_ratio);
    return CanvasView {
        runtime: EntityRuntimeSlot::default(),
        height,
        pixel_ratio,
        render_transform: create_matrix(pixel_ratio, 0.0, 0.0, pixel_ratio, 0.0, 0.0),
        screen: create_canvas_screen_render_target(&surface),
        state: create_canvas_render_state(Some(&options)),
        surface,
        width,
    };
}

/// Destroys the view's render state and frees its canvas through `canvas_host`, the host that
/// created it (TS `destroyCanvasView`). The view must not be used afterwards.
// flight-lint: allow(conform-params) D17 the native state's proxies are caller-owned, so destroying the state takes them
pub fn destroy_canvas_view(
    view: &mut CanvasView,
    proxies: &mut RenderProxies2D<CanvasRenderState>,
    canvas_host: &HostCanvasCapability,
) {
    destroy_canvas_render_state(&mut view.state, proxies);
    dispose_canvas_screen_render_target(&mut view.screen.write().unwrap());
    (canvas_host.destroy_surface)(&view.surface);
}

/// Restates the view's logical size and pixel ratio (TS `resizeCanvasView`): resizes the backing
/// store through `surface_resize` when its rounded-up pixel size changes, and updates the screen
/// target, the state's pixel ratio and `render_transform`. Nothing calls it on its own.
pub fn resize_canvas_view(
    view: &mut CanvasView,
    surface_resize: &HostSurfaceResizeCapability,
    width: f64,
    height: f64,
    pixel_ratio: f64,
) {
    let backing_width = (width * pixel_ratio).ceil() as u32;
    let backing_height = (height * pixel_ratio).ceil() as u32;
    let changed = {
        let screen = view.screen.read().unwrap();
        screen.width != backing_width || screen.height != backing_height
    };
    if changed {
        let surface: SurfaceRef = view.surface.clone();
        resize_surface(
            surface_resize,
            &surface,
            backing_width as f32,
            backing_height as f32,
        );
        let mut screen = view.screen.write().unwrap();
        screen.width = backing_width;
        screen.height = backing_height;
    }
    view.height = height;
    view.pixel_ratio = pixel_ratio;
    view.render_transform.a = pixel_ratio;
    view.render_transform.d = pixel_ratio;
    view.state.render.pixel_ratio = pixel_ratio;
    view.width = width;
}
