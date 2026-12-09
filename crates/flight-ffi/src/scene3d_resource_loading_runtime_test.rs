use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use futures::channel::oneshot;

use super::*;

mod flight_load_scene3d_resources {
    use super::*;

    #[test]
    fn runs_the_load_and_completes_once_its_fetch_settles() {
        let (resolver, answer) = pending_resolver();
        let (scene, reference) = textured_scene();
        let completion = Completion::default();
        let progress = flight_sdk::create_signal::<flight_sdk::Scene3DResourceLoadProgress>();
        let events = Arc::new(Mutex::new(Vec::new()));
        let captured = events.clone();
        flight_sdk::connect_signal(
            &progress,
            Arc::new(move |event: &flight_sdk::Scene3DResourceLoadProgress| {
                captured.lock().unwrap().push(*event);
            }),
            None,
        );
        let options = flight_sdk::LoadScene3DResourcesOptions {
            priority: None,
            progress: Some(progress),
            select: None,
        };
        unsafe {
            flight_load_scene3d_resources(
                std::ptr::from_ref(&scene).cast(),
                std::ptr::from_ref(&resolver).cast(),
                &options,
                Some(complete_unit),
                std::ptr::from_ref(&completion).cast_mut().cast(),
            );
        }
        // The call started the reference's load and reported it outstanding, but has not settled.
        assert_eq!(
            get_reference_state(&reference),
            flight_sdk::ResourceResolutionState::Loading
        );
        assert_eq!(
            *events.lock().unwrap(),
            vec![flight_sdk::Scene3DResourceLoadProgress {
                loaded: 0,
                total: 1
            }]
        );
        assert_eq!(completion.calls.load(Ordering::SeqCst), 0);

        answer.send(()).unwrap();
        assert_eq!(
            get_reference_state(&reference),
            flight_sdk::ResourceResolutionState::Resolved
        );
        assert_eq!(events.lock().unwrap().len(), 2);
        assert_eq!(completion.calls.load(Ordering::SeqCst), 1);
        assert!(completion.settled.load(Ordering::SeqCst));
        flight_sdk::dispose_scene3d_resource_resolver(&resolver);
    }
}

mod flight_wait_for_scene3d_resource_resolver {
    use super::*;

    #[test]
    fn completes_only_after_the_pending_load_settles() {
        let (resolver, answer) = pending_resolver();
        let (scene, reference) = textured_scene();
        flight_sdk::update_scene3d_resource_streaming(&scene, &resolver, None);
        let completion = Completion::default();
        unsafe {
            flight_wait_for_scene3d_resource_resolver(
                std::ptr::from_ref(&resolver).cast(),
                Some(complete_unit),
                std::ptr::from_ref(&completion).cast_mut().cast(),
            );
        }
        assert_eq!(completion.calls.load(Ordering::SeqCst), 0);

        answer.send(()).unwrap();
        assert_eq!(
            get_reference_state(&reference),
            flight_sdk::ResourceResolutionState::Resolved
        );
        assert_eq!(completion.calls.load(Ordering::SeqCst), 1);
        assert!(completion.settled.load(Ordering::SeqCst));
        flight_sdk::dispose_scene3d_resource_resolver(&resolver);
    }

    #[test]
    fn completes_at_once_when_nothing_is_pending() {
        let (resolver, _answer) = pending_resolver();
        let completion = Completion::default();
        unsafe {
            flight_wait_for_scene3d_resource_resolver(
                std::ptr::from_ref(&resolver).cast(),
                Some(complete_unit),
                std::ptr::from_ref(&completion).cast_mut().cast(),
            );
        }
        assert_eq!(completion.calls.load(Ordering::SeqCst), 1);
        assert!(completion.settled.load(Ordering::SeqCst));
        flight_sdk::dispose_scene3d_resource_resolver(&resolver);
    }
}

// The C completion of a unit-output async call: how often it ran, and whether it settled true.
#[derive(Default)]
struct Completion {
    calls: AtomicUsize,
    settled: AtomicBool,
}

extern "C" fn complete_unit(ctx: *mut std::ffi::c_void, value: bool, error: *mut std::ffi::c_char) {
    let completion = unsafe { &*(ctx as *const Completion) };
    assert!(error.is_null());
    completion.settled.store(value, Ordering::SeqCst);
    completion.calls.fetch_add(1, Ordering::SeqCst);
}

