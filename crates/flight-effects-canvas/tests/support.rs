#![allow(dead_code)]

use std::sync::{Arc, PoisonError, RwLock};

use flight_effects::Effect;
use flight_entity::Ref;
use flight_host_canvas::{
    NativeCanvasHost, create_native_canvas_host, get_native_canvas_host_capability,
};
use flight_scene2d_canvas::{
    CanvasRenderState, CanvasRenderStateOptions, CanvasRenderTarget, CanvasRenderTargetPool,
    create_canvas_render_state, create_canvas_texture_render_target,
};
use flight_surface::HostCanvasCapability;

use flight_effects_canvas::create_canvas_texture_render_target_pool;

/// A native canvas host and a render state over it.
pub struct TestCanvas {
    pub capability: HostCanvasCapability,
    pub host: NativeCanvasHost,
    pub state: CanvasRenderState,
}

pub fn create_test_canvas() -> TestCanvas {
    let host = create_native_canvas_host(None);
    let capability = get_native_canvas_host_capability(&host).clone();
    let state = create_canvas_render_state(Some(&CanvasRenderStateOptions {
        canvas_host: Some(capability.clone()),
        ..CanvasRenderStateOptions::default()
    }));
    return TestCanvas {
        capability,
        host,
        state,
    };
}

pub fn create_test_pool(canvas: &TestCanvas) -> CanvasRenderTargetPool {
    return create_canvas_texture_render_target_pool(&canvas.capability);
}

/// An offscreen target of `width` x `height`, cleared to transparent.
pub fn create_test_target(canvas: &TestCanvas, width: u32, height: u32) -> Ref<CanvasRenderTarget> {
    return create_canvas_texture_render_target(
        &canvas.capability,
        f64::from(width),
        f64::from(height),
    );
}

/// An offscreen target holding `pixels`, straight RGBA rows of `width` x `height`.
pub fn create_test_target_with_pixels(
    canvas: &TestCanvas,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Ref<CanvasRenderTarget> {
    let target = create_test_target(canvas, width, height);
    target
        .read()
        .unwrap()
        .context
        .handle
        .put_image_data(pixels, width, height, 0, 0);
    return target;
}

/// An offscreen target filled with one straight RGBA color.
pub fn create_test_target_filled(
    canvas: &TestCanvas,
    width: u32,
    height: u32,
    rgba: [u8; 4],
) -> Ref<CanvasRenderTarget> {
    let pixels: Vec<u8> = (0..width * height).flat_map(|_| rgba).collect();
    return create_test_target_with_pixels(canvas, width, height, &pixels);
}

/// An offscreen target with a `rgba` rectangle at (`x`, `y`, `w`, `h`) over transparency.
pub fn create_test_target_with_rect(
    canvas: &TestCanvas,
    width: u32,
    height: u32,
    rect: (u32, u32, u32, u32),
    rgba: [u8; 4],
) -> Ref<CanvasRenderTarget> {
    let mut pixels = vec![0_u8; (width * height * 4) as usize];
    let (x0, y0, w, h) = rect;
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let at = ((y * width + x) * 4) as usize;
            pixels[at..at + 4].copy_from_slice(&rgba);
        }
    }
    return create_test_target_with_pixels(canvas, width, height, &pixels);
}

/// Every pixel of `target`, straight RGBA rows.
pub fn read_test_pixels(target: &Ref<CanvasRenderTarget>) -> Vec<u8> {
    let guard = target.read().unwrap();
    let mut out = Vec::new();
    assert!(
        guard
            .context
            .handle
            .get_image_data(&mut out, 0, 0, guard.width, guard.height)
    );
    return out;
}

pub fn read_test_pixel(target: &Ref<CanvasRenderTarget>, x: u32, y: u32) -> [u8; 4] {
    let width = target.read().unwrap().width;
    let pixels = read_test_pixels(target);
    let at = ((y * width + x) * 4) as usize;
    return [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]];
}

pub fn read_test_effect<T: Effect + Clone>(effect: &Arc<RwLock<T>>) -> T {
    return effect
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
}

pub fn assert_test_channel_near(actual: [u8; 4], expected: [u8; 4], tolerance: u8) {
    for channel in 0..4 {
        let difference = actual[channel].abs_diff(expected[channel]);
        assert!(
            difference <= tolerance,
            "pixel {actual:?} differs from {expected:?} by more than {tolerance}"
        );
    }
}

/// The message of the Flight error `run` throws, or `None` when it returns or panics otherwise.
pub fn get_test_thrown_message(run: impl FnOnce()) -> Option<String> {
    let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).err()?;
    let error = payload.downcast_ref::<flight_entity::FlightError>()?;
    return Some(error.message.clone());
}
