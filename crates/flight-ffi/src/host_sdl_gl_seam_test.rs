use crate::*;

// The SDL GL host section's public C functions, driven without a display: no SDL host can be
// created, so every handle here is NULL, forged, of another family, stale, or lent through a host
// that is not live on this thread, and every call must refuse it before reading it or reaching GL.
mod flight_sdl_gl_host_section {
    use super::*;

    // Host-taking entry points refuse a NULL host, a minted token no live host answers to (a
    // forged or destroyed host), and a token of another family.
    #[test]
    fn refuses_every_creation_entry_point_without_a_live_host() {
        for host in [std::ptr::null_mut(), forged_host(), other_family_host()] {
            let manager = std::ptr::dangling::<std::ffi::c_void>();
            assert!(unsafe { flight_create_gl_render_state(host, std::ptr::null_mut()) }.is_null());
            assert!(unsafe { flight_get_sdl_host_wgpu_device(host) }.is_null());
            assert!(unsafe { flight_create_sdl_host_render_target(host) }.is_null());
            assert!(unsafe { flight_get_sdl_host_input_source(host) }.is_null());
            assert!(unsafe { flight_get_sdl_host_window_geometry_capability(host) }.is_null());
            assert!(!unsafe { flight_run_sdl_host(host, None, std::ptr::null_mut()) });
            assert!(unsafe { flight_create_gl_screen_render_target(host, 4, 4) }.is_null());
            assert!(unsafe { flight_create_gl_scene_2d_render_proxies(host) }.is_null());
            assert!(unsafe { flight_create_gl_render_texture_pool(host) }.is_null());
            assert!(!unsafe { flight_attach_sdl_host_pointer_input(host, manager) });
            assert!(!unsafe { flight_detach_sdl_host_pointer_input(host, manager) });
            assert!(!unsafe { flight_make_sdl_host_gl_context_current(host) });
            assert!(!unsafe { flight_is_sdl_host_gl_context_current(host) });
            assert!(!unsafe { flight_present_sdl_host_gl(host) });
            let mut pixel = [0_u8; 4];
            assert!(!unsafe {
                flight_read_sdl_host_gl_pixels(host, 0, 0, 1, 1, pixel.as_mut_ptr(), 4)
            });
            unsafe { flight_destroy_sdl_host(host) };
            unsafe { flight_destroy_sdl_host(host) };
        }
        let mut failure = std::ptr::null_mut();
        assert!(
            unsafe {
                flight_create_sdl_native_wgpu_window(
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    64.0,
                    64.0,
                    false,
                    &mut failure,
                )
            }
            .is_null()
        );
        assert!(!failure.is_null());
        assert!(
            unsafe { std::ffi::CStr::from_ptr(failure) }
                .to_bytes()
                .starts_with(b"the SDL native event loop is invalid")
        );
        unsafe { flight_free_string(failure) };
        let mut failure = std::ptr::null_mut();
        assert!(
            unsafe {
                flight_create_sdl_native_gl_window(
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    &mut failure,
                )
            }
            .is_null()
        );
        assert!(!failure.is_null());
        assert!(
            unsafe { std::ffi::CStr::from_ptr(failure) }
                .to_bytes()
                .starts_with(b"the SDL native event loop is invalid")
        );
        unsafe { flight_free_string(failure) };

        let event_loop = unsafe { flight_create_sdl_native_event_loop() };
        assert!(!event_loop.is_null());
        let owner = ffi_native_event_loop_pointer(event_loop)
            .and_then(|pointer| unsafe { pointer.as_ref() })
            .unwrap();
        owner.dispatch_active.set(true);
        assert!(!unsafe { flight_destroy_native_event_loop(event_loop) });
        owner.dispatch_active.set(false);
        owner.windows.borrow_mut().push(FfiNativeWindowSlot {
            id: 1,
            pointer: std::ptr::null_mut(),
            live: true,
        });
        assert!(!unsafe { flight_destroy_native_event_loop(event_loop) });
        owner.windows.borrow_mut()[0].live = false;
        assert!(unsafe { flight_destroy_native_event_loop(event_loop) });

        let event_loop = unsafe { flight_create_sdl_native_event_loop() };
        let window_pointer = ffi_create_native_window(
            event_loop,
            FfiNativeBackendKind::Sdl,
            FfiNativeWindowBackend::Test,
        )
        .unwrap();
        ffi_native_window_lend(window_pointer, 41_u32).unwrap();
        let window = ffi_native_window_handle(window_pointer).unwrap();
        let compat_pointer = Box::into_raw(Box::new(FfiSdlWgpuCompatOwner {
            magic: std::cell::Cell::new(FFI_SDL_WGPU_LEGACY_MAGIC),
            created_thread: std::thread::current().id(),
            event_loop: std::cell::Cell::new(event_loop),
            // Each test opens its own loop, so the owner destroys it.
            owns_event_loop: true,
            window: std::cell::Cell::new(window),
            run_active: std::cell::Cell::new(false),
        }));
        let compat = ffi_tag_direct_handle(compat_pointer, FFI_SDL_WGPU_LEGACY_TOKEN_TAG)
            .map(std::ptr::without_provenance_mut::<FfiSdlGlHostHandle>)
            .unwrap();
        assert!(ffi_find_sdl_wgpu_compat(compat.addr()).is_some());
        let carrier = ffi_get_sdl_window_carrier::<u32>(compat);
        assert_eq!(ffi_resolve_sdl_window_carrier(carrier), Some(41));
        ffi_destroy_sdl_wgpu_window(compat.addr());

        let event_loop = unsafe { flight_create_sdl_native_event_loop() };
        let window_pointer = ffi_create_native_window(
            event_loop,
            FfiNativeBackendKind::Sdl,
            FfiNativeWindowBackend::Test,
        )
        .unwrap();
        ffi_native_window_lend(window_pointer, 43_u32).unwrap();
        let window = ffi_native_window_handle(window_pointer).unwrap();
        let compat_pointer = Box::into_raw(Box::new(FfiSdlGlCompatOwner {
            magic: std::cell::Cell::new(FFI_SDL_GL_LEGACY_MAGIC),
            created_thread: std::thread::current().id(),
            event_loop: std::cell::Cell::new(event_loop),
            // Each test opens its own loop, so the owner destroys it.
            owns_event_loop: true,
            window: std::cell::Cell::new(window),
            run_active: std::cell::Cell::new(false),
        }));
        let compat = ffi_tag_direct_handle(compat_pointer, FFI_SDL_GL_LEGACY_TOKEN_TAG)
            .map(std::ptr::without_provenance_mut::<FfiSdlGlHostHandle>)
            .unwrap();
        assert!(ffi_find_sdl_gl_compat(compat.addr()).is_some());
        let carrier = ffi_get_sdl_window_carrier::<u32>(compat);
        assert_eq!(ffi_resolve_sdl_window_carrier(carrier), Some(43));
        ffi_destroy_sdl_gl_window(compat.addr());
        assert_eq!(crate::count_sdl_gl_objects(), 0);
    }

