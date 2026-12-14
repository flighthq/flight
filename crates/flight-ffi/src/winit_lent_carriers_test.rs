use std::ptr::null;
use std::sync::Arc;

use crate::*;

unsafe fn create_test_winit_host() -> (*mut FfiWinitHostHandle, *mut FfiNativeWindowOwner) {
    let event_loop = ffi_create_native_event_loop(FfiNativeBackendKind::Winit);
    let window_owner = ffi_create_native_window(
        event_loop,
        FfiNativeBackendKind::Winit,
        FfiNativeWindowBackend::Test,
    )
    .unwrap();
    let window = ffi_native_window_handle(window_owner).unwrap();
    let pointer = Box::into_raw(Box::new(FfiWinitHostEntry {
        magic: std::cell::Cell::new(FFI_WINIT_LEGACY_MAGIC),
        created_thread: std::thread::current().id(),
        event_loop: std::cell::Cell::new(event_loop),
        window: std::cell::Cell::new(window),
    }));
    let token = ffi_tag_direct_handle(pointer, FFI_WINIT_HOST_TOKEN_TAG).unwrap();
    return (std::ptr::without_provenance_mut(token), window_owner);
}

#[test]
fn headless_and_winit_carriers_resolve_together() {
    // Use a headless device to exercise registry and direct carriers together without a display.
    // The live strict-C consumer tests the same direct winit owner with a native window.
    unsafe {
        let headless = flight_create_headless_host(null());
        assert!(
            !headless.is_null(),
            "the carrier test needs a headless adapter"
        );
        let headless_cap = flight_get_headless_host_wgpu_capability(headless);
        let headless_device = flight_get_headless_host_wgpu_device(headless);
        let headless_surface = flight_create_headless_host_surface(headless, 4, 4);
        let headless_target = flight_create_headless_host_render_target(headless, 4, 4);

        let (winit, window_owner) = create_test_winit_host();
        let shell_external = flight_sdk::HostShellExternalCapability {
            open: Arc::new(|_| {
                Box::pin(async {
                    flight_sdk::ShellExternalOutcome {
                        reason: flight_sdk::ShellExternalReason::Ok,
                    }
                })
            }),
        };
        ffi_native_window_lend(
            window_owner,
            ffi_resolve_headless_lent_capability(headless_cap).unwrap(),
        )
        .unwrap();
        ffi_native_window_lend(
            window_owner,
            ffi_resolve_headless_lent_device(headless_device).unwrap(),
        )
        .unwrap();
        ffi_native_window_lend(window_owner, shell_external).unwrap();
        ffi_native_window_lend(
            window_owner,
            ffi_resolve_headless_lent_surface(headless_surface).unwrap(),
        )
        .unwrap();
        let target = ffi_resolve_headless_lent_render_target(headless_target).unwrap();
        ffi_native_window_lend(window_owner, target).unwrap();
        let winit_cap = flight_get_winit_host_wgpu_capability(winit);
        let winit_device = flight_get_winit_host_wgpu_device(winit);
        let winit_shell_external = flight_get_winit_host_shell_external_capability(winit);
        let winit_surface = flight_create_winit_host_surface(winit);
        let winit_target = flight_create_winit_host_render_target(winit);
        assert!(!winit_target.is_null());
        assert!(flight_get_winit_host_wgpu_device(headless.cast()).is_null());
        assert!(flight_get_headless_host_wgpu_device(winit.cast()).is_null());
        assert!(ffi_resolve_headless_lent_device(winit_device).is_none());
        assert!(ffi_resolve_winit_lent_device(headless_device).is_none());
        assert!(ffi_resolve_winit_lent_shell_external(winit_shell_external).is_some());

        let proxies = flight_create_wgpu_scene_2d_render_proxies();
        for (cap, device, surface, target) in [
            (
                headless_cap,
                headless_device,
                headless_surface,
                headless_target,
            ),
            (winit_cap, winit_device, winit_surface, winit_target),
        ] {
            let screen = flight_create_wgpu_screen_render_target(cap, device, surface, null());
            assert!(!screen.is_null());
            flight_destroy_wgpu_screen_render_target(screen);
            flight_free_wgpu_screen_render_target(screen);

            let state = flight_create_wgpu_render_state(device, null());
            assert!(!state.is_null());
            assert!(flight_begin_wgpu_render_pass(state, surface.cast(), null()).is_null());
            let pass = flight_begin_wgpu_render_pass(state, target, null());
            assert!(!pass.is_null());
            assert!(flight_end_wgpu_render_pass(pass));
            flight_free_wgpu_render_pass_handle(pass);
            flight_submit_wgpu_frame(state);
            flight_destroy_wgpu_render_state(state, proxies);
            flight_free_wgpu_render_state(state);
        }

        for (cap, device, surface) in [
            (winit_cap, headless_device, headless_surface),
            (headless_cap, winit_device, headless_surface),
            (headless_cap, headless_device, winit_surface),
        ] {
            assert!(
                flight_create_wgpu_screen_render_target(cap, device, surface, null()).is_null()
            );
        }
        assert!(flight_create_wgpu_render_state(winit_device, null()).is_null());
        let state = flight_create_wgpu_render_state(headless_device, null());
        assert!(!state.is_null());
        assert!(flight_begin_wgpu_render_pass(state, winit_target, null()).is_null());
        assert!(flight_destroy_winit_host(winit));

        flight_destroy_headless_host(headless);
        assert!(flight_create_wgpu_render_state(headless_device, null()).is_null());
        assert!(flight_begin_wgpu_render_pass(state, headless_target, null()).is_null());
        flight_destroy_wgpu_render_state(state, proxies);
        flight_free_wgpu_render_state(state);
        flight_free_wgpu_scene_2d_render_proxies(proxies.cast());
    }
}

