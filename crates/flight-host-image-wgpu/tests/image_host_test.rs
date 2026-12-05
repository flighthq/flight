use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use flight_bitmap::{
    BitmapReadbackBlockReason, BitmapReadbackMode, create_bitmap,
    create_bitmap_from_image_source, explain_bitmap_readback, get_bitmap_pixel, set_bitmap_pixel,
};
use flight_host_image_wgpu::*;
use flight_image::is_image_resource_empty;

#[test]
fn bitmap_materialization_uses_the_hosts_provider_and_resolver() {
    let host = create_wgpu_image_host();
    let capability = get_wgpu_image_host_capability(&host);
    let mut bitmap = create_bitmap(2, 1, Some(0));
    set_bitmap_pixel(&mut bitmap, 0, 0, 0xff0000ff);
    set_bitmap_pixel(&mut bitmap, 1, 0, 0x00ff00ff);
    let image = (capability.create_image_from_bitmap.as_ref().unwrap())(&bitmap);
    let image = image.read().unwrap();
    assert_eq!((image.width, image.height), (2, 1));
    assert!(Arc::ptr_eq(
        &image.source.provider,
        get_wgpu_image_host_provider(&host)
    ));
}

#[test]
fn completed_sources_read_back_exact_pixels_and_nearest_scaled_pixels() {
    let host = create_wgpu_image_host();
    let capability = get_wgpu_image_host_capability(&host);
    let readback = get_wgpu_image_host_bitmap_readback_capability(&host);
    let mut bitmap = create_bitmap(2, 1, Some(0));
    set_bitmap_pixel(&mut bitmap, 0, 0, 0x12345678);
    set_bitmap_pixel(&mut bitmap, 1, 0, 0x90abcdef);
    let resource = (capability.create_image_from_bitmap.as_ref().unwrap())(&bitmap);
    let source = get_wgpu_image_host_source(&host, &resource).expect("registered source");

    let probe = (readback.read_bitmap)(&source, 2, 1, BitmapReadbackMode::Probe);
    assert!(probe.bitmap.is_none());
    let explanation = explain_bitmap_readback(readback, &source, 2, 1);
    assert!(explanation.readable);
    assert_eq!(explanation.reason, BitmapReadbackBlockReason::Ok);
    let exact = create_bitmap_from_image_source(readback, &source, 2, 1).expect("exact readback");
    assert_eq!(get_bitmap_pixel(&exact, 0, 0), 0x12345678);
    assert_eq!(get_bitmap_pixel(&exact, 1, 0), 0x90abcdef);
    let scaled = create_bitmap_from_image_source(readback, &source, 4, 2).expect("scaled readback");
    assert_eq!(get_bitmap_pixel(&scaled, 0, 0), 0x12345678);
    assert_eq!(get_bitmap_pixel(&scaled, 1, 1), 0x12345678);
    assert_eq!(get_bitmap_pixel(&scaled, 2, 0), 0x90abcdef);
    assert_eq!(get_bitmap_pixel(&scaled, 3, 1), 0x90abcdef);
}

#[test]
fn readback_refuses_a_foreign_hosts_source() {
    let first = create_wgpu_image_host();
    let second = create_wgpu_image_host();
    let resource = (get_wgpu_image_host_capability(&first)
        .create_image_from_bitmap
        .as_ref()
        .unwrap())(&create_bitmap(1, 1, Some(0x12345678)));
    let source = get_wgpu_image_host_source(&first, &resource).expect("first source");
    assert!(get_wgpu_image_host_source(&second, &resource).is_none());
    assert!(
        create_bitmap_from_image_source(
            get_wgpu_image_host_bitmap_readback_capability(&second),
            &source,
            1,
            1,
        )
        .is_none()
    );
    assert_eq!(
        explain_bitmap_readback(
            get_wgpu_image_host_bitmap_readback_capability(&second),
            &source,
            1,
            1,
        )
        .reason,
        BitmapReadbackBlockReason::NoCanvas
    );
}

#[test]
fn retained_callbacks_fail_after_destroy_but_completed_sources_survive() {
    let mut host = create_wgpu_image_host();
    let create = get_wgpu_image_host_capability(&host)
        .create_image_from_bitmap
        .as_ref()
        .unwrap()
        .clone();
    let image = create(&create_bitmap(1, 1, Some(0x123456ff)));
    let readback = get_wgpu_image_host_bitmap_readback_capability(&host).clone();
    let source = get_wgpu_image_host_source(&host, &image).expect("completed source");
    destroy_wgpu_image_host(&mut host);
    assert!(is_wgpu_image_host_destroyed(&host));
    assert!(!is_image_resource_empty(&image));
    assert!(catch_unwind(AssertUnwindSafe(|| create(&create_bitmap(1, 1, None)))).is_err());
    assert!(
        catch_unwind(AssertUnwindSafe(|| {
            create_bitmap_from_image_source(&readback, &source, 1, 1)
        }))
        .is_err()
    );
}