    #[test]
    fn reports_destroy_refusal_while_the_gl_pump_borrows_the_registry() {
        let event_loop = unsafe { flight_create_sdl_native_event_loop() };
        let window_pointer = ffi_create_native_window(
            event_loop,
            FfiNativeBackendKind::Sdl,
            FfiNativeWindowBackend::Test,
        )
        .unwrap();
        let window = ffi_native_window_handle(window_pointer).unwrap();
        let compat_pointer = Box::into_raw(Box::new(FfiSdlGlCompatOwner {
            magic: std::cell::Cell::new(FFI_SDL_GL_LEGACY_MAGIC),
            created_thread: std::thread::current().id(),
            event_loop: std::cell::Cell::new(event_loop),
            // Each test opens its own loop, so the owner destroys it.
            owns_event_loop: true,
            window: std::cell::Cell::new(window),
            run_active: std::cell::Cell::new(false),
        }));
        let host = ffi_tag_direct_handle(compat_pointer, FFI_SDL_GL_LEGACY_TOKEN_TAG)
            .map(std::ptr::without_provenance_mut::<FfiSdlGlHostHandle>)
            .unwrap();
        let event_loop_owner = ffi_native_event_loop_pointer(event_loop)
            .and_then(|pointer| unsafe { pointer.as_ref() })
            .unwrap();
        event_loop_owner.dispatch_active.set(true);
        unsafe { flight_destroy_sdl_host(host) };
        let failure = unsafe { flight_explain_sdl_host_failure() };
        assert!(!failure.is_null());
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(failure) }.to_bytes(),
            b"return from the SDL GL pump before destroying the host"
        );
        unsafe { flight_free_string(failure) };
        event_loop_owner.dispatch_active.set(false);
        ffi_destroy_sdl_gl_window(host.addr());
    }

    #[test]
    fn scoped_foreign_gl_callback_refuses_registry_reentry() {
        assert!(ffi_with_sdl_gl_registry(|_| ()).is_some());
        let host = forged_host().addr();
        let scope = FfiSdlGlCallbackScope::enter(host).expect("the first callback scope enters");
        assert!(ffi_with_sdl_gl_registry(|_| ()).is_none());
        assert!(FfiSdlGlCallbackScope::enter(host).is_none());
        drop(scope);
        assert!(ffi_with_sdl_gl_registry(|_| ()).is_some());
    }

    // Begin, end, the current-pass lookup and free refuse forged, other-family and NULL state and
    // pass handles, and repeated frees of them are ignored.
    #[test]
    fn refuses_forged_and_other_family_pass_handles() {
        let state = mint(FFI_SDL_GL_RENDER_STATE_TOKEN_TAG).cast::<flight_sdk::GlRenderState>();
        let pass = mint(FFI_SDL_GL_RENDER_PASS_TOKEN_TAG).cast::<flight_sdk::GlRenderPass>();
        let target = mint(FFI_SDL_GL_SCREEN_RENDER_TARGET_TOKEN_TAG);
        for (state, pass, target) in [
            (state, pass, target),
            (std::ptr::null_mut(), pass, target),
            (state, std::ptr::null_mut(), target),
            (pass.cast(), state.cast(), state.cast()),
        ] {
            assert!(
                unsafe { flight_begin_gl_render_pass(state, target, std::ptr::null()) }.is_null()
            );
            assert!(!unsafe { flight_end_gl_render_pass(state, pass) });
            assert!(unsafe { flight_get_gl_current_render_pass(state) }.is_null());
            unsafe { flight_free_gl_render_pass(pass) };
            unsafe { flight_free_gl_render_pass(pass) };
            unsafe { flight_free_gl_render_state(state.cast()) };
        }
        assert_eq!(crate::count_sdl_gl_objects(), 0);
    }

    // Objects lent through a host that is no longer live (destroyed, or never current here) are
    // stale: every consumer refuses them, and freeing them is refused rather than dropping them
    // with no context to release their GL names, so the open pass and its state are left intact.
    #[test]
    fn refuses_objects_of_a_host_that_is_not_live() {
        let host = mint(FFI_SDL_GL_HOST_TOKEN_TAG) as usize;
        let pass_token = ffi_mint_registry_token(FFI_SDL_GL_RENDER_PASS_TOKEN_TAG).unwrap();
        let state = crate::insert_sdl_gl_test_object(
            host,
            FFI_SDL_GL_RENDER_STATE_TOKEN_TAG,
            pass_token,
            0,
        );
        let pass =
            crate::insert_sdl_gl_test_object(host, FFI_SDL_GL_RENDER_PASS_TOKEN_TAG, 0, state);
        let before = crate::count_sdl_gl_objects();
        let state_handle = std::ptr::without_provenance_mut::<flight_sdk::GlRenderState>(state);
        let pass_handle = std::ptr::without_provenance_mut::<flight_sdk::GlRenderPass>(pass);
        assert!(
            unsafe {
                flight_begin_gl_render_pass(state_handle, std::ptr::null_mut(), std::ptr::null())
            }
            .is_null()
        );
        assert!(!unsafe { flight_end_gl_render_pass(state_handle, pass_handle) });
        assert!(unsafe { flight_get_gl_current_render_pass(state_handle) }.is_null());
        unsafe { flight_free_gl_render_pass(pass_handle) };
        unsafe { flight_free_gl_render_state(state_handle.cast()) };
        unsafe { flight_destroy_sdl_host(std::ptr::without_provenance_mut(host)) };
        assert_eq!(crate::count_sdl_gl_objects(), before);
    }

    // The registry is per thread: objects lent on one thread are unknown on another, so every
    // call there refuses them and nothing on the lending thread changes.
    #[test]
    fn refuses_objects_lent_on_another_thread() {
        let host = mint(FFI_SDL_GL_HOST_TOKEN_TAG) as usize;
        let state = crate::insert_sdl_gl_test_object(host, FFI_SDL_GL_RENDER_STATE_TOKEN_TAG, 0, 0);
        let before = crate::count_sdl_gl_objects();
        std::thread::spawn(move || {
            let state_handle = std::ptr::without_provenance_mut::<flight_sdk::GlRenderState>(state);
            assert!(
                unsafe {
                    flight_begin_gl_render_pass(
                        state_handle,
                        std::ptr::null_mut(),
                        std::ptr::null(),
                    )
                }
                .is_null()
            );
            assert!(unsafe { flight_get_gl_current_render_pass(state_handle) }.is_null());
            assert!(
                unsafe {
                    flight_create_gl_render_state(
                        std::ptr::without_provenance_mut(host),
                        std::ptr::null_mut(),
                    )
                }
                .is_null()
            );
            unsafe { flight_free_gl_render_state(state_handle.cast()) };
            unsafe { flight_destroy_sdl_host(std::ptr::without_provenance_mut(host)) };
            assert_eq!(crate::count_sdl_gl_objects(), 0);
        })
        .join()
        .unwrap();
        assert_eq!(crate::count_sdl_gl_objects(), before);
    }

    // The GL presets cross as owned render-state options: each call returns a fresh value that
    // registers exactly the kinds the Rust preset does, for 2D and 3D, and is released by
    // flight_free_gl_render_state_options. No display is needed to read them.
    #[test]
    fn produces_owned_gl_presets_matching_the_rust_presets() {
        for (produce, rust) in [
            (
                flight_gl_scene2d_render_preset
                    as unsafe extern "C" fn() -> *mut flight_sdk::GlRenderStateOptions,
                flight_sdk::gl_scene2d_render_preset as fn() -> flight_sdk::GlRenderStateOptions,
            ),
            (
                flight_gl_scene3d_render_preset,
                flight_sdk::gl_scene3d_render_preset,
            ),
        ] {
            let first = unsafe { produce() };
            let second = unsafe { produce() };
            assert!(!first.is_null() && !second.is_null());
            assert_ne!(first, second, "each call returns its own owned options");
            let expected = rust();
            assert_eq!(preset_kinds(unsafe { &*first }), preset_kinds(&expected));
            assert!(
                !preset_kinds(&expected).iter().all(Vec::is_empty),
                "the preset registers kinds"
            );
            unsafe { flight_free_gl_render_state_options(first) };
            unsafe { flight_free_gl_render_state_options(second) };
        }
        assert_ne!(
            preset_kinds(&flight_sdk::gl_scene2d_render_preset()),
            preset_kinds(&flight_sdk::gl_scene3d_render_preset())
        );
        unsafe { flight_free_gl_render_state_options(std::ptr::null_mut()) };
    }

    #[test]
    fn creates_owned_gl_scene3d_forward_light_outputs() {
        let lights = unsafe { flight_create_gl_scene_3d_forward_light_list() };
        assert!(!lights.is_null());
        assert_eq!(
            unsafe { flight_get_gl_scene3_dforward_light_list_mesh_count(lights) },
            0
        );
        assert_eq!(
            unsafe { flight_set_gl_scene3_dforward_light_list_mesh_count(lights, 7) },
            7
        );
        assert_eq!(
            unsafe { flight_get_gl_scene3_dforward_light_list_mesh_count(lights) },
            7
        );
        unsafe {
            flight_free_gl_scene3_dforward_light_list(lights);
            flight_free_gl_scene3_dforward_light_list(std::ptr::null_mut());
        }
    }

    fn forged_host() -> *mut FfiSdlGlHostHandle {
        return mint(FFI_SDL_GL_HOST_TOKEN_TAG).cast();
    }

    fn mint(tag: usize) -> *mut std::ffi::c_void {
        return std::ptr::without_provenance_mut(ffi_mint_registry_token(tag).unwrap());
    }

    fn other_family_host() -> *mut FfiSdlGlHostHandle {
        return mint(FFI_SDL_GL_RENDER_STATE_TOKEN_TAG).cast();
    }

    // The node renderer, material renderer and effect kinds a preset registers, each sorted.
    fn preset_kinds(options: &flight_sdk::GlRenderStateOptions) -> [Vec<String>; 3] {
        fn kinds<T>(map: &flight_sdk::KindMap<T>) -> Vec<String> {
            let mut out = Vec::new();
            flight_sdk::get_kind_map_keys(&mut out, map);
            let mut out: Vec<String> = out.iter().map(|kind| return kind.to_string()).collect();
            out.sort();
            return out;
        }
        let nodes = options
            .render_registries
            .node_renderers
            .as_ref()
            .map(kinds)
            .unwrap_or_default();
        return [
            nodes,
            kinds(&options.gl_registries.material_renderers),
            kinds(&options.gl_registries.effects),
        ];
    }
}