#[test]
fn winit_window_and_input_carriers_reach_the_generated_wrappers() {
    // The direct test window stands in for a native window, so the generated wrappers are proven
    // to accept the winit host's lent window and input records without a display.
    unsafe {
        let attention_calls = Arc::new(std::sync::Mutex::new(Vec::new()));
        let attention_record = attention_calls.clone();
        let attention = flight_sdk::HostWindowAttentionCapability {
            provider: Arc::new(()),
            flash_window_frame: None,
            request_attention: Arc::new(move |_, value| {
                attention_record.lock().unwrap().push(value);
            }),
        };
        let input_target = flight_sdk::create_input_target_handle();
        let target_address = {
            let value = input_target.read().unwrap();
            &*value as *const flight_sdk::InputTargetHandle as usize
        };
        let subscribed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let subscribed_record = subscribed.clone();
        let drop_file = flight_sdk::HostInputDropFileCapability {
            provider: Arc::new(()),
            subscribe: Arc::new(move |target, _| {
                assert_eq!(
                    target as *const flight_sdk::InputTargetHandle as usize,
                    target_address
                );
                subscribed_record.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                Arc::new(|| {})
            }),
        };
        let (winit, window_owner) = create_test_winit_host();
        ffi_native_window_lend(window_owner, attention).unwrap();
        ffi_native_window_lend(window_owner, drop_file).unwrap();
        ffi_native_window_lend(window_owner, input_target.clone()).unwrap();
        let attention = flight_get_winit_host_window_attention_capability(winit);
        let drop_file = flight_get_winit_host_input_drop_file_capability(winit);
        assert!(ffi_is_registry_token(
            attention.addr(),
            FFI_NATIVE_WINDOW_CARRIER_TOKEN_TAG
        ));
        assert!(flight_get_winit_host_window_visibility_capability(winit).is_null());
        let target = flight_get_winit_host_input_target(winit);
        assert!(Arc::ptr_eq(
            &*target.cast::<flight_sdk::Ref<flight_sdk::InputTargetHandle>>(),
            &input_target
        ));
        let app_window = flight_sdk::create_app_window();
        let win = std::ptr::from_ref(&app_window).cast::<std::ffi::c_void>();

        flight_request_window_attention(attention, win, true);
        flight_attach_window_drop_file(drop_file, win, target);
        assert_eq!(*attention_calls.lock().unwrap(), [true]);
        assert_eq!(subscribed.load(std::sync::atomic::Ordering::Acquire), 1);

        assert!(flight_destroy_winit_host(winit));
        flight_free_input_target_handle_ref(target.cast());
    }
}
