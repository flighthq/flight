//! flight-compiler: rust-only

use std::sync::{Arc, Mutex};

use flight_app::create_app_window;
use flight_host::{GlContext, NativeSurfaceHandle};
use flight_render_gl::{create_gl_surface, create_gl_surface_from_native_handle, destroy_gl_surface};
use flight_surface::{GlContextOptions, HostGlCapability, SurfaceRef, get_surface_handle};

fn create_host() -> (HostGlCapability, NativeSurfaceHandle, GlContext) {
    let provider = Arc::new(());
    let handle = NativeSurfaceHandle {
        provider: provider.clone(),
        handle: Arc::new("drawable"),
    };
    let context = GlContext {
        provider: provider.clone(),
        handle: Arc::new("context"),
    };
    let drawable = handle.clone();
    let acquired = context.clone();
    let host = HostGlCapability {
        provider,
        create: Arc::new(move |_, _, _, _| Some(drawable.clone())),
        acquire: Arc::new(move |_, _| Some(acquired.clone())),
        release: Arc::new(|_| {}),
        subscribe: Arc::new(|_, _, _| Arc::new(|| {})),
    };
    return (host, handle, context);
}

#[test]
fn allocates_and_acquires_with_the_same_options_and_exact_extent() {
    let (mut host, handle, context) = create_host();
    let options = GlContextOptions {
        antialias: Some(false),
        ..GlContextOptions::default()
    };
    let expected = options.clone();
    let allocated = handle.clone();
    host.create = Arc::new(move |_, width, height, options| {
        assert_eq!((width, height), (16_777_217.0, 16_777_219.0));
        assert_eq!(options, Some(&expected));
        Some(allocated.clone())
    });
    let expected = options.clone();
    let acquired = context.clone();
    host.acquire = Arc::new(move |surface, options| {
        let actual = get_surface_handle(&*surface.read().unwrap()).unwrap();
        assert!(Arc::ptr_eq(&actual.handle, &handle.handle));
        assert_eq!(options, Some(&expected));
        Some(acquired.clone())
    });
    let surface = create_gl_surface(
        &host,
        &create_app_window(),
        16_777_217.0,
        16_777_219.0,
        Some(&options),
    )
    .unwrap();
    let surface = surface.read().unwrap();
    assert!(Arc::ptr_eq(
        &surface.context.as_ref().unwrap().handle,
        &context.handle,
    ));
}

#[test]
fn releases_the_same_adopted_surface_once_through_its_provider() {
    let (mut host, handle, context) = create_host();
    host.create = Arc::new(|_, _, _, _| panic!("adoption uses the supplied drawable"));
    let releases: Arc<Mutex<Vec<SurfaceRef>>> = Arc::default();
    let released = releases.clone();
    let drawable = handle.clone();
    host.release = Arc::new(move |surface| {
        let actual = get_surface_handle(&*surface.read().unwrap()).unwrap();
        assert!(Arc::ptr_eq(&actual.handle, &drawable.handle));
        released.lock().unwrap().push(surface.clone());
    });
    let surface = create_gl_surface_from_native_handle(&host, &handle, None).unwrap();
    let mut foreign = host.clone();
    foreign.provider = Arc::new("foreign provider");
    destroy_gl_surface(&foreign, &surface);
    assert!(releases.lock().unwrap().is_empty());
    assert!(Arc::ptr_eq(
        &surface.read().unwrap().context.as_ref().unwrap().handle,
        &context.handle,
    ));

    destroy_gl_surface(&host, &surface);
    destroy_gl_surface(&host, &surface);
    let erased: SurfaceRef = surface.clone();
    let releases = releases.lock().unwrap();
    assert_eq!(releases.len(), 1);
    assert!(Arc::ptr_eq(&releases[0], &erased));
    let surface = surface.read().unwrap();
    assert!(surface.context.is_none());
    let retained = get_surface_handle(&*surface).unwrap();
    assert!(Arc::ptr_eq(&retained.handle, &handle.handle));
}

#[test]
fn returns_none_when_the_host_cannot_create_or_acquire() {
    let (mut host, handle, _) = create_host();
    host.create = Arc::new(|_, _, _, _| None);
    host.acquire = Arc::new(|_, _| panic!("no drawable to acquire"));
    assert!(create_gl_surface(&host, &create_app_window(), 32.0, 32.0, None).is_none());

    host.acquire = Arc::new(|_, _| None);
    assert!(create_gl_surface_from_native_handle(&host, &handle, None).is_none());
}
