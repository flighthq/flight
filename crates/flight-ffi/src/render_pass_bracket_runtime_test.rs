use std::cell::RefCell;
use std::ffi::c_void;
use std::future::Future;
use std::ptr::{NonNull, null, null_mut};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Condvar, Mutex, RwLock};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use flight_sdk::entity::contract::get_entity_id;
use flight_sdk::render_wgpu::contract::{
    WgpuRenderPass, WgpuRenderTarget, begin_wgpu_render_pass, create_wgpu_native_device,
    create_wgpu_render_state, create_wgpu_texture_render_target, end_wgpu_render_pass,
    get_wgpu_render_state_runtime,
};

use crate::*;

mod flight_begin_wgpu_render_pass {
    use super::*;

    #[test]
    fn accepts_a_null_clear_as_load() {
        let scene = create_scene();
        let pass = unsafe { flight_begin_wgpu_render_pass(scene.state, &scene.target, null()) };
        assert!(!pass.is_null());
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn contains_a_panic_inside_the_sdk_begin_and_returns_null() {
        let scene = create_scene();
        set_wgpu_render_pass_fault(Some("begin"));
        assert!(scene_begin(&scene).is_null());
        // The SDK begin had pushed its record before the panic; the state keeps that partially
        // opened pass, which refuses later begins, and is released for every other call.
        assert_eq!(scene_record_ids(&scene).len(), 1);
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
        assert!(scene_begin(&scene).is_null());
        end_wgpu_render_pass(WgpuRenderPass {
            state: scene_state_mut(&scene),
            index: 0,
        });
        let pass = scene_begin(&scene);
        assert!(!pass.is_null());
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn issues_exactly_one_handle_to_concurrent_begins_on_one_state() {
        let scene = create_scene();
        let state = scene.state.expose_provenance();
        let target = (&scene.target as *const WgpuRenderTarget).expose_provenance();
        let barrier = Arc::new(Barrier::new(8));
        let begins: Vec<_> = (0..8)
            .map(|_| {
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    let clear = flight_sdk::RenderTargetClear::default();
                    barrier.wait();
                    let pass = unsafe {
                        flight_begin_wgpu_render_pass(
                            std::ptr::with_exposed_provenance_mut(state),
                            std::ptr::with_exposed_provenance(target),
                            &clear,
                        )
                    };
                    return pass.addr();
                })
            })
            .collect();
        let opened: Vec<usize> = begins
            .into_iter()
            .map(|begin| begin.join().unwrap())
            .filter(|pass| *pass != 0)
            .collect();
        assert_eq!(opened.len(), 1, "{opened:?}");
        assert_eq!(scene_record_ids(&scene).len(), 1);
        let pass = std::ptr::without_provenance_mut(opened[0]);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn opens_an_owned_open_handle_naming_the_state_and_its_pushed_record() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        assert!(!pass.is_null());
        let entry = pass_entry(pass);
        assert_eq!(entry.phase, FfiWgpuRenderPassPhase::Open);
        assert_eq!(entry.state, scene.state.addr());
        assert_eq!(entry.state_id, get_entity_id(scene_state(&scene)));
        assert_eq!(entry.index, 0);
        assert_eq!(scene_record_ids(&scene), [entry.record_id]);
        assert_eq!(
            get_wgpu_render_state_open_pass(scene.state),
            Some(pass.addr())
        );
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert!(scene_runtime(&scene).command_encoder.is_some());
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn returns_null_for_a_null_state_or_target_without_touching_the_state() {
        let scene = create_scene();
        let clear = flight_sdk::RenderTargetClear::default();
        assert!(
            unsafe { flight_begin_wgpu_render_pass(null_mut(), &scene.target, &clear) }.is_null()
        );
        assert!(unsafe { flight_begin_wgpu_render_pass(scene.state, null(), &clear) }.is_null());
        assert!(scene_record_ids(&scene).is_empty());
        assert!(scene_runtime(&scene).command_encoder.is_none());
        assert!(scene_runtime(&scene).current_render_target.is_none());
    }

    #[test]
    fn returns_null_for_a_second_begin_on_the_same_state_and_changes_nothing() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        let before = scene_snapshot(&scene);
        assert!(scene_begin(&scene).is_null());
        assert_eq!(scene_snapshot(&scene), before);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn returns_null_while_a_native_pass_is_open_and_leaves_it_untouched() {
        let scene = create_scene();
        let native = begin_wgpu_render_pass(scene_state_mut(&scene), &scene.target, None);
        let index = native.index;
        let before = scene_snapshot(&scene);
        assert!(scene_begin(&scene).is_null());
        assert_eq!(scene_snapshot(&scene), before);
        end_wgpu_render_pass(WgpuRenderPass {
            state: scene_state_mut(&scene),
            index,
        });
        assert!(scene_record_ids(&scene).is_empty());
    }
}

mod flight_render_into_wgpu_render_texture {
    use super::*;

    struct CallbackContext {
        scene: *const Scene,
        calls: usize,
        token: usize,
        drew_before_refused_lifecycle: bool,
        drew_after_refused_lifecycle: bool,
        end_was_refused: bool,
    }

    extern "C" fn render(context: *mut c_void, pass: *mut FfiWgpuRenderPassHandle) {
        let context = unsafe { &mut *context.cast::<CallbackContext>() };
        let scene = unsafe { &*context.scene };
        context.calls += 1;
        context.token = pass.addr();
        assert_eq!(pass_entry(pass).kind, FfiWgpuRenderPassKind::Scoped);
        context.drew_before_refused_lifecycle = scene_render_2d(scene, pass);
        context.end_was_refused = !unsafe { flight_end_wgpu_render_pass(pass) };
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        context.drew_after_refused_lifecycle = scene_render_2d(scene, pass);
    }

    #[test]
    fn lends_the_exact_pass_only_for_the_synchronous_callback() {
        let scene = create_scene();
        let options = flight_sdk::CreateRenderTextureOptions {
            width: 8,
            height: 8,
            ..Default::default()
        };
        let render_texture: flight_sdk::Ref<flight_sdk::Texture2D> =
            Arc::new(RwLock::new(flight_sdk::create_render_texture(&options)));
        let mut context = CallbackContext {
            scene: &scene,
            calls: 0,
            token: 0,
            drew_before_refused_lifecycle: false,
            drew_after_refused_lifecycle: false,
            end_was_refused: false,
        };
        let clear = flight_sdk::RenderTargetClear::default();

        assert!(unsafe {
            flight_render_into_wgpu_render_texture(
                scene.state,
                (&render_texture as *const flight_sdk::Ref<flight_sdk::Texture2D>)
                    .cast_mut()
                    .cast(),
                Some(render),
                (&mut context as *mut CallbackContext).cast(),
                &clear,
            )
        });
        assert_eq!(context.calls, 1);
        assert!(context.drew_before_refused_lifecycle);
        assert!(context.end_was_refused);
        assert!(context.drew_after_refused_lifecycle);
        assert!(
            inspect_wgpu_render_pass(std::ptr::without_provenance_mut(context.token)).is_none()
        );
        assert!(!scene_render_2d(
            &scene,
            std::ptr::without_provenance_mut(context.token)
        ));
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert!(scene_record_ids(&scene).is_empty());
        assert!(flight_sdk::is_wgpu_render_texture_ready(
            scene_state_mut(&scene),
            &render_texture.read().unwrap()
        ));
    }

