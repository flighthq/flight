//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64) backend-neutral views borrow render resources; view extents and pixel ratio use the CPU spatial precision of Viewport

use flight_node::Viewport;

use crate::{RenderState, RenderTargetDescriptor, RenderTargetSize};

/// Reads the current device-pixel extent of a target used by a render view.
pub trait RenderViewTarget {
    fn get_render_view_target_size(&self) -> RenderTargetSize;
}

/// A window-independent view of caller-owned render resources.
pub struct RenderView<'a, State: RenderState, Target: RenderViewTarget> {
    pub render_state: &'a mut State,
    pub render_target: &'a mut Target,
    pub viewport: &'a mut Viewport,
}

/// Borrows the state, target, and viewport for use together without changing them.
pub fn create_render_view<'a, State: RenderState, Target: RenderViewTarget>(
    render_state: &'a mut State,
    render_target: &'a mut Target,
    viewport: &'a mut Viewport,
) -> RenderView<'a, State, Target> {
    return RenderView {
        render_state,
        render_target,
        viewport,
    };
}

/// Resizes the target only when its extent changes, then synchronizes the view and state.
/// On a backend error, the viewport and state pixel ratio are left at their previous values.
pub fn resize_render_view<State: RenderState, Target: RenderViewTarget, Error>(
    view: &mut RenderView<'_, State, Target>,
    logical_width: f64,
    logical_height: f64,
    device_pixel_ratio: f64,
    resize: impl FnOnce(&mut State, &mut Target, f64, f64) -> Result<(), Error>,
) -> Result<(), Error> {
    let width = render_view_device_extent(logical_width, device_pixel_ratio);
    let height = render_view_device_extent(logical_height, device_pixel_ratio);
    let size = view.render_target.get_render_view_target_size();
    if size.width != width || size.height != height {
        resize(view.render_state, view.render_target, width, height)?;
    }
    view.viewport.device_pixel_ratio = device_pixel_ratio;
    view.viewport.height = height;
    view.viewport.width = width;
    view.viewport.x = 0.0;
    view.viewport.y = 0.0;
    view.render_state.render_state_mut().pixel_ratio = device_pixel_ratio;
    return Ok(());
}

fn render_view_device_extent(logical_extent: f64, device_pixel_ratio: f64) -> f64 {
    let extent = (logical_extent * device_pixel_ratio).round();
    return if extent < 0.0 { 0.0 } else { extent };
}

impl RenderViewTarget for RenderTargetDescriptor {
    fn get_render_view_target_size(&self) -> RenderTargetSize {
        return RenderTargetSize {
            width: self.width,
            height: self.height,
        };
    }
}

impl RenderViewTarget for RenderTargetSize {
    fn get_render_view_target_size(&self) -> RenderTargetSize {
        return *self;
    }
}
