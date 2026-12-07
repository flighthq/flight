use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use flight_sdk::render_wgpu::contract::{create_wgpu_native_device, create_wgpu_render_state};

use crate::*;

#[test]
fn json_registry_specializations_preserve_slot_presence_and_key_order() {
    unsafe {
        let value = flight_create_json_value(c"{\"value\":7}".as_ptr());
        let json_null = flight_create_json_value(c"null".as_ptr());
        let names = [c"first".as_ptr(), c"second".as_ptr()];
        let table = flight_create_json_ordinal_table(names.as_ptr(), names.len());
        assert!(!table.is_null());
        assert!(flight_get_json_ordinal_table_entry(table, 0).is_null());
        assert!(flight_set_json_ordinal_table_entry(table, 1, json_null));
        assert!(!flight_set_json_ordinal_table_entry(table, 2, value));
        let present_null = flight_get_json_ordinal_table_entry(table, 1);
        assert!(!present_null.is_null());
        assert!((*present_null).is_null());
        assert!(flight_set_json_ordinal_table_entry(
            table,
            1,
            std::ptr::null()
        ));
        assert!(flight_get_json_ordinal_table_entry(table, 1).is_null());
        flight_free_json_ordinal_table(table);
        flight_free_json_value(present_null);

        let empty = flight_create_json_kind_map();
        let first = flight_with_json_kind_map_entry(empty, c"first".as_ptr(), json_null);
        let both = flight_with_json_kind_map_entry(first, c"second".as_ptr(), value);
        let changed = flight_with_json_kind_map_entry(both, c"first".as_ptr(), value);
        assert!(flight_get_json_kind_map_entry(empty, c"first".as_ptr()).is_null());
        let old = flight_get_json_kind_map_entry(both, c"first".as_ptr());
        assert!(!old.is_null() && (*old).is_null());
        let key = flight_get_json_kind_map_key_at(changed, 0);
        assert_eq!(std::ffi::CStr::from_ptr(key).to_bytes(), b"first");
        flight_free_string(key);
        let updated = flight_get_json_kind_map_entry(changed, c"first".as_ptr());
        let text = flight_get_json_value_text(updated);
        assert_eq!(std::ffi::CStr::from_ptr(text).to_bytes(), br#"{"value":7}"#);
        flight_free_string(text);
        flight_free_json_value(updated);
        flight_free_json_value(old);
        for map in [changed, both, first, empty] {
            flight_free_json_kind_map(map);
        }
        flight_free_json_value(json_null);
        flight_free_json_value(value);
    }
}

#[test]
fn animation_track_entity_specialization_allocates_and_clones_with_fresh_runtime() {
    unsafe {
        let track = flight_create_animation_track();
        assert!(!track.is_null());
        assert!(!flight_sdk::has_entity_runtime(&*track));
        (*track).times = vec![0.0, 1.0];
        (*track).values = vec![2.0, 3.0];
        flight_sdk::set_entity_uid(&mut *track, "original".to_string());
        flight_sdk::attach_entity_binding(&mut *track, Box::new(11_u32));

        let cloned = flight_clone_animation_track(track);
        assert!(!cloned.is_null());
        assert_eq!((*cloned).times, [0.0, 1.0]);
        assert_eq!((*cloned).values, [2.0, 3.0]);
        assert!(!flight_sdk::has_entity_runtime(&*cloned));
        assert_ne!(
            flight_sdk::get_entity_id(&*track),
            flight_sdk::get_entity_id(&*cloned),
        );
        assert!(flight_sdk::has_entity_binding(&*track));
        flight_free_animation_track(cloned);
        flight_free_animation_track(track);
    }
}

#[test]
fn node_tween_specialization_updates_nodes_and_keeps_owned_snapshots() {
    unsafe {
        let manager = flight_create_tween_manager(std::ptr::null());
        let target = flight_create_display_object();
        let second = flight_create_display_object();
        let view = (*target).node2d.as_ref().unwrap();
        let start_revision = view.read().unwrap().node_runtime().local_transform_id;
        let keys = [c"x".as_ptr()];
        assert!(flight_apply_node_2d_tween(
            manager,
            target,
            keys.as_ptr(),
            [10.0].as_ptr(),
            1,
        ));
        assert!(!flight_apply_node_2d_tween(
            manager,
            target,
            [c"x".as_ptr(), c"position".as_ptr()].as_ptr(),
            [500.0, 999.0].as_ptr(),
            2,
        ));
        {
            let node = view.read().unwrap();
            assert_eq!(node.node2d_fields().x, 10.0);
            assert_ne!(node.node_runtime().local_transform_id, start_revision);
        }

        let tween = flight_create_node_2d_tween(
            manager,
            target,
            100.0,
            keys.as_ptr(),
            [100.0].as_ptr(),
            1,
            std::ptr::null(),
        );
        assert!(!tween.is_null());
        flight_free_node_2d_tween(tween);
        assert!(flight_has_node_2d_tweens_of(manager, target));
        let snapshot = flight_get_node_2d_tweens_of(manager, target);
        assert_eq!(flight_get_node_2d_tween_list_len(snapshot), 1);
        let retained = flight_get_node_2d_tween_list_at(snapshot, 0);
        assert!(!retained.is_null());
        assert!(flight_get_node_2d_tween_list_at(snapshot, 1).is_null());
        flight_free_node_2d_tween_list(snapshot);

        flight_pause_node_2d_tweens(manager, target);
        flight_update_tweens(manager, 50.0);
        assert_eq!(view.read().unwrap().node2d_fields().x, 10.0);
        flight_resume_node_2d_tweens(manager, target);
        flight_update_tweens(manager, 50.0);
        assert!(view.read().unwrap().node2d_fields().x > 10.0);
        flight_stop_node_2d_tweens(manager, target, keys.as_ptr(), 1, std::ptr::null());
        assert!(flight_sdk::is_tween_complete(&*retained));
        flight_update_tweens(manager, 50.0);
        assert!(!flight_has_node_2d_tweens_of(manager, target));
        flight_free_node_2d_tween(retained);

        let targets = flight_node_array_create();
        assert!(flight_node_array_push(targets, target));
        assert!(flight_node_array_push(targets, second));
        let staggered = flight_create_node_2d_tween_stagger(
            manager,
            targets,
            100.0,
            keys.as_ptr(),
            [200.0].as_ptr(),
            1,
            std::ptr::null(),
            std::ptr::null(),
        );
        assert_eq!(flight_get_node_2d_tween_list_len(staggered), 2);
        flight_free_node_array(targets);
        flight_free_node_2d_tween_list(staggered);
        flight_update_tweens(manager, 200.0);
        assert_eq!(view.read().unwrap().node2d_fields().x, 200.0);
        assert_eq!(
            (*second)
                .node2d
                .as_ref()
                .unwrap()
                .read()
                .unwrap()
                .node2d_fields()
                .x,
            200.0
        );

        flight_free_tween_manager(manager);
        flight_free_node(second);
        flight_free_node(target);
    }
}

#[test]
fn color_tween_specialization_updates_the_owned_packed_color() {
    unsafe {
        let manager = flight_create_tween_manager(std::ptr::null());
        let color = flight_create_tween_color(0x010203);
        assert!(!color.is_null());
        assert!(flight_create_tween_color(0x1000000).is_null());
        let tween = flight_create_color_tween(manager, color, 100.0, 0x80c0ff, std::ptr::null());
        assert!(!tween.is_null());
        flight_free_color_tween(tween);
        assert_eq!(flight_get_tween_color(color), 0x010203);
        flight_update_tweens(manager, 100.0);
        assert_eq!(flight_get_tween_color(color), 0x80c0ff);

        flight_free_tween_color(color);
        flight_free_tween_manager(manager);
    }
}

mod flight_create_wgpu_scene_2d_render_proxies {
    use super::*;

    #[test]
    fn creates_an_empty_owned_carrier_released_by_its_paired_free() {
        let carrier = unsafe { flight_create_wgpu_scene_2d_render_proxies() };
        assert!(!carrier.is_null());
        let proxies = unsafe { &*(carrier as *const WgpuProxies) };
        assert!(proxies.entries.is_empty());
        assert!(proxies.by_uid.is_empty());
        unsafe { flight_free_wgpu_scene_2d_render_proxies(carrier as *mut WgpuProxies) };
    }
}

mod flight_destroy_wgpu_scene_2d_render {
    use super::*;

    #[test]
    fn tears_down_every_prepared_proxy_like_the_rust_destroy() {
        let mut state = noop_render_state();
        let scene = two_node_scene();
        let scene_handle = node_handle(&scene);
        let carrier = unsafe { flight_create_wgpu_scene_2d_render_proxies() };
        assert!(unsafe { flight_prepare_wgpu_scene_2d_render(&mut state, carrier, &scene_handle) });
        unsafe { flight_destroy_wgpu_scene_2d_render(&mut state, carrier) };
        let proxies = unsafe { &*(carrier as *const WgpuProxies) };
        assert!(proxies.entries.iter().all(Option::is_none));

        let mut expected = WgpuProxies::default();
        flight_sdk::prepare_scene_2d_render(&mut state, &mut expected, &scene);
        flight_sdk::destroy_render_state(&mut state, &mut expected);
        assert_eq!(proxies.entries.len(), expected.entries.len());
        assert!(expected.entries.iter().all(Option::is_none));
        unsafe { flight_free_wgpu_scene_2d_render_proxies(carrier as *mut WgpuProxies) };
    }
}

mod flight_free_wgpu_scene_2d_render_proxies {
    use super::*;

    #[test]
    fn ignores_a_null_carrier() {
        unsafe { flight_free_wgpu_scene_2d_render_proxies(std::ptr::null_mut()) };
    }
}

mod flight_prepare_wgpu_scene_2d_render {
    use super::*;

    #[test]
    fn prepares_the_same_proxies_as_the_rust_generic_call() {
        let mut state = noop_render_state();
        let scene = two_node_scene();
        let scene_handle = node_handle(&scene);
        let carrier = unsafe { flight_create_wgpu_scene_2d_render_proxies() };
        let prepared =
            unsafe { flight_prepare_wgpu_scene_2d_render(&mut state, carrier, &scene_handle) };

        let mut expected = WgpuProxies::default();
        let expected_prepared =
            flight_sdk::prepare_scene_2d_render(&mut state, &mut expected, &scene);
        let proxies = unsafe { &*(carrier as *const WgpuProxies) };
        assert_eq!(prepared, expected_prepared);
        assert_eq!(live_uids(proxies), live_uids(&expected));
        assert_eq!(live_uids(proxies).len(), 2);

        flight_sdk::destroy_render_state(&mut state, &mut expected);
        unsafe { flight_destroy_wgpu_scene_2d_render(&mut state, carrier) };
        unsafe { flight_free_wgpu_scene_2d_render_proxies(carrier as *mut WgpuProxies) };
    }
}

type WgpuProxies = flight_sdk::RenderProxies2D<flight_sdk::WgpuRenderState>;

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        std::thread::yield_now();
    }
}