    #[test]
    fn rejects_a_null_callback_without_realizing_the_texture() {
        let scene = create_scene();
        let options = flight_sdk::CreateRenderTextureOptions {
            width: 8,
            height: 8,
            ..Default::default()
        };
        let render_texture: flight_sdk::Ref<flight_sdk::Texture2D> =
            Arc::new(RwLock::new(flight_sdk::create_render_texture(&options)));
        let clear = flight_sdk::RenderTargetClear::default();

        assert!(!unsafe {
            flight_render_into_wgpu_render_texture(
                scene.state,
                (&render_texture as *const flight_sdk::Ref<flight_sdk::Texture2D>)
                    .cast_mut()
                    .cast(),
                None,
                null_mut(),
                &clear,
            )
        });
        assert!(scene_record_ids(&scene).is_empty());
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
    }
}

mod flight_with_wgpu_render_textures {
    use super::*;

    struct CallbackContext {
        scene: *const Scene,
        pool: *mut flight_sdk::WgpuRenderTexturePool,
        descriptors: *const FfiWgpuRenderTextureDescriptorList,
        descriptor: *const flight_sdk::RenderTargetDescriptor,
        calls: usize,
        callback_result: bool,
        leak_pass: bool,
        leaked_pass: usize,
        retained_texture: *mut c_void,
        cleared: bool,
        nested_refused: bool,
        teardown_refused: bool,
        other_thread_refused: bool,
        callback_scope_active: bool,
        state_scope_survived: bool,
        pool_scope_survived: bool,
        released_on_callback_thread: bool,
        recycled_on_callback_thread: bool,
    }

    extern "C" fn inspect_leases(
        context: *mut c_void,
        leases: *mut FfiWgpuRenderTextureLeaseList,
    ) -> bool {
        let context = unsafe { &mut *context.cast::<CallbackContext>() };
        let scene = unsafe { &*context.scene };
        context.calls += 1;
        assert_eq!(
            unsafe { flight_get_wgpu_render_texture_lease_list_len(leases) },
            2
        );
        let first = unsafe { flight_get_wgpu_render_texture_lease_list_item(leases, 0) };
        let second = unsafe { flight_get_wgpu_render_texture_lease_list_item(leases, 1) };
        assert!(!first.is_null() && !second.is_null());
        let device = &scene_state(scene).device;
        context.cleared = unsafe {
            flight_clear_wgpu_render_texture(device, scene.state, context.pool, first.cast())
        };
        context.nested_refused = !unsafe {
            flight_with_wgpu_render_textures(
                scene.state,
                context.pool,
                context.descriptors,
                Some(inspect_leases),
                context as *mut CallbackContext as *mut c_void,
            )
        };
        let state_claim = ffi_claim_wgpu_render_state(scene.state, true);
        let pool_claim = ffi_claim_wgpu_render_texture_pool(context.pool);
        context.callback_scope_active = ffi_is_wgpu_scoped_state(scene.state.addr())
            && ffi_is_wgpu_scoped_render_texture_pool(context.pool.addr())
            && state_claim.is_some()
            && pool_claim.is_some();
        drop(pool_claim);
        drop(state_claim);
        unsafe { flight_release_wgpu_render_texture(scene.state, context.pool, first.cast()) };
        context.released_on_callback_thread = unsafe { &*context.pool }.leased.len() == 1;
        if !context.released_on_callback_thread {
            unsafe {
                flight_free_texture2_d_ref(first);
                flight_free_texture2_d_ref(second);
                flight_free_wgpu_render_texture_lease_list(leases);
            }
            return false;
        }
        let recycled = unsafe {
            flight_acquire_wgpu_render_texture(scene.state, context.pool, context.descriptor)
        };
        assert!(!recycled.is_null());
        context.recycled_on_callback_thread = Arc::ptr_eq(unsafe { &*first }, unsafe {
            &*recycled.cast::<flight_sdk::Ref<flight_sdk::Texture2D>>()
        });
        unsafe {
            flight_release_wgpu_render_texture(scene.state, context.pool, recycled);
            flight_free_texture2_d_ref(recycled.cast());
        }
        assert_eq!(unsafe { &*context.pool }.leased.len(), 1);

        context.state_scope_survived = ffi_is_wgpu_scoped_state(scene.state.addr());
        context.pool_scope_survived = ffi_is_wgpu_scoped_render_texture_pool(context.pool.addr());
        unsafe { flight_destroy_wgpu_render_texture_pool(scene.state, context.pool) };
        context.teardown_refused = !unsafe { &*context.pool }.destroyed;
        unsafe {
            flight_submit_wgpu_frame(scene.state);
            flight_free_wgpu_render_state(scene.state);
        }

        let state_address = scene.state.expose_provenance();
        let pool_address = context.pool.expose_provenance();
        let descriptor_address = context.descriptor.expose_provenance();
        context.other_thread_refused = std::thread::spawn(move || {
            let state = std::ptr::with_exposed_provenance(state_address);
            let pool = std::ptr::with_exposed_provenance_mut(pool_address);
            let descriptor = std::ptr::with_exposed_provenance(descriptor_address);
            return unsafe { flight_acquire_wgpu_render_texture(state, pool, descriptor) }
                .is_null()
                && ffi_claim_wgpu_render_texture_pool(pool).is_none();
        })
        .join()
        .unwrap();

        if context.leak_pass {
            let pass = unsafe {
                flight_begin_wgpu_render_pass(scene.state, &scene.target, std::ptr::null())
            };
            assert!(!pass.is_null());
            context.leaked_pass = pass.addr();
        }
        context.retained_texture = first.cast();
        unsafe {
            flight_free_texture2_d_ref(second);
            flight_free_wgpu_render_texture_lease_list(leases);
        }
        return context.callback_result;
    }

