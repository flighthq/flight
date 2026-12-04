//! flight-compiler: rust-only

use std::sync::Arc;
use std::sync::atomic::Ordering;

use flight_app::create_app_window;
use flight_render_wgpu::{
    create_wgpu_surface, create_wgpu_surface_from_native_handle, destroy_wgpu_surface,
};
use flight_surface::{
    WgpuHostAcquisitionOptions, WgpuHostAcquisitionOwnership, get_surface_handle,
};

use crate::support::{
    block_on, create_test_canvas, create_test_wgpu_host, create_test_wgpu_surface,
};

#[test]
fn creates_a_drawable_with_the_requested_extent_and_format() {
    let (host, record) = create_test_wgpu_host();
    let window = create_app_window();
    let options = WgpuHostAcquisitionOptions {
        format: Some("rgba8unorm".to_string()),
        power_preference: None,
    };
    let surface = block_on(create_wgpu_surface(
        &host,
        &window,
        320.0,
        180.0,
        Some(&options),
    ))
    .expect("host drawable and acquisition");

    {
        let guard = surface.read().unwrap();
        let acquisition = guard.acquisition.as_ref().unwrap();
        assert_eq!(acquisition.format, "rgba8unorm");
        assert_eq!(acquisition.ownership, WgpuHostAcquisitionOwnership::Flight);
        assert_eq!((acquisition.surface.width)(), 320.0);
        assert_eq!((acquisition.surface.height)(), 180.0);
    }
    assert_eq!(record.acquire_count.load(Ordering::SeqCst), 1);
    destroy_wgpu_surface(&host, &surface);
    assert_eq!(record.release_count.load(Ordering::SeqCst), 1);
}

#[test]
fn adopts_the_exact_drawable_and_releases_only_once_through_its_provider() {
    let (mut host, record) = create_test_wgpu_host();
    host.create = Arc::new(|_, _, _| panic!("adoption must use the supplied drawable"));
    let canvas = create_test_canvas(80, 60);
    let existing = create_test_wgpu_surface(&canvas);
    let handle = get_surface_handle(&*existing.read().unwrap()).unwrap();
    let surface = block_on(create_wgpu_surface_from_native_handle(&host, &handle, None)).unwrap();
    let retained = get_surface_handle(&*surface.read().unwrap()).unwrap();
    assert!(Arc::ptr_eq(&retained.handle, &handle.handle));

    let mut foreign = host.clone();
    foreign.provider = Arc::new("foreign provider");
    destroy_wgpu_surface(&foreign, &surface);
    assert_eq!(record.release_count.load(Ordering::SeqCst), 0);
    assert!(surface.read().unwrap().acquisition.is_some());

    destroy_wgpu_surface(&host, &surface);
    destroy_wgpu_surface(&host, &surface);
    assert_eq!(record.release_count.load(Ordering::SeqCst), 1);
    assert!(surface.read().unwrap().acquisition.is_none());
    assert!(get_surface_handle(&*existing.read().unwrap()).is_some());
}

#[test]
fn returns_none_for_missing_drawable_and_refused_acquisition() {
    let (mut host, record) = create_test_wgpu_host();
    let window = create_app_window();
    host.create = Arc::new(|_, _, _| None);
    assert!(block_on(create_wgpu_surface(&host, &window, 16.0, 16.0, None)).is_none());
    assert_eq!(record.acquire_count.load(Ordering::SeqCst), 0);

    let existing = create_test_wgpu_surface(&create_test_canvas(16, 16));
    let handle = get_surface_handle(&*existing.read().unwrap()).unwrap();
    record.refuse_acquire.store(true, Ordering::SeqCst);
    assert!(block_on(create_wgpu_surface_from_native_handle(&host, &handle, None)).is_none());
    assert_eq!(record.acquire_count.load(Ordering::SeqCst), 1);
    assert_eq!(record.release_count.load(Ordering::SeqCst), 0);
}
