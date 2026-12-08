//! flight-compiler: target-native

//! Offscreen surfaces a canvas render state borrows from the host canvas capability it was given.

// flight-lint: allow-file(contract-vocabulary) D17 surfaces are borrowed through the host canvas capability's callbacks
// flight-lint: allow-file(f64) D1: surface extents are the TS Number device-pixel lane HostCanvasCapability carries

use flight_entity::Ref;
use flight_surface::{CanvasSurface, HostCanvasCapability};

use crate::types::CanvasRenderState;

/// Borrows a `width`x`height` device-pixel surface from `canvas_host` (TS `acquireCanvasSurface`),
/// or `None` when the host lends none. Return it with `destroy_canvas_surface_owned` on the same
/// host.
pub fn acquire_canvas_surface(
    canvas_host: &HostCanvasCapability,
    width: f64,
    height: f64,
) -> Option<Ref<CanvasSurface>> {
    return (canvas_host.create_surface)(width, height);
}

/// Returns a surface borrowed through `acquire_canvas_surface` to `canvas_host` (TS
/// `destroyCanvasSurfaceOwned`, which recalls the host; here the caller names it).
pub fn destroy_canvas_surface_owned(
    canvas_host: &HostCanvasCapability,
    surface: &Ref<CanvasSurface>,
) {
    (canvas_host.destroy_surface)(surface);
}

/// The canvas host the state borrows offscreen surfaces from (TS `getCanvasHost`). A state with
/// none registered is a programmer error and throws.
pub fn get_canvas_host(state: &CanvasRenderState) -> &HostCanvasCapability {
    let Some(canvas_host) = &state.canvas_runtime.canvas_host else {
        flight_entity::throw_error(
            "This CanvasRenderState has no canvas host — call registerCanvasHost first",
        );
    };
    return canvas_host;
}

/// Gives the state the canvas host its render-cache targets and render textures borrow surfaces
/// from (TS `registerCanvasHost`).
pub fn register_canvas_host(state: &mut CanvasRenderState, canvas_host: HostCanvasCapability) {
    state.canvas_runtime.canvas_host = Some(canvas_host);
}
