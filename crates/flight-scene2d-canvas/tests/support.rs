use std::sync::Arc;

use flight_entity::Ref;
use flight_host::Canvas2DContext;
use flight_host_canvas::{
    NativeCanvasHost, create_native_canvas_host, get_native_canvas_host_capability,
    read_native_canvas_surface_pixels,
};
use flight_render::{BaseRenderState, create_render_state};
use flight_scene2d_canvas::*;
use flight_shape::{Shape, create_shape};
use flight_surface::{CanvasSurface, SurfaceRef};

/// A native canvas surface to draw into, with the host that reads it back.
pub struct TestCanvas {
    pub host: NativeCanvasHost,
    pub resolvers: Arc<CanvasTextureResolvers>,
    pub surface: Ref<CanvasSurface>,
}

pub fn create_test_canvas(width: f64, height: f64) -> TestCanvas {
    let host = create_native_canvas_host(None);
    let capability = get_native_canvas_host_capability(&host).clone();
    let surface = (capability.create_surface)(width, height).unwrap();
    let resolvers = create_canvas_texture_resolvers(capability);
    return TestCanvas {
        host,
        resolvers,
        surface,
    };
}

/// A render state with the vector shape commands registered.
pub fn create_test_render_state() -> BaseRenderState {
    let mut state = create_render_state();
    register_canvas_shape_commands(&mut state, &create_canvas_shape_commands());
    return state;
}

pub fn get_test_context(canvas: &TestCanvas) -> Arc<dyn Canvas2DContext> {
    return canvas.surface.read().unwrap().context.handle.clone();
}

pub fn get_test_pixel(canvas: &TestCanvas, x: u32, y: u32) -> [u8; 4] {
    let erased: SurfaceRef = canvas.surface.clone();
    let mut pixels = Vec::new();
    let (width, _) = read_native_canvas_surface_pixels(&mut pixels, &canvas.host, &erased).unwrap();
    let at = ((y * width + x) * 4) as usize;
    return [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]];
}

/// Replays a shape's commands into the test canvas.
pub fn render_test_shape(canvas: &TestCanvas, state: &mut BaseRenderState, shape: &Ref<Shape>) {
    let commands = shape.read().unwrap().data.commands.clone();
    let context = get_test_context(canvas);
    render_canvas_shape_commands(&*context, state, &commands, &canvas.resolvers);
}

pub fn create_test_shape() -> Ref<Shape> {
    return create_shape();
}
