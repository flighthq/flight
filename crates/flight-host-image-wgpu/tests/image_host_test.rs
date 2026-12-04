use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use flight_bitmap::{create_bitmap, set_bitmap_pixel};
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
fn retained_callbacks_fail_after_destroy_but_completed_sources_survive() {
    let mut host = create_wgpu_image_host();
    let create = get_wgpu_image_host_capability(&host)
        .create_image_from_bitmap
        .as_ref()
        .unwrap()
        .clone();
    let image = create(&create_bitmap(1, 1, Some(0x123456ff)));
    destroy_wgpu_image_host(&mut host);
    assert!(is_wgpu_image_host_destroyed(&host));
    assert!(!is_image_resource_empty(&image));
    assert!(catch_unwind(AssertUnwindSafe(|| create(&create_bitmap(1, 1, None)))).is_err());
}