fn live_uids(proxies: &WgpuProxies) -> Vec<u64> {
    let mut uids: Vec<u64> = proxies
        .by_uid
        .iter()
        .filter(|(_, index)| proxies.entries[**index].is_some())
        .map(|(uid, _)| *uid)
        .collect();
    uids.sort();
    return uids;
}

// The generated wrapper reads `source` through the unified node handle.
fn node_handle(node: &flight_sdk::NodeRef) -> FlightNode {
    return ffi_node_from_node_ref(node.clone());
}

// A render state on wgpu's noop backend, so the declared instantiations run against a real
// WgpuRenderState without a GPU, with the standard 2D preset a consumer registers first.
fn noop_render_state() -> flight_sdk::WgpuRenderState {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::NOOP;
    descriptor.backend_options.noop.enable = true;
    let instance = wgpu::Instance::new(descriptor);
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        .expect("the noop adapter");
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        .expect("the noop device");
    let spawn = flight_sdk::HostSpawnCapability {
        provider: Arc::new("flight-ffi-test"),
        spawn: Arc::new(|_future| {}),
    };
    let device = flight_sdk::WgpuDevice {
        provider: Arc::new("flight-ffi-test"),
        handle: Arc::new(create_wgpu_native_device(device, queue, spawn)),
    };
    let mut state = create_wgpu_render_state(&device, None);
    flight_sdk::register_wgpu_scene2d_render_preset(&mut state);
    return state;
}

