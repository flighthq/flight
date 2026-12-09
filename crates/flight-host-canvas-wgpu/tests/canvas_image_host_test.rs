use std::sync::Arc;
use std::sync::atomic::Ordering;

use flight_bitmap::create_bitmap;
use flight_host_canvas::create_native_canvas_host;
use flight_host_canvas_wgpu::*;
use flight_render_wgpu::WgpuExternalCopyError;
use flight_surface::SurfaceRef;

use crate::support::{
    create_test_canvas, create_test_images, create_test_queue, create_test_texture,
    get_test_context, get_test_external_source, throws,
};

mod create_wgpu_canvas_image_host {
    use super::*;

    #[test]
    fn lends_a_live_surface_as_a_wgpu_external_image() {
        let (_host, canvas) = create_test_canvas();
        let (images, _) = create_test_images();
        let owner = create_wgpu_canvas_image_host(&canvas, &images);
        let capability = get_wgpu_canvas_image_host_capability(&owner);
        let surface = (canvas.create_surface)(3.0, 2.0).unwrap();
        let erased: SurfaceRef = surface.clone();
        let image = (capability.create_image_from_surface.as_ref().unwrap())(&erased);
        assert_eq!(
            (image.read().unwrap().width, image.read().unwrap().height),
            (3, 2)
        );
        assert!(Arc::ptr_eq(
            &image.read().unwrap().source.provider,
            &images.provider
        ));

        let source = get_test_external_source(&image);
        assert_eq!((source.width(), source.height()), (3, 2));
        assert!(source.is_ready(3, 2));
        assert!(!source.is_ready(4, 2));
        get_test_context(&surface).set_fill_style("#ff0000");
        get_test_context(&surface).fill_rect(0.0, 0.0, 3.0, 2.0);
        let (device, queue) = create_test_queue();
        let texture = create_test_texture(&device, 3, 2);
        let origin = wgpu::Origin3d::ZERO;
        assert_eq!(
            source.copy_to_texture(&queue, &texture, origin, true, 3, 2),
            Ok(())
        );
        assert_eq!(
            source.copy_to_texture(&queue, &texture, origin, false, 2, 2),
            Err(WgpuExternalCopyError::NotReady)
        );
    }

    #[test]
    fn is_not_ready_once_its_surface_is_destroyed() {
        let (_host, canvas) = create_test_canvas();
        let (images, _) = create_test_images();
        let owner = create_wgpu_canvas_image_host(&canvas, &images);
        let surface = (canvas.create_surface)(2.0, 2.0).unwrap();
        let erased: SurfaceRef = surface.clone();
        let capability = get_wgpu_canvas_image_host_capability(&owner);
        let image = (capability.create_image_from_surface.as_ref().unwrap())(&erased);
        let source = get_test_external_source(&image);
        (canvas.destroy_surface)(&surface);
        assert!(!source.is_ready(2, 2));
        assert_eq!((source.width(), source.height()), (0, 0));
        let (device, queue) = create_test_queue();
        let texture = create_test_texture(&device, 2, 2);
        assert_eq!(
            source.copy_to_texture(&queue, &texture, wgpu::Origin3d::ZERO, false, 2, 2),
            Err(WgpuExternalCopyError::NotReady)
        );
    }

    #[test]
    fn refuses_a_surface_another_canvas_host_created() {
        let (_host, canvas) = create_test_canvas();
        let other = create_native_canvas_host(None);
        let other_canvas = flight_host_canvas::get_native_canvas_host_capability(&other);
        let (images, _) = create_test_images();
        let owner = create_wgpu_canvas_image_host(&canvas, &images);
        let foreign: SurfaceRef = (other_canvas.create_surface)(2.0, 2.0).unwrap();
        let capability = get_wgpu_canvas_image_host_capability(&owner);
        let create = capability.create_image_from_surface.clone().unwrap();
        assert!(throws(|| {
            create(&foreign);
        }));
    }

    #[test]
    fn forwards_bitmap_and_url_images_to_the_capability_it_extends() {
        let (_host, canvas) = create_test_canvas();
        let (images, calls) = create_test_images();
        let owner = create_wgpu_canvas_image_host(&canvas, &images);
        let capability = get_wgpu_canvas_image_host_capability(&owner);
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
        let bare = create_wgpu_canvas_image_host(&canvas, &without_bitmaps);
        assert!(
            get_wgpu_canvas_image_host_capability(&bare)
                .create_image_from_bitmap
                .is_none()
        );
    }
}

mod destroy_wgpu_canvas_image_host {
    use super::*;

    #[test]
    fn fails_every_callback_closed_and_keeps_issued_images_live() {
        let (_host, canvas) = create_test_canvas();
        let (images, calls) = create_test_images();
        let owner = create_wgpu_canvas_image_host(&canvas, &images);
        let capability = get_wgpu_canvas_image_host_capability(&owner).clone();
        let surface = (canvas.create_surface)(2.0, 1.0).unwrap();
        let erased: SurfaceRef = surface.clone();
        let image = (capability.create_image_from_surface.as_ref().unwrap())(&erased);
        destroy_wgpu_canvas_image_host(&owner);
        let create = capability.create_image_from_surface.clone().unwrap();
        assert!(throws(|| {
            create(&erased);
        }));
        let load = capability.load_image_from_url.clone();
        assert!(throws(|| {
            drop(load("https://example.invalid/a.png".into(), None, None));
        }));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(get_test_external_source(&image).is_ready(2, 1));
    }
}

mod get_wgpu_canvas_image_host_capability {
    use super::*;

    #[test]
    fn carries_the_provider_of_the_capability_it_extends() {
        let (_host, canvas) = create_test_canvas();
        let (images, _) = create_test_images();
        let owner = create_wgpu_canvas_image_host(&canvas, &images);
        let capability = get_wgpu_canvas_image_host_capability(&owner);
        assert!(Arc::ptr_eq(&capability.provider, &images.provider));
        assert!(capability.create_image_from_surface.is_some());
    }
}

mod is_wgpu_canvas_image_host_destroyed {
    use super::*;

    #[test]
    fn reports_destruction() {
        let (_host, canvas) = create_test_canvas();
        let (images, _) = create_test_images();
        let owner = create_wgpu_canvas_image_host(&canvas, &images);
        assert!(!is_wgpu_canvas_image_host_destroyed(&owner));
        destroy_wgpu_canvas_image_host(&owner);
        assert!(is_wgpu_canvas_image_host_destroyed(&owner));
    }
}
