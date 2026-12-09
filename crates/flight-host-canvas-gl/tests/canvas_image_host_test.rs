use std::sync::Arc;
use std::sync::atomic::Ordering;

use flight_bitmap::create_bitmap;
use flight_host_canvas::create_native_canvas_host;
use flight_host_canvas_gl::*;
use flight_surface::SurfaceRef;

use crate::support::{
    create_test_canvas, create_test_images, get_test_context, get_test_external_source,
    read_test_frame, throws,
};

mod create_gl_canvas_image_host {
    use super::*;

    #[test]
    fn lends_a_surfaces_current_pixels_as_a_gl_external_image() {
        let (_host, canvas) = create_test_canvas();
        let (images, _) = create_test_images();
        let owner = create_gl_canvas_image_host(&canvas, &images);
        let capability = get_gl_canvas_image_host_capability(&owner);
        let surface = (canvas.create_surface)(2.0, 1.0).unwrap();
        let erased: SurfaceRef = surface.clone();
        let image = (capability.create_image_from_surface.as_ref().unwrap())(&erased);
        assert_eq!(
            (image.read().unwrap().width, image.read().unwrap().height),
            (2, 1)
        );
        assert!(Arc::ptr_eq(
            &image.read().unwrap().source.provider,
            &images.provider
        ));

        let source = get_test_external_source(&image);
        assert_eq!(read_test_frame(source.as_ref()), Some((2, 1, vec![0; 8])));
        get_test_context(&surface).set_fill_style("#ff0000");
        get_test_context(&surface).fill_rect(1.0, 0.0, 1.0, 1.0);
        assert_eq!(
            read_test_frame(source.as_ref()),
            Some((2, 1, vec![0, 0, 0, 0, 255, 0, 0, 255]))
        );
    }

    #[test]
    fn lends_no_frame_once_its_surface_is_destroyed() {
        let (_host, canvas) = create_test_canvas();
        let (images, _) = create_test_images();
        let owner = create_gl_canvas_image_host(&canvas, &images);
        let surface = (canvas.create_surface)(2.0, 2.0).unwrap();
        let erased: SurfaceRef = surface.clone();
        let capability = get_gl_canvas_image_host_capability(&owner);
        let image = (capability.create_image_from_surface.as_ref().unwrap())(&erased);
        (canvas.destroy_surface)(&surface);
        assert_eq!(
            read_test_frame(get_test_external_source(&image).as_ref()),
            None
        );
    }

    #[test]
    fn refuses_a_surface_another_canvas_host_created() {
        let (_host, canvas) = create_test_canvas();
        let other = create_native_canvas_host(None);
        let other_canvas = flight_host_canvas::get_native_canvas_host_capability(&other);
        let (images, _) = create_test_images();
        let owner = create_gl_canvas_image_host(&canvas, &images);
        let foreign: SurfaceRef = (other_canvas.create_surface)(2.0, 2.0).unwrap();
        let create = get_gl_canvas_image_host_capability(&owner)
            .create_image_from_surface
            .clone()
            .unwrap();
        assert!(throws(|| {
            create(&foreign);
        }));
    }

    #[test]
    fn forwards_bitmap_and_url_images_to_the_capability_it_extends() {
        let (_host, canvas) = create_test_canvas();
        let (images, calls) = create_test_images();
        let owner = create_gl_canvas_image_host(&canvas, &images);
        let capability = get_gl_canvas_image_host_capability(&owner);
        let bitmap = create_bitmap(1, 1, None);
        let create = capability.create_image_from_bitmap.clone().unwrap();
        assert!(throws(|| {
            create(&bitmap);
        }));
        drop((capability.load_image_from_url)(
            "https://example.invalid/a.png".into(),
            None,
            None,
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        let (mut without_bitmaps, _) = create_test_images();
        without_bitmaps.create_image_from_bitmap = None;
        let bare = create_gl_canvas_image_host(&canvas, &without_bitmaps);
        assert!(
            get_gl_canvas_image_host_capability(&bare)
                .create_image_from_bitmap
                .is_none()
        );
    }
}

mod destroy_gl_canvas_image_host {
    use super::*;

    #[test]
    fn fails_every_callback_closed_and_keeps_issued_images_live() {
        let (_host, canvas) = create_test_canvas();
        let (images, calls) = create_test_images();
        let owner = create_gl_canvas_image_host(&canvas, &images);
        let capability = get_gl_canvas_image_host_capability(&owner).clone();
        let surface = (canvas.create_surface)(2.0, 1.0).unwrap();
        let erased: SurfaceRef = surface.clone();
        let image = (capability.create_image_from_surface.as_ref().unwrap())(&erased);
        destroy_gl_canvas_image_host(&owner);
        let create = capability.create_image_from_surface.clone().unwrap();
        assert!(throws(|| {
            create(&erased);
        }));
        let load = capability.load_image_from_url.clone();
        assert!(throws(|| {
            drop(load("https://example.invalid/a.png".into(), None, None));
        }));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(read_test_frame(get_test_external_source(&image).as_ref()).is_some());
    }
}

mod get_gl_canvas_image_host_capability {
    use super::*;

    #[test]
    fn carries_the_provider_of_the_capability_it_extends() {
        let (_host, canvas) = create_test_canvas();
        let (images, _) = create_test_images();
        let owner = create_gl_canvas_image_host(&canvas, &images);
        let capability = get_gl_canvas_image_host_capability(&owner);
        assert!(Arc::ptr_eq(&capability.provider, &images.provider));
        assert!(capability.create_image_from_surface.is_some());
    }
}

mod is_gl_canvas_image_host_destroyed {
    use super::*;

    #[test]
    fn reports_destruction() {
        let (_host, canvas) = create_test_canvas();
        let (images, _) = create_test_images();
        let owner = create_gl_canvas_image_host(&canvas, &images);
        assert!(!is_gl_canvas_image_host_destroyed(&owner));
        destroy_gl_canvas_image_host(&owner);
        assert!(is_gl_canvas_image_host_destroyed(&owner));
    }
}
