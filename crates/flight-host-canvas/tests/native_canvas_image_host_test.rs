use std::sync::Arc;

use base64::Engine;
use flight_bitmap::{BitmapReadbackMode, create_bitmap, set_bitmap_pixel};
use flight_entity::Ref;
use flight_host::Canvas2DContext;
use flight_host_canvas::*;
use flight_host_image_codecs::{
    ImageCodecsHost, create_image_codecs_host, encode_image_with_image_codecs_host,
    get_image_codecs_host_decode_capabilities,
};
use flight_host_net::{NetHost, create_net_host, get_net_host_capability};
use flight_image::{HostImageDimensions, ImageResource};
use flight_image_codec::DecodedImage;
use flight_surface::{CanvasSurface, SurfaceRef};

use crate::support::*;

struct Fixture {
    canvas: NativeCanvasHost,
    _codecs: ImageCodecsHost,
    images: NativeCanvasImageHost,
    _net: NetHost,
    png: Vec<u8>,
    target: Ref<CanvasSurface>,
}

// A canvas host with a 4x2 target surface, and an image host over real net and codec hosts. The
// PNG is 2x1: a red pixel, then a blue one.
fn create_fixture() -> Fixture {
    let canvas = create_native_canvas_host(None);
    let net = create_net_host(None);
    let codecs = create_image_codecs_host(None);
    let images = create_native_canvas_image_host(
        &canvas,
        get_net_host_capability(&net).clone(),
        get_image_codecs_host_decode_capabilities(&codecs).clone(),
    );
    let decoded = DecodedImage {
        data: vec![255, 0, 0, 255, 0, 0, 255, 255].into_boxed_slice(),
        height: 1,
        width: 2,
    };
    let png = encode_image_with_image_codecs_host(&codecs, &decoded, "image/png", None)
        .unwrap()
        .to_vec();
    let capability = get_native_canvas_host_capability(&canvas);
    let target = (capability.create_surface)(4.0, 2.0).unwrap();
    return Fixture {
        canvas,
        _codecs: codecs,
        images,
        _net: net,
        png,
        target,
    };
}

fn draw_and_read(fixture: &Fixture, image: &Ref<ImageResource>, x: u32) -> [u8; 4] {
    let context: Arc<dyn Canvas2DContext> = fixture.target.read().unwrap().context.handle.clone();
    context.clear_rect(0.0, 0.0, 4.0, 2.0);
    context.draw_image(&image.read().unwrap().source, 0.0, 0.0);
    let erased: SurfaceRef = fixture.target.clone();
    let mut pixels = Vec::new();
    read_native_canvas_surface_pixels(&mut pixels, &fixture.canvas, &erased).unwrap();
    let at = (x * 4) as usize;
    return [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]];
}

mod create_native_canvas_image_host {
    use super::*;

    #[test]
    fn draws_bitmap_images_measured_by_its_resolver() {
        let fixture = create_fixture();
        let capability = get_native_canvas_image_host_capability(&fixture.images);
        let mut bitmap = create_bitmap(2, 1, Some(0));
        set_bitmap_pixel(&mut bitmap, 1, 0, 0x00ff00ff);
        let image = (capability.create_image_from_bitmap.as_ref().unwrap())(&bitmap);
        assert_eq!(
            (image.read().unwrap().width, image.read().unwrap().height),
            (2, 1)
        );
        assert_eq!(draw_and_read(&fixture, &image, 1), [0, 255, 0, 255]);
    }

    #[test]
    fn lends_its_canvas_surfaces_live_and_refuses_foreign_ones() {
        let fixture = create_fixture();
        let capability = get_native_canvas_image_host_capability(&fixture.images);
        let canvas = get_native_canvas_host_capability(&fixture.canvas);
        let surface = (canvas.create_surface)(1.0, 1.0).unwrap();
        let erased: SurfaceRef = surface.clone();
        let image = (capability.create_image_from_surface.as_ref().unwrap())(&erased);
        surface
            .read()
            .unwrap()
            .context
            .handle
            .set_fill_style("#0000ff");
        surface
            .read()
            .unwrap()
            .context
            .handle
            .fill_rect(0.0, 0.0, 1.0, 1.0);
        assert_eq!(draw_and_read(&fixture, &image, 0), [0, 0, 255, 255]);
        let other = create_native_canvas_host(None);
        let foreign: SurfaceRef =
            (get_native_canvas_host_capability(&other).create_surface)(1.0, 1.0).unwrap();
        let create = capability.create_image_from_surface.as_ref().unwrap();
        assert!(throws(|| create(&foreign)));
    }