#[test]
fn scene_coverage_catalog_copies_and_groups_registrations() {
    let catalog = unsafe { flight_create_empty_scene_coverage_catalog() };
    let kind = std::ffi::CString::new("ExampleNode").unwrap();
    let registry = flight_sdk::RenderRegistryTable::NodeRenderer as u8;
    assert!(unsafe {
        flight_append_scene_coverage_catalog_registration(
            catalog,
            kind.as_ptr(),
            registry,
            c"example".as_ptr(),
            c"first".as_ptr(),
        )
    });
    assert!(unsafe {
        flight_append_scene_coverage_catalog_registration(
            catalog,
            kind.as_ptr(),
            registry,
            c"other".as_ptr(),
            c"second".as_ptr(),
        )
    });
    assert!(!unsafe {
        flight_append_scene_coverage_catalog_registration(
            catalog,
            kind.as_ptr(),
            u8::MAX,
            c"bad".as_ptr(),
            c"bad".as_ptr(),
        )
    });
    drop(kind);
    let entries = unsafe { &*catalog };
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].kind, "ExampleNode");
    assert_eq!(entries[0].registrations.len(), 2);
    assert_eq!(entries[0].registrations[0].module, "example");
    assert_eq!(entries[0].registrations[0].registrar, "first");
    unsafe { flight_free_scene_coverage_catalog(catalog) };
}