    #[test]
    fn lends_owned_texture_handles_and_scopes_state_and_pool_reentry() {
        let scene = create_scene();
        let pool = unsafe { flight_create_wgpu_render_texture_pool() };
        let descriptor = unsafe { flight_create_render_target_descriptor() };
        let descriptors = unsafe { flight_create_wgpu_render_texture_descriptor_list() };
        assert!(!pool.is_null() && !descriptor.is_null() && !descriptors.is_null());
        unsafe {
            flight_set_render_target_descriptor_width(descriptor, 6.0);
            flight_set_render_target_descriptor_height(descriptor, 4.0);
        }
        assert!(unsafe {
            flight_append_wgpu_render_texture_descriptor_list(descriptors, descriptor)
        });
        assert!(unsafe {
            flight_append_wgpu_render_texture_descriptor_list(descriptors, descriptor)
        });
        let mut context = CallbackContext {
            scene: &scene,
            pool,
            descriptors,
            descriptor,
            calls: 0,
            callback_result: false,
            leak_pass: false,
            leaked_pass: 0,
            retained_texture: null_mut(),
            cleared: false,
            nested_refused: false,
            teardown_refused: false,
            other_thread_refused: false,
            callback_scope_active: false,
            state_scope_survived: false,
            pool_scope_survived: false,
            released_on_callback_thread: false,
            recycled_on_callback_thread: false,
        };

        assert!(!unsafe {
            flight_with_wgpu_render_textures(
                scene.state,
                pool,
                descriptors,
                Some(inspect_leases),
                (&mut context as *mut CallbackContext).cast(),
            )
        });
        assert_eq!(context.calls, 1);
        // This fixture borrows a Rust field directly. A host-backed ABI only accepts the
        // device token, exercised by the strict C headless render test.
        assert_eq!(
            context.cleared,
            !cfg!(any(
                feature = "host-headless",
                feature = "host-sdl",
                feature = "host-winit",
                feature = "caller-wgpu",
                feature = "native-loop"
            ))
        );
        assert!(context.nested_refused);
        assert!(context.teardown_refused);
        assert!(context.other_thread_refused);
        assert!(context.callback_scope_active);
        assert!(context.state_scope_survived);
        assert!(context.pool_scope_survived);
        assert!(context.released_on_callback_thread);
        assert!(context.recycled_on_callback_thread);
        assert_eq!(unsafe { &*pool }.leased.len(), 0);
        assert_eq!(unsafe { &*pool }.free.len(), 2);
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert!(ffi_wgpu_render_texture_pools().is_empty());
        let retained = context.retained_texture;
        unsafe { flight_release_wgpu_render_texture(scene.state, pool, retained) };
        assert_eq!(unsafe { &*pool }.free.len(), 2);
        unsafe { flight_free_texture2_d_ref(retained.cast()) };

        context.callback_result = true;
        context.retained_texture = null_mut();
        assert!(unsafe {
            flight_with_wgpu_render_textures(
                scene.state,
                pool,
                descriptors,
                Some(inspect_leases),
                (&mut context as *mut CallbackContext).cast(),
            )
        });
        assert_eq!(context.calls, 2);
        assert_eq!(unsafe { &*pool }.leased.len(), 0);
        unsafe { flight_free_texture2_d_ref(context.retained_texture.cast()) };

        context.leak_pass = true;
        context.retained_texture = null_mut();
        assert!(!unsafe {
            flight_with_wgpu_render_textures(
                scene.state,
                pool,
                descriptors,
                Some(inspect_leases),
                (&mut context as *mut CallbackContext).cast(),
            )
        });
        assert_eq!(context.calls, 3);
        assert_ne!(context.leaked_pass, 0);
        let leaked = std::ptr::without_provenance_mut(context.leaked_pass);
        assert_eq!(inspect_wgpu_render_pass(leaked), None);
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
        unsafe { flight_free_texture2_d_ref(context.retained_texture.cast()) };

        assert!(!unsafe {
            flight_with_wgpu_render_textures(
                scene.state,
                pool,
                descriptors,
                None,
                (&mut context as *mut CallbackContext).cast(),
            )
        });
        assert_eq!(context.calls, 3);
        unsafe {
            flight_destroy_wgpu_render_texture_pool(scene.state, pool);
            flight_free_wgpu_render_texture_pool(pool);
            flight_free_wgpu_render_texture_descriptor_list(descriptors);
            flight_free_render_target_descriptor(descriptor);
        }
    }
}

mod flight_destroy_wgpu_scene_2d_render {
    use super::*;

    #[test]
    fn leaves_the_proxies_untouched_while_a_pass_borrows_the_state() {
        let scene = create_scene();
        let proxies = scene_proxies_ptr(&scene);
        let pass = scene_begin(&scene);
        assert!(!unsafe { &*scene.proxies }.by_uid.is_empty());
        unsafe { flight_destroy_wgpu_scene_2d_render(scene.state, proxies) };
        assert!(!unsafe { &*scene.proxies }.by_uid.is_empty());
        unsafe { flight_destroy_wgpu_scene_2d_render(null_mut(), proxies) };
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        unsafe { flight_destroy_wgpu_scene_2d_render(scene.state, proxies) };
        assert!(unsafe { &*scene.proxies }.by_uid.is_empty());
    }
}

mod flight_end_wgpu_render_pass {
    use super::*;

    #[test]
    fn contains_a_panic_inside_the_sdk_end_and_leaves_the_handle_stale() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        set_wgpu_render_pass_fault(Some("end"));
        assert!(!unsafe { flight_end_wgpu_render_pass(pass) });
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Stale);
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
        assert!(!unsafe { flight_end_wgpu_render_pass(pass) });
        assert!(!scene_render_2d(&scene, pass));
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(inspect_wgpu_render_pass(pass), None);
        // The fault fired before the SDK end ran, so its record is still open natively.
        assert_eq!(scene_record_ids(&scene).len(), 1);
        end_wgpu_render_pass(WgpuRenderPass {
            state: scene_state_mut(&scene),
            index: 0,
        });
    }

    #[test]
    fn ends_once_and_leaves_an_ended_tombstone_for_the_one_free() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        assert!(scene_record_ids(&scene).is_empty());
        assert!(scene_runtime(&scene).command_encoder.is_none());
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Ended);
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
        assert!(!unsafe { flight_end_wgpu_render_pass(pass) });
        assert!(!scene_render_2d(&scene, pass));
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Ended);
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(inspect_wgpu_render_pass(pass), None);
        let next = scene_begin(&scene);
        assert!(!next.is_null());
        assert!(unsafe { flight_end_wgpu_render_pass(next) });
        unsafe { flight_free_wgpu_render_pass_handle(next) };
    }

    #[test]
    fn returns_false_for_a_null_handle() {
        assert!(!unsafe { flight_end_wgpu_render_pass(null_mut()) });
    }

    #[test]
    fn validates_state_identity_before_any_pass_stack_inspection() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        take_wgpu_render_pass_validation_trace();
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        assert_eq!(
            take_wgpu_render_pass_validation_trace(),
            ["state_id", "pass_stack", "record_id", "top"]
        );
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn waits_below_a_native_inner_pass_then_ends_after_it_closes() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        let outer = pass_entry(pass).record_id;
        let inner = begin_wgpu_render_pass(scene_state_mut(&scene), &scene.target, None).index;
        let nested = scene_record_ids(&scene);
        assert!(!unsafe { flight_end_wgpu_render_pass(pass) });
        assert!(!scene_render_2d(&scene, pass));
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Open);
        assert_eq!(scene_record_ids(&scene), nested);
        end_wgpu_render_pass(WgpuRenderPass {
            state: scene_state_mut(&scene),
            index: inner,
        });
        assert_eq!(scene_record_ids(&scene), [outer]);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        assert!(scene_record_ids(&scene).is_empty());
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }
}

mod flight_free_wgpu_render_pass_handle {
    use super::*;