    #[test]
    fn loads_data_url_and_http_images() {
        let fixture = create_fixture();
        let capability = get_native_canvas_image_host_capability(&fixture.images);
        let encoded = base64::engine::general_purpose::STANDARD.encode(&fixture.png);
        let data_url = format!("data:image/png;base64,{encoded}");
        let image = block_on((capability.load_image_from_url)(data_url, None, None));
        assert_eq!(draw_and_read(&fixture, &image, 0), [255, 0, 0, 255]);
        let url = serve_once(fixture.png.clone(), "image/png");
        let image = block_on((capability.load_image_from_url)(url, None, None));
        assert_eq!(
            (image.read().unwrap().width, image.read().unwrap().height),
            (2, 1)
        );
        assert_eq!(draw_and_read(&fixture, &image, 1), [0, 0, 255, 255]);
    }

    #[test]
    fn refuses_credentialed_and_unsupported_urls() {
        let fixture = create_fixture();
        let capability = get_native_canvas_image_host_capability(&fixture.images);
        let credentials = Some(flight_image::ImageCrossOrigin::UseCredentials);
        let url = "http://127.0.0.1:9/image.png".to_string();
        assert!(throws(|| (capability.load_image_from_url)(
            url,
            credentials,
            None
        )));
        let load = (capability.load_image_from_url)("ftp://x/y.png".to_string(), None, None);
        assert!(throws(|| block_on(load)));
    }
}

mod destroy_native_canvas_image_host {
    use super::*;

    #[test]
    fn fails_later_calls_and_keeps_issued_images() {
        let fixture = create_fixture();
        let capability = get_native_canvas_image_host_capability(&fixture.images).clone();
        let bitmap = create_bitmap(1, 1, Some(0xff0000ff));
        let image = (capability.create_image_from_bitmap.as_ref().unwrap())(&bitmap);
        destroy_native_canvas_image_host(&fixture.images);
        let create = capability.create_image_from_bitmap.as_ref().unwrap();
        assert!(throws(|| create(&bitmap)));
        assert_eq!(draw_and_read(&fixture, &image, 0), [255, 0, 0, 255]);
    }
}

mod get_native_canvas_image_host_bitmap_readback_capability {
    use super::*;

    #[test]
    fn reads_its_images_back_scaled_nearest_and_refuses_others() {
        let fixture = create_fixture();
        let capability = get_native_canvas_image_host_capability(&fixture.images);
        let mut bitmap = create_bitmap(2, 1, Some(0xff0000ff));
        set_bitmap_pixel(&mut bitmap, 1, 0, 0x0000ffff);
        let image = (capability.create_image_from_bitmap.as_ref().unwrap())(&bitmap);
        let source = image.read().unwrap().source.clone();
        let readback = get_native_canvas_image_host_bitmap_readback_capability(&fixture.images);
        let outcome = (readback.read_bitmap)(&source, 4, 1, BitmapReadbackMode::Bitmap);
        let read = outcome.bitmap.unwrap();
        assert_eq!(
            &read.data[..],
            &[
                255, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 0, 0, 255, 255
            ]
        );
        let probe = (readback.read_bitmap)(&source, 4, 1, BitmapReadbackMode::Probe);
        assert!(probe.bitmap.is_none());
        let other = create_native_canvas_host(None);
        let foreign = create_native_canvas_image_source(&other, 1, 1, &[0, 0, 0, 255]).unwrap();
        let refused = (readback.read_bitmap)(&foreign, 1, 1, BitmapReadbackMode::Bitmap);
        assert!(refused.bitmap.is_none());
    }
}

mod get_native_canvas_image_host_capability {
    use super::*;

    #[test]
    fn shares_the_canvas_host_provider() {
        let fixture = create_fixture();
        let capability = get_native_canvas_image_host_capability(&fixture.images);
        let canvas = get_native_canvas_host_capability(&fixture.canvas);
        assert!(Arc::ptr_eq(&capability.provider, &canvas.provider));
    }
}

mod get_native_canvas_image_host_resolver_state {
    use super::*;

    #[test]
    fn measures_only_its_own_images() {
        let fixture = create_fixture();
        let resolver = get_native_canvas_image_host_resolver_state(&fixture.images);
        let source = create_native_canvas_image_source(&fixture.canvas, 3, 2, &[0; 24]).unwrap();
        let mut out = HostImageDimensions {
            height: 0,
            width: 0,
        };
        assert!(flight_image::contract::get_host_image_source_dimensions(
            &mut out, &source, resolver
        ));
        assert_eq!((out.width, out.height), (3, 2));
        let other = create_native_canvas_host(None);
        let foreign = create_native_canvas_image_source(&other, 1, 1, &[0; 4]).unwrap();
        assert!(!flight_image::contract::get_host_image_source_dimensions(
            &mut out, &foreign, resolver
        ));
    }
}

mod is_native_canvas_image_host_destroyed {
    use super::*;

    #[test]
    fn reports_destruction() {
        let fixture = create_fixture();
        assert!(!is_native_canvas_image_host_destroyed(&fixture.images));
        destroy_native_canvas_image_host(&fixture.images);
        assert!(is_native_canvas_image_host_destroyed(&fixture.images));
    }
}
