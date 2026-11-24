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
            assert!(unsafe { flight_create_gl_render_state(host, std::ptr::null_mut()) }.is_null());
            assert!(unsafe { flight_create_gl_screen_render_target(host, 4, 4) }.is_null());
            assert!(unsafe { flight_create_gl_scene_2d_render_proxies(host) }.is_null());
            assert!(unsafe { flight_create_gl_render_texture_pool(host) }.is_null());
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
        assert_eq!(crate::count_sdl_gl_objects(), 0);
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

    fn forged_host() -> *mut FfiSdlGlHostHandle {
        return mint(FFI_SDL_GL_HOST_TOKEN_TAG).cast();
    }

    fn mint(tag: usize) -> *mut std::ffi::c_void {
        return std::ptr::without_provenance_mut(ffi_mint_registry_token(tag).unwrap());
    }

    fn other_family_host() -> *mut FfiSdlGlHostHandle {
        return mint(FFI_SDL_GL_RENDER_STATE_TOKEN_TAG).cast();
    }
}