    #[test]
    fn contains_a_panic_inside_the_sdk_end_and_still_releases_the_handle() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        set_wgpu_render_pass_fault(Some("end"));
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(inspect_wgpu_render_pass(pass), None);
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
        end_wgpu_render_pass(WgpuRenderPass {
            state: scene_state_mut(&scene),
            index: 0,
        });
    }

    #[test]
    fn ends_an_open_top_pass_submitting_its_frame_before_releasing_it() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        assert!(scene_runtime(&scene).command_encoder.is_some());
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(inspect_wgpu_render_pass(pass), None);
        assert!(scene_record_ids(&scene).is_empty());
        assert!(scene_runtime(&scene).command_encoder.is_none());
        assert!(scene_runtime(&scene).render_pass.is_none());
        assert!(scene_runtime(&scene).current_render_target.is_none());
        let next = scene_begin(&scene);
        assert!(!next.is_null());
        unsafe { flight_free_wgpu_render_pass_handle(next) };
    }

    #[test]
    fn ignores_a_null_handle() {
        unsafe { flight_free_wgpu_render_pass_handle(null_mut()) };
    }

    #[test]
    fn ignores_a_second_free_and_pointers_that_are_not_pass_handles() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        let next = scene_begin(&scene);
        assert!(!next.is_null());
        // Tokens are odd, so the even neighbour of a live token is never one.
        let foreign = [
            pass,
            scene_source_ptr(&scene)
                .cast_mut()
                .cast::<FfiWgpuRenderPassHandle>(),
            scene.state.cast::<FfiWgpuRenderPassHandle>(),
            NonNull::<FfiWgpuRenderPassHandle>::dangling().as_ptr(),
            std::ptr::without_provenance_mut(next.addr() + 1),
            std::ptr::without_provenance_mut(usize::MAX - 1),
        ];
        for handle in foreign {
            assert!(!scene_render_2d(&scene, handle));
            assert!(!unsafe { flight_end_wgpu_render_pass(handle) });
            unsafe { flight_free_wgpu_render_pass_handle(handle) };
        }
        assert_eq!(pass_entry(next).phase, FfiWgpuRenderPassPhase::Open);
        assert_eq!(scene_record_ids(&scene).len(), 1);
        assert!(unsafe { flight_end_wgpu_render_pass(next) });
        unsafe { flight_free_wgpu_render_pass_handle(next) };
    }

    // The draw is held inside its submit, so the handle is provably Busy when free runs. Free's
    // hook, which runs after free's registry decision, lets the draw finish before free acts on
    // that decision: a free that decided on one lock and claimed on another would find the
    // handle Open again and end it.
    #[test]
    fn leaves_a_handle_busy_in_a_draw_open_and_reusable_after_the_draw_finishes() {
        let _exclusive = CONCURRENT_DRAWS_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let scene = create_scene_with(&CONCURRENT_RENDERER);
        let pass = scene_begin(&scene);
        let token = pass.addr();
        let (handle, proxies, source) = (
            pass.addr(),
            scene_proxies_ptr(&scene).expose_provenance(),
            scene_source_ptr(&scene).expose_provenance(),
        );
        hold_concurrent_draws();
        let drawer = std::thread::spawn(move || {
            return unsafe {
                flight_render_wgpu_scene2d(
                    std::ptr::without_provenance_mut(handle),
                    std::ptr::with_exposed_provenance_mut(proxies),
                    std::ptr::with_exposed_provenance(source),
                    null(),
                )
            };
        });
        wait_for_held_concurrent_draw();
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Busy);
        let drawer = Arc::new(Mutex::new(Some(drawer)));
        let hooked = drawer.clone();
        set_wgpu_render_pass_hook(
            "free",
            Box::new(move || finish_held_concurrent_draw(&hooked)),
        );
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        finish_held_concurrent_draw(&drawer);
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Open);
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), Some(token));
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert_eq!(scene_record_ids(&scene).len(), 1);
        assert!(scene_render_2d(&scene, pass));
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(inspect_wgpu_render_pass(pass), None);
        assert!(scene_record_ids(&scene).is_empty());
    }
}

mod flight_prepare_wgpu_scene_2d_render {
    use super::*;

    #[test]
    fn refuses_a_state_a_pass_borrows_or_another_call_holds() {
        let scene = create_scene();
        let proxies = scene_proxies_ptr(&scene);
        let source = scene_source_ptr(&scene);
        assert!(unsafe { flight_prepare_wgpu_scene_2d_render(scene.state, proxies, source) });
        assert!(!unsafe { flight_prepare_wgpu_scene_2d_render(null_mut(), proxies, source) });
        let pass = scene_begin(&scene);
        assert!(!unsafe { flight_prepare_wgpu_scene_2d_render(scene.state, proxies, source) });
        set_probe(Probe::CrossThread(CrossThreadCall {
            state: scene.state.expose_provenance(),
            pass: pass.addr(),
            target: (&scene.target as *const WgpuRenderTarget).expose_provenance(),
            proxies: proxies.expose_provenance(),
            source: source.expose_provenance(),
        }));
        assert!(scene_render_2d(&scene, pass));
        assert_eq!(
            take_cross_thread(),
            Some(CrossThread {
                begin_null: true,
                render: false,
                end: false,
                prepare: false,
                still_busy: true,
            })
        );
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert!(unsafe { flight_prepare_wgpu_scene_2d_render(scene.state, proxies, source) });
    }
}

mod flight_render_wgpu_scene2d {
    use super::*;

    #[test]
    fn balances_a_native_nested_pass_back_to_the_original_top_record() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        let original = pass_entry(pass).record_id;
        set_probe(Probe::Nest(scene.target.clone()));
        assert!(scene_render_2d(&scene, pass));
        assert_eq!(take_probe_calls(), 1);
        assert_eq!(take_nested_depth(), 2);
        assert_eq!(scene_record_ids(&scene), [original]);
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Open);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn contains_a_panic_inside_the_draw_and_keeps_the_pass_open_for_reuse() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        set_probe(Probe::Panic);
        assert!(!scene_render_2d(&scene, pass));
        assert_eq!(take_probe_calls(), 1);
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Open);
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert_eq!(scene_record_ids(&scene).len(), 1);
        set_probe(Probe::Count);
        assert!(scene_render_2d(&scene, pass));
        assert_eq!(take_probe_calls(), 1);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        assert!(scene_record_ids(&scene).is_empty());
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn draws_through_an_open_top_pass_and_returns_to_open() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        set_probe(Probe::Count);
        assert!(scene_render_2d(&scene, pass));
        assert_eq!(take_probe_calls(), 1);
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Open);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn rejects_same_handle_reentry_while_busy_and_completes_the_outer_call() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        set_probe(Probe::Reenter(pass));
        assert!(scene_render_2d(&scene, pass));
        assert_eq!(
            take_reentry(),
            Some(Reentry {
                phase: FfiWgpuRenderPassPhase::Busy,
                render: false,
                end: false,
                freed_phase: Some(FfiWgpuRenderPassPhase::Busy)
            })
        );
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Open);
        assert_eq!(scene_record_ids(&scene).len(), 1);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn refuses_draw_end_and_free_while_another_call_holds_the_state() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        set_probe(Probe::Count);
        let held = ffi_claim_wgpu_render_state(scene.state, false).expect("an unclaimed state");
        let before = scene_snapshot(&scene);
        assert!(!scene_render_2d(&scene, pass));
        assert!(!unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(take_probe_calls(), 0);
        assert_eq!(scene_snapshot(&scene), before);
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Open);
        drop(held);
        assert!(scene_render_2d(&scene, pass));
        assert_eq!(take_probe_calls(), 1);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(inspect_wgpu_render_pass(pass), None);
    }

    #[test]
    fn returns_false_for_a_null_required_argument_without_changing_the_pass() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        set_probe(Probe::Count);
        let before = scene_snapshot(&scene);
        let proxies = scene_proxies_ptr(&scene);
        let source = scene_source_ptr(&scene);
        assert!(!unsafe { flight_render_wgpu_scene2d(null_mut(), proxies, source, null()) });
        assert!(!unsafe { flight_render_wgpu_scene2d(pass, null_mut(), source, null()) });
        assert!(!unsafe { flight_render_wgpu_scene2d(pass, proxies, null(), null()) });
        assert_eq!(take_probe_calls(), 0);
        assert_eq!(scene_snapshot(&scene), before);
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Open);
        let transform = flight_sdk::create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        assert!(unsafe { flight_render_wgpu_scene2d(pass, proxies, source, &transform) });
        assert_eq!(take_probe_calls(), 1);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
    }

    #[test]
    fn serializes_concurrent_draws_and_a_racing_free_on_one_handle() {
        let _exclusive = CONCURRENT_DRAWS_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let scene = create_scene_with(&CONCURRENT_RENDERER);
        let pass = scene_begin(&scene);
        CONCURRENT_ACTIVE.store(0, Ordering::SeqCst);
        CONCURRENT_MAX.store(0, Ordering::SeqCst);
        CONCURRENT_DRAWS.store(0, Ordering::SeqCst);
        let (handle, proxies, source) = (
            pass.addr(),
            scene_proxies_ptr(&scene).expose_provenance(),
            scene_source_ptr(&scene).expose_provenance(),
        );
        let barrier = Arc::new(Barrier::new(9));
        let drawers: Vec<_> = (0..8)
            .map(|_| {
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    let mut drawn = 0;
                    for _ in 0..40 {
                        let pass = std::ptr::without_provenance_mut(handle);
                        if unsafe {
                            flight_render_wgpu_scene2d(
                                pass,
                                std::ptr::with_exposed_provenance_mut(proxies),
                                std::ptr::with_exposed_provenance(source),
                                null(),
                            )
                        } {
                            drawn += 1;
                        }
                    }
                    return drawn;
                })
            })
            .collect();
        barrier.wait();
        std::thread::sleep(Duration::from_millis(20));
        let mut freed = false;
        while !freed {
            unsafe { flight_free_wgpu_render_pass_handle(pass) };
            freed = inspect_wgpu_render_pass(pass).is_none();
        }
        let drawn: usize = drawers
            .into_iter()
            .map(|drawer| drawer.join().unwrap())
            .sum();
        assert_eq!(
            CONCURRENT_MAX.load(Ordering::SeqCst),
            1,
            "two draws overlapped"
        );
        assert_eq!(CONCURRENT_DRAWS.load(Ordering::SeqCst), drawn);
        assert!(drawn > 0);
        assert!(scene_record_ids(&scene).is_empty());
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
        assert!(!scene_render_2d(&scene, pass));
        assert!(!unsafe { flight_end_wgpu_render_pass(pass) });
    }
}

