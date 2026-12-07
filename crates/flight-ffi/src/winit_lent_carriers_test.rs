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