// A display object holding a sprite, so preparation visits a parent and a child.
fn two_node_scene() -> flight_sdk::NodeRef {
    let root: flight_sdk::NodeRef = flight_sdk::create_display_object();
    let child: flight_sdk::NodeRef = flight_sdk::create_sprite();
    flight_sdk::add_node_child(&root, &child);
    return root;
}
#[test]
fn synchronous_debug_span_returns_callback_result_and_logs_elapsed_time() {
    use std::ffi::c_void;
    use std::sync::{Arc, RwLock};

    use crate::flight_measure_debug_span;

    #[derive(Default)]
    struct Counts {
        clock_reads: u32,
        calls: u32,
    }

    extern "C" fn clock(context: *mut c_void) -> f64 {
        let counts = unsafe { &mut *context.cast::<Counts>() };
        counts.clock_reads += 1;
        f64::from(counts.clock_reads) * 2.5
    }

    extern "C" fn run(context: *mut c_void) -> i32 {
        let counts = unsafe { &mut *context.cast::<Counts>() };
        counts.calls += 1;
        42
    }

    let state = flight_sdk::create_debug_state();
    let log_state = Arc::new(RwLock::new(flight_sdk::create_log_state()));
    let memory = flight_sdk::create_memory_log_sink(4);
    let mut counts = Counts::default();
    let mut result = -1;
    let context = std::ptr::from_mut(&mut counts).cast();

    for enabled in [false, true] {
        if enabled {
            let options = flight_sdk::DebugOptions {
                sink: Some(memory.sink.clone()),
                ..Default::default()
            };
            flight_sdk::enable_debug(&state, &log_state, Some(&options));
        }
        assert!(unsafe {
            flight_measure_debug_span(
                &state,
                &log_state,
                c"compute".as_ptr(),
                c"test".as_ptr(),
                Some(clock),
                Some(run),
                context,
                &mut result,
            )
        });
        assert_eq!(result, 42);
    }
    assert_eq!(counts.calls, 2);
    assert_eq!(counts.clock_reads, 3);
    let mut logged = Vec::new();
    flight_sdk::get_memory_log_sink_entries(&mut logged, &memory);
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].channel.as_deref(), Some("test"));
    let formatted = flight_sdk::create_json_log_formatter(&log_state)(&logged[0]);
    assert!(formatted.contains("\"elapsedMs\":2.5"));
}