mod flight_with_wgpu_frame_borrow {
    use super::*;

    struct CallbackContext {
        owner: *mut flight_sdk::WgpuRenderState,
        expected_borrower: *mut flight_sdk::WgpuRenderState,
        target: *const WgpuRenderTarget,
        calls: usize,
        leaked_pass: usize,
        leak_pass: bool,
        nested_refused: bool,
        owner_refused: bool,
        other_thread_refused: bool,
        submit_refused: bool,
    }

    extern "C" fn no_op_callback(
        _context: *mut c_void,
        _borrower: *mut flight_sdk::WgpuRenderState,
    ) -> bool {
        return true;
    }

    extern "C" fn use_borrower(
        context: *mut c_void,
        borrower: *mut flight_sdk::WgpuRenderState,
    ) -> bool {
        let context = unsafe { &mut *context.cast::<CallbackContext>() };
        assert_eq!(borrower, context.expected_borrower);
        context.calls += 1;

        let owner_texture = unsafe { flight_create_wgpu_texture_handle(context.owner, 1, 1, -1) };
        context.owner_refused = owner_texture.is_null();
        if !owner_texture.is_null() {
            unsafe { flight_free_wgpu_texture_handle(owner_texture) };
        }

        let borrower_address = borrower.expose_provenance();
        context.other_thread_refused = std::thread::spawn(move || {
            let texture = unsafe {
                flight_create_wgpu_texture_handle(
                    std::ptr::with_exposed_provenance_mut(borrower_address),
                    1,
                    1,
                    -1,
                )
            };
            if !texture.is_null() {
                unsafe { flight_free_wgpu_texture_handle(texture) };
            }
            return texture.is_null();
        })
        .join()
        .unwrap();

        context.nested_refused = !unsafe {
            flight_with_wgpu_frame_borrow(borrower, context.owner, Some(no_op_callback), null_mut())
        };

        let serial = unsafe { get_wgpu_render_state_runtime(&*borrower) }.command_encoder_serial;
        unsafe { flight_submit_wgpu_frame(borrower) };
        context.submit_refused = unsafe {
            let runtime = get_wgpu_render_state_runtime(&*borrower);
            runtime.command_encoder.is_some() && runtime.command_encoder_serial == serial
        };

        unsafe { flight_free_wgpu_render_state(borrower) };
        let pass = unsafe { flight_begin_wgpu_render_pass(borrower, context.target, null()) };
        assert!(
            !pass.is_null(),
            "the scoped borrower remained alive and callable"
        );
        if context.leak_pass {
            context.leaked_pass = pass.addr();
        } else {
            assert!(unsafe { flight_end_wgpu_render_pass(pass) });
            unsafe { flight_free_wgpu_render_pass_handle(pass) };
        }
        return true;
    }

    #[test]
    fn lends_only_the_borrower_to_the_synchronous_callback() {
        let scene = create_scene();
        let borrower = create_borrower(&scene);
        let mut context = CallbackContext {
            owner: scene.state,
            expected_borrower: borrower,
            target: &scene.target,
            calls: 0,
            leaked_pass: 0,
            leak_pass: false,
            nested_refused: false,
            owner_refused: false,
            other_thread_refused: false,
            submit_refused: false,
        };
        assert!(unsafe {
            flight_with_wgpu_frame_borrow(
                scene.state,
                borrower,
                Some(use_borrower),
                (&mut context as *mut CallbackContext).cast(),
            )
        });
        assert_eq!(context.calls, 1);
        assert!(context.nested_refused);
        assert!(context.owner_refused);
        assert!(context.other_thread_refused);
        assert!(context.submit_refused);
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert!(!is_wgpu_render_state_claimed(borrower));
        assert_eq!(get_wgpu_render_state_open_pass(borrower), None);
        unsafe { flight_free_wgpu_render_state(borrower) };
    }

    #[test]
    fn closes_a_callback_leaked_pass_and_reports_failure() {
        let scene = create_scene();
        let borrower = create_borrower(&scene);
        let mut context = CallbackContext {
            owner: scene.state,
            expected_borrower: borrower,
            target: &scene.target,
            calls: 0,
            leaked_pass: 0,
            leak_pass: true,
            nested_refused: false,
            owner_refused: false,
            other_thread_refused: false,
            submit_refused: false,
        };
        assert!(!unsafe {
            flight_with_wgpu_frame_borrow(
                scene.state,
                borrower,
                Some(use_borrower),
                (&mut context as *mut CallbackContext).cast(),
            )
        });
        let leaked: *mut FfiWgpuRenderPassHandle =
            std::ptr::without_provenance_mut(context.leaked_pass);
        assert!(!leaked.is_null());
        assert_eq!(inspect_wgpu_render_pass(leaked), None);
        assert_eq!(get_wgpu_render_state_open_pass(borrower), None);
        assert!(
            unsafe { get_wgpu_render_state_runtime(&*borrower) }
                .pass_stack
                .is_empty()
        );
        assert!(!is_wgpu_render_state_claimed(scene.state));
        assert!(!is_wgpu_render_state_claimed(borrower));
        unsafe { flight_free_wgpu_render_state(borrower) };
    }