fn get_reference_state(
    reference: &flight_sdk::ImageResourceReference,
) -> flight_sdk::ResourceResolutionState {
    let flight_sdk::ImageResourceReference::External(value) = reference else {
        unreachable!("the scene holds one external reference");
    };
    return value.reference.read().unwrap().state;
}

fn inert_timer() -> flight_sdk::TimerHandle {
    return flight_sdk::TimerHandle {
        cancel: Arc::new(|| {}),
    };
}

// A resolver whose loader spawns onto the FFI async driver and whose one fetch stays pending until
// the returned sender answers it with an image.
fn pending_resolver() -> (
    flight_sdk::Ref<flight_sdk::Scene3DResourceResolver>,
    oneshot::Sender<()>,
) {
    let (answer, answered) = oneshot::channel::<()>();
    let answered = Mutex::new(Some(answered));
    let fetch: flight_sdk::ImageResourceFetch = Arc::new(move |_reference, _signal| {
        let answered = answered.lock().unwrap().take().expect("one fetch");
        return Box::pin(async move {
            let _ = answered.await;
            return Some(flight_sdk::create_image_resource(
                Arc::new(flight_sdk::HostImageSource {
                    handle: Arc::new(()),
                    provider: Arc::new(()),
                }),
                &flight_sdk::create_image_resolver_state(),
            ));
        });
    });
    let options = flight_sdk::Scene3DResourceResolverOptions {
        fetch: Some(fetch),
        image_decode: None,
        max_concurrent: None,
        registry: None,
    };
    let host_image = flight_sdk::HostImageCapability {
        create_image_from_bitmap: None,
        create_image_from_surface: None,
        load_image_from_url: Arc::new(|_, _, _| Box::pin(futures::future::pending())),
        provider: Arc::new(()),
    };
    let context = flight_sdk::Scene3DResourceResolverContext {
        image_resolver: Arc::new(RwLock::new(flight_sdk::create_image_resolver_state())),
        loader: flight_sdk::ResourceLoaderContext {
            spawn: flight_sdk::HostSpawnCapability {
                provider: Arc::new(()),
                spawn: Arc::new(crate::async_callback::drive_ffi_async),
            },
            timers: flight_sdk::HostTimerCapability {
                provider: Arc::new(()),
                now_ms: Arc::new(|| 0.0),
                set_interval: Arc::new(|_, _| inert_timer()),
                set_timeout: Arc::new(|_, _| inert_timer()),
            },
        },
    };
    let resolver = flight_sdk::create_built_in_scene3d_resource_resolver(
        &host_image,
        Some(&options),
        &context,
    );
    return (resolver, answer);
}

// A scene with one mesh whose unlit material samples a texture of one external reference.
fn textured_scene() -> (
    flight_sdk::Ref<flight_sdk::Scene3D>,
    flight_sdk::ImageResourceReference,
) {
    let reference = flight_sdk::create_external_image_resource_reference("leaf.png".to_string());
    let texture = Arc::new(RwLock::new(flight_sdk::create_texture(None)));
    reference.write().unwrap().textures.push(texture.clone());
    let reference = flight_sdk::ImageResourceReference::External(
        flight_sdk::ExternalImageResourceReferenceValue { reference },
    );
    let mut material = flight_sdk::create_unlit_material();
    material.base_color_map = Some(texture);
    let geometry = Arc::new(RwLock::new(flight_sdk::create_box_mesh_geometry(
        None, None, None,
    )));
    let materials: Vec<Option<flight_sdk::Ref<dyn flight_sdk::Material3D>>> =
        vec![Some(Arc::new(RwLock::new(material)))];
    let mesh = flight_sdk::create_mesh(geometry, Arc::new(RwLock::new(materials)));
    let mut scene = flight_sdk::create_scene3d();
    scene.resources = vec![reference.clone()];
    let scene = Arc::new(RwLock::new(scene));
    let root: flight_sdk::NodeRef = scene.read().unwrap().root.clone();
    let child: flight_sdk::NodeRef = mesh;
    flight_sdk::add_node_child(&root, &child);
    return (scene, reference);
}
