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

/// A 2D texture over an image resource holding `pixels` (straight RGBA rows of `width`x`height`)
/// as a native canvas image the test canvas can draw.
pub fn create_test_image_texture(
    canvas: &TestCanvas,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Ref<flight_texture::Texture> {
    let source =
        flight_host_canvas::create_native_canvas_image_source(&canvas.host, width, height, pixels)
            .unwrap();
    let image = create_test_image_resource(source, width, height);
    let mut texture = flight_texture::create_texture_2d();
    let image: flight_texture::TextureSourceRef = image;
    texture.source = Some(image);
    return Arc::new(std::sync::RwLock::new(flight_texture::Texture::Texture2D(
        texture,
    )));
}

/// An image capability that makes native canvas images from bitmaps, counting how many it makes.
pub fn create_test_bitmap_image_capability(
    canvas: &TestCanvas,
    made: Arc<std::sync::atomic::AtomicUsize>,
) -> flight_image::HostImageCapability {
    let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
    let provider = host.provider.clone();
    let native = flight_host_canvas::create_native_canvas_host(None);
    return flight_image::HostImageCapability {
        create_image_from_bitmap: Some(Arc::new(move |bitmap: &flight_bitmap::Bitmap| {
            made.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let source = flight_host_canvas::create_native_canvas_image_source(
                &native,
                bitmap.width,
                bitmap.height,
                &bitmap.data,
            )
            .unwrap();
            return create_test_image_resource(source, bitmap.width, bitmap.height);
        })),
        create_image_from_surface: None,
        load_image_from_url: Arc::new(|_url, _cross_origin, _signal| {
            return Box::pin(async { panic!("the test capability loads no URLs") });
        }),
        provider,
    };
}

// An image resource over `source`, measured as `width`x`height`.
fn create_test_image_resource(
    source: Arc<flight_host::HostImageSource>,
    width: u32,
    height: u32,
) -> Ref<flight_image::ImageResource> {
    let mut state = flight_image::create_image_resolver_state();
    flight_image::contract::register_host_image_dimension_resolver(
        &mut state,
        Arc::new(move |_source, out| {
            out.width = width;
            out.height = height;
            return true;
        }),
    );
    return flight_image::create_image_resource(source, &state);
}

/// A canvas render state sharing the test canvas's resolver set and host.
pub fn create_test_canvas_render_state(canvas: &TestCanvas) -> CanvasRenderState {
    let options = CanvasRenderStateOptions {
        canvas_host: Some(get_native_canvas_host_capability(&canvas.host).clone()),
        canvas_texture_resolvers: Some(canvas.resolvers.clone()),
        ..test_default()
    };
    return create_canvas_render_state(Some(&options));
}

/// Fills the whole test canvas with `color` through the state's current context.
pub fn fill_test_canvas(state: &CanvasRenderState, color: &str) {
    let context = &state.context.as_ref().unwrap().handle;
    context.set_fill_style(color);
    context.fill_rect(0.0, 0.0, 1.0e4, 1.0e4);
}

/// A `T` at its defaults, for option records filled field by field.
pub fn test_default<T: Default>() -> T {
    return T::default();
}

/// The message of the Flight error `run` throws, or `None` when it returns.
pub fn get_test_thrown_message<R>(run: impl FnOnce() -> R) -> Option<String> {
    let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).err()?;
    let error = payload.downcast_ref::<flight_entity::FlightError>()?;
    return Some(error.message.clone());
}

/// A `width`x`height` render texture.
pub fn create_test_render_texture(width: u32, height: u32) -> flight_render::RenderTexture {
    let options = flight_render::CreateRenderTextureOptions {
        height,
        width,
        ..test_default()
    };
    return flight_render::create_render_texture(&options);
}

/// A render target descriptor of `width`x`height` with nothing else requested.
pub fn create_test_render_target_descriptor(
    width: f64,
    height: f64,
) -> flight_render::RenderTargetDescriptor {
    return flight_render::RenderTargetDescriptor {
        color_attachments: None,
        color_formats: None,
        color_space: None,
        depth: None,
        format: None,
        height,
        sample_count: None,
        width,
    };
}

/// A canvas render state over the test canvas with the shape commands, the image texture resolver
/// and the shape, sprite and display object renderers registered.
pub fn create_test_scene_render_state(canvas: &TestCanvas) -> CanvasRenderState {
    let mut state = create_test_canvas_render_state(canvas);
    register_canvas_shape_commands(&mut state, &create_canvas_shape_commands());
    register_canvas_image_texture_resolver(&canvas.resolvers);
    let renderers: [(
        &str,
        &'static flight_render::NodeRenderer<CanvasRenderState>,
    ); 7] = [
        (
            flight_scene2d::DISPLAY_OBJECT_KIND,
            &CANVAS_SCENE2D_RENDERER,
        ),
        (flight_shape::contract::SHAPE_KIND, &CANVAS_SHAPE_RENDERER),
        (flight_scene2d::SPRITE_KIND, &CANVAS_SPRITE_RENDERER),
        (
            flight_quadbatch::QUAD_BATCH_KIND,
            &CANVAS_QUAD_BATCH_RENDERER,
        ),
        (flight_tilemap::TILEMAP_KIND, &CANVAS_TILEMAP_RENDERER),
        (
            flight_shape::contract::SCALE9_SHAPE_KIND,
            &CANVAS_SCALE9_SHAPE_RENDERER,
        ),
        (
            flight_scene2d::SCALE9_SPRITE_KIND,
            &CANVAS_SCALE9_SPRITE_RENDERER,
        ),
    ];
    for (kind, renderer) in renderers {
        flight_render::register_node_renderer(&mut state, kind.to_string(), renderer);
    }
    flight_render::register_node_renderer(
        &mut state,
        flight_text::TEXT_LABEL_KIND.to_string(),
        &CANVAS_TEXT_LABEL_RENDERER,
    );
    return state;
}