    fn create_borrower(scene: &Scene) -> *mut flight_sdk::WgpuRenderState {
        let flight_sdk::WgpuOffscreenRenderStateResult::Ok(result) =
            flight_sdk::create_wgpu_offscreen_render_state(scene_state(scene))
        else {
            panic!("the noop device stays live");
        };
        return Box::into_raw(Box::new(result.state));
    }
}

mod registry_poisoning {
    use super::*;

    #[test]
    fn recovers_the_registry_and_keeps_every_operation_working() {
        poison_wgpu_render_passes();
        assert!(is_wgpu_render_pass_registry_poisoned());
        let scene = create_scene();
        let pass = scene_begin(&scene);
        assert!(!pass.is_null());
        assert!(scene_begin(&scene).is_null());
        set_probe(Probe::Count);
        assert!(scene_render_2d(&scene, pass));
        assert_eq!(take_probe_calls(), 1);
        assert!(unsafe { flight_end_wgpu_render_pass(pass) });
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert_eq!(inspect_wgpu_render_pass(pass), None);
        assert!(!is_wgpu_render_state_claimed(scene.state));
    }
}

mod released_token_reuse {
    use super::*;

    #[test]
    fn never_lets_a_released_handle_act_on_a_later_pass_on_the_same_state() {
        let scene = create_scene();
        let first = scene_begin(&scene);
        unsafe { flight_free_wgpu_render_pass_handle(first) };
        let second = scene_begin(&scene);
        assert!(!second.is_null());
        assert_ne!(second, first);
        set_probe(Probe::Count);
        assert!(!scene_render_2d(&scene, first));
        assert!(!unsafe { flight_end_wgpu_render_pass(first) });
        unsafe { flight_free_wgpu_render_pass_handle(first) };
        assert_eq!(take_probe_calls(), 0);
        assert_eq!(pass_entry(second).phase, FfiWgpuRenderPassPhase::Open);
        assert_eq!(scene_record_ids(&scene), [pass_entry(second).record_id]);
        assert!(scene_render_2d(&scene, second));
        assert!(unsafe { flight_end_wgpu_render_pass(second) });
        unsafe { flight_free_wgpu_render_pass_handle(second) };
    }
}

mod same_address_state_replacement {
    use super::*;

    #[test]
    fn rejects_the_old_handle_by_state_id_before_reading_the_replacement_pass_stack() {
        for operation in [Operation::Render, Operation::End, Operation::Free] {
            let scene = create_scene();
            let pass = scene_begin(&scene);
            let old = pass_entry(pass);
            let target = scene_replace_state(&scene);
            assert_ne!(get_entity_id(scene_state(&scene)), old.state_id);
            // The replacement has its own pass at the old index, so only the state identity
            // separates it from the original.
            let replacement = begin_wgpu_render_pass(scene_state_mut(&scene), &target, None).index;
            assert_eq!(replacement, old.index);
            let replaced = scene_snapshot(&scene);
            set_probe(Probe::Count);
            take_wgpu_render_pass_validation_trace();
            match operation {
                Operation::Render => assert!(!scene_render_2d(&scene, pass)),
                Operation::End => assert!(!unsafe { flight_end_wgpu_render_pass(pass) }),
                Operation::Free => unsafe { flight_free_wgpu_render_pass_handle(pass) },
            }
            assert_eq!(
                take_wgpu_render_pass_validation_trace(),
                ["state_id"],
                "{operation:?}"
            );
            assert_eq!(take_probe_calls(), 0);
            assert_eq!(scene_snapshot(&scene), replaced, "{operation:?}");
            assert_eq!(get_wgpu_render_state_open_pass(scene.state), None);
            if operation != Operation::Free {
                assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Stale);
                unsafe { flight_free_wgpu_render_pass_handle(pass) };
                assert_eq!(take_wgpu_render_pass_validation_trace(), Vec::<&str>::new());
            }
            assert_eq!(inspect_wgpu_render_pass(pass), None);
            end_wgpu_render_pass(WgpuRenderPass {
                state: scene_state_mut(&scene),
                index: replacement,
            });
        }
    }

    #[test]
    fn releases_a_stale_open_bracket_when_the_replacement_begins_through_the_handle_api() {
        let scene = create_scene();
        let pass = scene_begin(&scene);
        let target = scene_replace_state(&scene);
        let clear = flight_sdk::RenderTargetClear::default();
        let next = unsafe { flight_begin_wgpu_render_pass(scene.state, &target, &clear) };
        assert!(!next.is_null());
        assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Stale);
        assert_eq!(
            get_wgpu_render_state_open_pass(scene.state),
            Some(next.addr())
        );
        unsafe { flight_free_wgpu_render_pass_handle(pass) };
        assert!(unsafe { flight_end_wgpu_render_pass(next) });
        unsafe { flight_free_wgpu_render_pass_handle(next) };
    }
}

mod same_index_record_replacement {
    use super::*;

    #[test]
    fn makes_a_stale_handle_that_never_draws_ends_or_pops_the_replacement() {
        for operation in [Operation::Render, Operation::End, Operation::Free] {
            let scene = create_scene();
            let pass = scene_begin(&scene);
            let original = pass_entry(pass).record_id;
            end_wgpu_render_pass(WgpuRenderPass {
                state: scene_state_mut(&scene),
                index: 0,
            });
            let replacement =
                begin_wgpu_render_pass(scene_state_mut(&scene), &scene.target, None).index;
            assert_eq!(replacement, 0);
            let replaced = scene_record_ids(&scene);
            assert_ne!(replaced, [original]);
            set_probe(Probe::Count);
            take_wgpu_render_pass_validation_trace();
            match operation {
                Operation::Render => assert!(!scene_render_2d(&scene, pass)),
                Operation::End => assert!(!unsafe { flight_end_wgpu_render_pass(pass) }),
                Operation::Free => unsafe { flight_free_wgpu_render_pass_handle(pass) },
            }
            assert_eq!(
                take_wgpu_render_pass_validation_trace(),
                ["state_id", "pass_stack", "record_id"]
            );
            assert_eq!(take_probe_calls(), 0);
            assert_eq!(scene_record_ids(&scene), replaced, "{operation:?}");
            if operation != Operation::Free {
                assert_eq!(pass_entry(pass).phase, FfiWgpuRenderPassPhase::Stale);
                assert!(!unsafe { flight_end_wgpu_render_pass(pass) });
                assert!(!scene_render_2d(&scene, pass));
                unsafe { flight_free_wgpu_render_pass_handle(pass) };
                assert_eq!(scene_record_ids(&scene), replaced);
            }
            assert_eq!(inspect_wgpu_render_pass(pass), None);
            end_wgpu_render_pass(WgpuRenderPass {
                state: scene_state_mut(&scene),
                index: 0,
            });
        }
    }
}

