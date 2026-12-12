use std::cell::OnceCell;
use std::ptr::{null, without_provenance, without_provenance_mut};
use std::rc::Rc;
use std::sync::Arc;

use crate::*;

#[test]
fn headless_and_winit_carriers_resolve_together() {
    // Use a headless device to exercise both registries on machines without a display.
    // The live strict-C consumer tests the same Winit registry with a native window.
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

        let winit_host = ffi_mint_registry_token(FFI_WINIT_HOST_TOKEN_TAG).unwrap();
        let shell_external = flight_sdk::HostShellExternalCapability {
            open: Arc::new(|_| {
                Box::pin(async {
                    flight_sdk::ShellExternalOutcome {
                        reason: flight_sdk::ShellExternalReason::Ok,
                    }
                })
            }),
        };
        let lent = [
            (
                FFI_WINIT_WGPU_TOKEN_TAG,
                FfiWinitCarrier::Wgpu(ffi_resolve_headless_lent_capability(headless_cap).unwrap()),
            ),
            (
                FFI_WINIT_DEVICE_TOKEN_TAG,
                FfiWinitCarrier::Device(ffi_resolve_headless_lent_device(headless_device).unwrap()),
            ),
            (
                FFI_WINIT_SHELL_EXTERNAL_TOKEN_TAG,
                FfiWinitCarrier::ShellExternal(shell_external),
            ),
            (
                FFI_WINIT_SURFACE_TOKEN_TAG,
                FfiWinitCarrier::Surface(
                    ffi_resolve_headless_lent_surface(headless_surface).unwrap(),
                ),
            ),
        ]
        .map(|(tag, carrier)| (tag, ffi_mint_registry_token(tag).unwrap(), carrier));
        let target_token = ffi_mint_registry_token(FFI_WINIT_RENDER_TARGET_TOKEN_TAG).unwrap();
        let target = ffi_resolve_headless_lent_render_target(headless_target).unwrap();
        FFI_WINIT_HOSTS.with(|hosts| {
            hosts.borrow_mut().insert(
                winit_host,
                Rc::new(FfiWinitHostEntry {
                    host: None,
                    lent: Box::new(lent),
                    target: OnceCell::from((target_token, FfiWinitCarrier::RenderTarget(target))),
                    window: std::collections::BTreeMap::new(),
                }),
            );
        });
        let winit = without_provenance_mut(winit_host);
        let winit_cap = flight_get_winit_host_wgpu_capability(winit);
        let winit_device = flight_get_winit_host_wgpu_device(winit);
        let winit_shell_external = flight_get_winit_host_shell_external_capability(winit);
        let winit_surface = flight_create_winit_host_surface(winit);
        let winit_target = flight_create_winit_host_render_target(winit);
        assert_eq!(winit_target, without_provenance(target_token));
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

        drop(ffi_take_winit_host(winit_host).unwrap());
        assert!(ffi_resolve_winit_lent_shell_external(winit_shell_external).is_none());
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
    // The registry entry stands in for a native window, so the generated wrappers are proven to
    // accept the winit host's lent window and input records without a display.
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
        let mut window: std::collections::BTreeMap<usize, Box<dyn std::any::Any>> =
            std::collections::BTreeMap::new();
        for value in [
            Box::new(attention) as Box<dyn std::any::Any>,
            Box::new(drop_file),
            Box::new(input_target.clone()),
        ] {
            window.insert(
                ffi_mint_registry_token(FFI_WINIT_WINDOW_CARRIER_TOKEN_TAG).unwrap(),
                value,
            );
        }
        let winit_host = ffi_mint_registry_token(FFI_WINIT_HOST_TOKEN_TAG).unwrap();
        FFI_WINIT_HOSTS.with(|hosts| {
            hosts.borrow_mut().insert(
                winit_host,
                Rc::new(FfiWinitHostEntry {
                    host: None,
                    lent: Box::new([]),
                    target: OnceCell::new(),
                    window,
                }),
            );
        });
        let winit = without_provenance_mut(winit_host);
        let attention = flight_get_winit_host_window_attention_capability(winit);
        let drop_file = flight_get_winit_host_input_drop_file_capability(winit);
        assert!(ffi_is_registry_token(
            attention.addr(),
            FFI_WINIT_WINDOW_CARRIER_TOKEN_TAG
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

        // A forged token of the right family names no carrier, and a retired host's tokens go stale.
        let forged = without_provenance(
            ffi_mint_registry_token(FFI_WINIT_WINDOW_CARRIER_TOKEN_TAG).unwrap(),
        );
        flight_request_window_attention(forged, win, false);
        drop(ffi_take_winit_host(winit_host).unwrap());
        flight_request_window_attention(attention, win, false);
        assert_eq!(*attention_calls.lock().unwrap(), [true]);
        assert!(flight_get_winit_host_window_attention_capability(winit).is_null());
        flight_free_input_target_handle_ref(target.cast());
    }
}