/// Prepares `root` and draws it into the whole test canvas, cleared to transparent.
pub fn render_test_scene(
    canvas: &TestCanvas,
    state: &mut CanvasRenderState,
    root: &flight_node::NodeRef,
    render_transform: Option<&flight_geometry::Matrix>,
) {
    let mut proxies: flight_render::RenderProxies2D<CanvasRenderState> = test_default();
    flight_render::prepare_scene_2d_render(state, &mut proxies, root);
    let target = create_canvas_screen_render_target(&canvas.surface);
    let clear = flight_render::RenderTargetClear {
        color: Some([0.0, 0.0, 0.0, 0.0]),
        colors: None,
        depth: None,
        stencil: None,
    };
    let pass = begin_canvas_render_pass(state, &target, Some(&clear));
    render_canvas_scene2d(state, &mut proxies, &pass, root, render_transform);
    end_canvas_render_pass(state, pass);
}

/// A shape node filling `width`x`height` at its origin with the packed RGBA `color`.
pub fn create_test_filled_shape(color: u32, width: f64, height: f64) -> Ref<Shape> {
    let shape = create_shape();
    flight_shape::append_shape_begin_fill(&shape, color, None);
    flight_shape::append_shape_rectangle(&shape, 0.0, 0.0, width, height);
    return shape;
}

/// The proxies `root` prepares, with a pass open over the test canvas for drawing one directly.
pub fn begin_test_proxy_pass(
    canvas: &TestCanvas,
    state: &mut CanvasRenderState,
    root: &flight_node::NodeRef,
) -> (
    flight_render::RenderProxies2D<CanvasRenderState>,
    CanvasRenderPass,
) {
    let mut proxies: flight_render::RenderProxies2D<CanvasRenderState> = test_default();
    flight_render::prepare_scene_2d_render(state, &mut proxies, root);
    let target = create_canvas_screen_render_target(&canvas.surface);
    let pass = begin_canvas_render_pass(state, &target, None);
    return (proxies, pass);
}

/// A 2x1 atlas over a red|blue image magnified nearest: region 0 is the red pixel, 1 the blue one
/// and 2 is empty.
pub fn create_test_atlas(canvas: &TestCanvas) -> Ref<flight_textureatlas::TextureAtlas> {
    use flight_texture::TextureUvTransform;
    let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
    let source =
        flight_host_canvas::create_native_canvas_image_source(&canvas.host, 2, 1, &pixels).unwrap();
    let image: flight_texture::TextureSourceRef = create_test_image_resource(source, 2, 1);
    let mut texture = flight_texture::create_texture_2d();
    texture.source = Some(image);
    texture.texture_fields_mut().sampler.mag_filter = flight_texture::TextureFilter::Nearest;
    let atlas = flight_textureatlas::create_texture_atlas();
    {
        let mut atlas = atlas.write().unwrap();
        atlas.texture = Some(Arc::new(std::sync::RwLock::new(texture)));
        flight_textureatlas::add_texture_atlas_region(
            &mut atlas, 0.0, 0.0, 1.0, 1.0, None, None, None,
        );
        flight_textureatlas::add_texture_atlas_region(
            &mut atlas, 1.0, 0.0, 1.0, 1.0, None, None, None,
        );
        flight_textureatlas::add_texture_atlas_region(
            &mut atlas, 0.0, 0.0, 0.0, 1.0, None, None, None,
        );
    }
    return atlas;
}

/// A material renderer whose draw state erases what the draw covers.
pub fn create_test_erasing_material_renderer() -> CanvasQuadMaterialRenderer {
    return CanvasQuadMaterialRenderer {
        get_state: |_material| CanvasMaterialState {
            composite: Some("destination-out".to_string()),
            filter: None,
        },
    };
}

/// A native canvas with a generated font whose glyph A is a square.
pub fn create_test_text_canvas(width: f64, height: f64) -> TestCanvas {
    use flight_font_formats::{
        SyntheticFontOptions, create_synthetic_font, empty_synthetic_glyph, square_synthetic_glyph,
    };
    use flight_host_text::{
        create_text_host, get_text_host_glyph_capabilities, load_font_bytes_with_text_host,
    };

    let text_host = create_text_host(None);
    let font = create_synthetic_font(Some(&SyntheticFontOptions {
        advances: Some(vec![500.0, 600.0, 250.0]),
        codepoints: Some(vec![(32.0, 2.0), (65.0, 1.0)]),
        glyphs: Some(vec![
            empty_synthetic_glyph(),
            square_synthetic_glyph(700.0),
            empty_synthetic_glyph(),
        ]),
        units_per_em: Some(1_000.0),
        ..Default::default()
    }));
    assert!(load_font_bytes_with_text_host(&text_host, "square", &font, None).is_some());
    let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text_host)));
    let capability = get_native_canvas_host_capability(&host).clone();
    let surface = (capability.create_surface)(width, height).unwrap();
    let resolvers = create_canvas_texture_resolvers(capability);
    return TestCanvas {
        host,
        resolvers,
        surface,
    };
}