// Whether the next concurrent draw waits inside its submit, whether one is waiting there, and
// whether it may go on.
struct ConcurrentHold {
    armed: bool,
    entered: bool,
    released: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct CrossThread {
    begin_null: bool,
    render: bool,
    end: bool,
    prepare: bool,
    still_busy: bool,
}

// The addresses a draw hands to another thread so it can call into the bracket while the draw
// holds the state.
#[derive(Clone, Copy)]
struct CrossThreadCall {
    state: usize,
    pass: usize,
    target: usize,
    proxies: usize,
    source: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operation {
    Render,
    End,
    Free,
}

enum Probe {
    Count,
    CrossThread(CrossThreadCall),
    Nest(WgpuRenderTarget),
    Panic,
    Reenter(*mut FfiWgpuRenderPassHandle),
}

#[derive(Debug, PartialEq, Eq)]
struct Reentry {
    phase: FfiWgpuRenderPassPhase,
    render: bool,
    end: bool,
    freed_phase: Option<FfiWgpuRenderPassPhase>,
}

// A heap render state on wgpu's noop backend with a texture target, a display object drawn by the
// given renderer, the FlightNode handle a C caller would hold for it, and its proxies. The state
// lives behind one raw pointer every access derives from, as a C caller's would, so the FFI handle
// and the test's native calls never hold competing borrows.
struct Scene {
    state: *mut flight_sdk::WgpuRenderState,
    target: WgpuRenderTarget,
    proxies: *mut WgpuProxies,
    source: flight_sdk::NodeRef,
    source_handle: Box<FlightNode>,
}

fn create_scene() -> Scene {
    return create_scene_with(&PROBE_RENDERER);
}

fn create_scene_with(
    renderer: &'static flight_sdk::NodeRenderer<flight_sdk::WgpuRenderState>,
) -> Scene {
    take_probe_calls();
    take_wgpu_render_pass_validation_trace();
    set_wgpu_render_pass_fault(None);
    let state = Box::into_raw(Box::new(noop_render_state(renderer)));
    let target = create_texture_target(unsafe { &*state });
    let source: flight_sdk::NodeRef = flight_sdk::create_display_object();
    let proxies = Box::into_raw(Box::new(WgpuProxies::default()));
    flight_sdk::prepare_scene_2d_render(unsafe { &mut *state }, unsafe { &mut *proxies }, &source);
    let source_handle = Box::new(ffi_node_from_node_ref(source.clone()));
    return Scene {
        state,
        target,
        proxies,
        source,
        source_handle,
    };
}

fn create_texture_target(state: &flight_sdk::WgpuRenderState) -> WgpuRenderTarget {
    return WgpuRenderTarget::Texture(Arc::new(RwLock::new(create_wgpu_texture_render_target(
        state, 8.0, 8.0, None, None, None,
    ))));
}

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

// Lets a held draw go on and joins its thread, once; the draw must have succeeded.
fn finish_held_concurrent_draw(drawer: &Mutex<Option<std::thread::JoinHandle<bool>>>) {
    let Some(drawer) = drawer.lock().unwrap().take() else {
        return;
    };
    let mut hold = CONCURRENT_HOLD.lock().unwrap();
    hold.released = true;
    CONCURRENT_HOLD_CHANGED.notify_all();
    drop(hold);
    assert!(drawer.join().unwrap());
}

fn hold_concurrent_draws() {
    *CONCURRENT_HOLD.lock().unwrap() = ConcurrentHold {
        armed: true,
        entered: false,
        released: false,
    };
}

// A render state on wgpu's noop backend whose display objects draw through `renderer`.
fn noop_render_state(
    renderer: &'static flight_sdk::NodeRenderer<flight_sdk::WgpuRenderState>,
) -> flight_sdk::WgpuRenderState {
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
    flight_sdk::register_node_renderer(
        &mut state,
        flight_sdk::DISPLAY_OBJECT_KIND.to_string(),
        renderer,
    );
    return state;
}

fn pass_entry(pass: *mut FfiWgpuRenderPassHandle) -> FfiWgpuRenderPassEntry {
    return inspect_wgpu_render_pass(pass).expect("a live pass handle");
}

fn scene_begin(scene: &Scene) -> *mut FfiWgpuRenderPassHandle {
    let clear = flight_sdk::RenderTargetClear::default();
    return unsafe { flight_begin_wgpu_render_pass(scene.state, &scene.target, &clear) };
}

fn scene_proxies_ptr(scene: &Scene) -> *mut c_void {
    return scene.proxies.cast();
}

fn scene_record_ids(scene: &Scene) -> Vec<u64> {
    return scene_runtime(scene)
        .pass_stack
        .iter()
        .map(get_entity_id)
        .collect();
}

fn scene_render_2d(scene: &Scene, pass: *mut FfiWgpuRenderPassHandle) -> bool {
    return unsafe {
        flight_render_wgpu_scene2d(
            pass,
            scene_proxies_ptr(scene),
            scene_source_ptr(scene),
            null(),
        )
    };
}

// Drops the state in place and writes a newly identified one at the same address, returning a
// target on the replacement's own device.
fn scene_replace_state(scene: &Scene) -> WgpuRenderTarget {
    let replacement = noop_render_state(&PROBE_RENDERER);
    unsafe {
        std::ptr::drop_in_place(scene.state);
        std::ptr::write(scene.state, replacement);
    }
    flight_sdk::prepare_scene_2d_render(
        scene_state_mut(scene),
        unsafe { &mut *scene.proxies },
        &scene.source,
    );
    return create_texture_target(scene_state(scene));
}

fn scene_runtime(scene: &Scene) -> &flight_sdk::render_wgpu::contract::WgpuRenderStateRuntime {
    return get_wgpu_render_state_runtime(scene_state(scene));
}

// What a lifecycle rejection must leave unchanged: the pass records, the encoder, the open
// pass encoder and the current target.
fn scene_snapshot(scene: &Scene) -> (Vec<u64>, bool, bool, bool) {
    let runtime = scene_runtime(scene);
    return (
        scene_record_ids(scene),
        runtime.command_encoder.is_some(),
        runtime.render_pass.is_some(),
        runtime.current_render_target.is_some(),
    );
}

fn scene_source_ptr(scene: &Scene) -> *const FlightNode {
    return &*scene.source_handle;
}

fn scene_state(scene: &Scene) -> &flight_sdk::WgpuRenderState {
    return unsafe { &*scene.state };
}

#[allow(clippy::mut_from_ref)]
fn scene_state_mut(scene: &Scene) -> &mut flight_sdk::WgpuRenderState {
    return unsafe { &mut *scene.state };
}

fn set_probe(probe: Probe) {
    PROBE.with(|slot| *slot.borrow_mut() = Some(probe));
}

// The display-object renderer the concurrency test draws through: it records how many draws run
// at once, holding each draw open briefly so overlapping draws would be observed.
fn submit_concurrent(
    _state: &mut flight_sdk::WgpuRenderState,
    _proxy: &flight_sdk::RenderProxy2D<flight_sdk::WgpuRenderState>,
) {
    let mut hold = CONCURRENT_HOLD.lock().unwrap();
    if hold.armed {
        hold.armed = false;
        hold.entered = true;
        CONCURRENT_HOLD_CHANGED.notify_all();
        while !hold.released {
            hold = CONCURRENT_HOLD_CHANGED.wait(hold).unwrap();
        }
    }
    drop(hold);
    let active = CONCURRENT_ACTIVE.fetch_add(1, Ordering::SeqCst) + 1;
    CONCURRENT_MAX.fetch_max(active, Ordering::SeqCst);
    std::thread::sleep(Duration::from_micros(200));
    CONCURRENT_DRAWS.fetch_add(1, Ordering::SeqCst);
    CONCURRENT_ACTIVE.fetch_sub(1, Ordering::SeqCst);
}

// The display-object renderer the bracket consumer reaches: it counts calls and, per the probe,
// nests a native pass, re-enters the bracket through the same handle, calls in from another
// thread, or panics.
fn submit_probe(
    state: &mut flight_sdk::WgpuRenderState,
    _proxy: &flight_sdk::RenderProxy2D<flight_sdk::WgpuRenderState>,
) {
    PROBE_CALLS.with(|calls| *calls.borrow_mut() += 1);
    let probe = PROBE.with(|probe| probe.borrow_mut().take());
    match probe {
        Some(Probe::Nest(target)) => {
            let inner = begin_wgpu_render_pass(state, &target, None).index;
            NESTED_DEPTH.with(|depth| {
                *depth.borrow_mut() = get_wgpu_render_state_runtime(state).pass_stack.len()
            });
            end_wgpu_render_pass(WgpuRenderPass {
                state,
                index: inner,
            });
        }
        Some(Probe::Panic) => panic!("probe panic"),
        Some(Probe::Reenter(pass)) => {
            let phase = pass_entry(pass).phase;
            let dangling = NonNull::<u8>::dangling().as_ptr().cast::<c_void>();
            let render =
                unsafe { flight_render_wgpu_scene2d(pass, dangling, dangling.cast(), null()) };
            let end = unsafe { flight_end_wgpu_render_pass(pass) };
            unsafe { flight_free_wgpu_render_pass_handle(pass) };
            let freed_phase = inspect_wgpu_render_pass(pass).map(|entry| entry.phase);
            REENTRY.with(|reentry| {
                *reentry.borrow_mut() = Some(Reentry {
                    phase,
                    render,
                    end,
                    freed_phase,
                });
            });
        }
        Some(Probe::CrossThread(call)) => {
            let observed = std::thread::spawn(move || {
                let state = std::ptr::with_exposed_provenance_mut::<flight_sdk::WgpuRenderState>(
                    call.state,
                );
                let pass = std::ptr::without_provenance_mut::<FfiWgpuRenderPassHandle>(call.pass);
                let target = std::ptr::with_exposed_provenance::<WgpuRenderTarget>(call.target);
                let proxies = std::ptr::with_exposed_provenance_mut::<c_void>(call.proxies);
                let source = std::ptr::with_exposed_provenance::<FlightNode>(call.source);
                return CrossThread {
                    begin_null: unsafe { flight_begin_wgpu_render_pass(state, target, null()) }
                        .is_null(),
                    render: unsafe { flight_render_wgpu_scene2d(pass, proxies, source, null()) },
                    end: unsafe { flight_end_wgpu_render_pass(pass) },
                    prepare: unsafe { flight_prepare_wgpu_scene_2d_render(state, proxies, source) },
                    still_busy: inspect_wgpu_render_pass(pass).map(|entry| entry.phase)
                        == Some(FfiWgpuRenderPassPhase::Busy),
                };
            })
            .join()
            .unwrap();
            CROSS_THREAD.with(|slot| *slot.borrow_mut() = Some(observed));
        }
        Some(Probe::Count) | None => {}
    }
}

fn take_cross_thread() -> Option<CrossThread> {
    return CROSS_THREAD.with(|slot| slot.borrow_mut().take());
}

fn take_nested_depth() -> usize {
    return NESTED_DEPTH.with(|depth| std::mem::take(&mut *depth.borrow_mut()));
}

fn take_probe_calls() -> usize {
    return PROBE_CALLS.with(|calls| std::mem::take(&mut *calls.borrow_mut()));
}

fn take_reentry() -> Option<Reentry> {
    return REENTRY.with(|reentry| reentry.borrow_mut().take());
}

fn wait_for_held_concurrent_draw() {
    let mut hold = CONCURRENT_HOLD.lock().unwrap();
    while !hold.entered {
        hold = CONCURRENT_HOLD_CHANGED.wait(hold).unwrap();
    }
}

static CONCURRENT_RENDERER: flight_sdk::NodeRenderer<flight_sdk::WgpuRenderState> =
    flight_sdk::NodeRenderer {
        format: None,
        create_data: flight_sdk::noop_renderer_data,
        destroy_data: None,
        is_dirty: None,
        submit: submit_concurrent,
    };

static PROBE_RENDERER: flight_sdk::NodeRenderer<flight_sdk::WgpuRenderState> =
    flight_sdk::NodeRenderer {
        format: None,
        create_data: flight_sdk::noop_renderer_data,
        destroy_data: None,
        is_dirty: None,
        submit: submit_probe,
    };

// flight-lint: allow(hidden-state) test probe: the concurrency renderer's submit is a plain fn pointer shared by every drawing thread, so its overlap counters are process-wide and one lock keeps them to one test at a time
static CONCURRENT_ACTIVE: AtomicUsize = AtomicUsize::new(0);
// flight-lint: allow(hidden-state) test probe: the concurrency renderer's submit is a plain fn pointer shared by every drawing thread, so its overlap counters are process-wide and one lock keeps them to one test at a time
static CONCURRENT_DRAWS: AtomicUsize = AtomicUsize::new(0);
// flight-lint: allow(hidden-state) test probe: the concurrency renderer's submit is a plain fn pointer shared by every drawing thread, so the hold that parks one draw inside it is process-wide and one lock keeps it to one test at a time
static CONCURRENT_HOLD: Mutex<ConcurrentHold> = Mutex::new(ConcurrentHold {
    armed: false,
    entered: false,
    released: false,
});
// flight-lint: allow(hidden-state) test probe: the concurrency renderer's submit is a plain fn pointer shared by every drawing thread, so the hold that parks one draw inside it is process-wide and one lock keeps it to one test at a time
static CONCURRENT_HOLD_CHANGED: Condvar = Condvar::new();
// flight-lint: allow(hidden-state) test probe: the concurrency renderer's submit is a plain fn pointer shared by every drawing thread, so its overlap counters are process-wide and one lock keeps them to one test at a time
static CONCURRENT_DRAWS_LOCK: Mutex<()> = Mutex::new(());
// flight-lint: allow(hidden-state) test probe: the concurrency renderer's submit is a plain fn pointer shared by every drawing thread, so its overlap counters are process-wide and one lock keeps them to one test at a time
static CONCURRENT_MAX: AtomicUsize = AtomicUsize::new(0);

// flight-lint: allow(hidden-state) test probe: the renderer submit is a plain fn pointer, so the probe action and its observations reach it per test thread
thread_local! {
    static CROSS_THREAD: RefCell<Option<CrossThread>> = const { RefCell::new(None) };
    static NESTED_DEPTH: RefCell<usize> = const { RefCell::new(0) };
    static PROBE: RefCell<Option<Probe>> = const { RefCell::new(None) };
    static PROBE_CALLS: RefCell<usize> = const { RefCell::new(0) };
    static REENTRY: RefCell<Option<Reentry>> = const { RefCell::new(None) };
}

type WgpuProxies = flight_sdk::RenderProxies2D<flight_sdk::WgpuRenderState>;

impl Drop for Scene {
    fn drop(&mut self) {
        set_probe(Probe::Count);
        set_wgpu_render_pass_fault(None);
        unsafe {
            drop(Box::from_raw(self.proxies));
            drop(Box::from_raw(self.state));
        }
    }
}
