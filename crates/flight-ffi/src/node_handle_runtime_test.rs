use super::*;
use std::ffi::{CStr, CString};
use std::sync::{Arc, Barrier, mpsc};
use std::time::Duration;

#[test]
fn generic_node_constructors_keep_their_family_and_custom_kind() {
    unsafe {
        let custom = c"CustomNode";
        let base = flight_create_node(custom.as_ptr());
        let two_d = flight_create_node2d(custom.as_ptr());
        let three_d = flight_create_node3d(std::ptr::null());
        for (node, kind) in [(base, custom), (two_d, custom), (three_d, c"Node3D")] {
            let actual = flight_get_node_kind(node);
            assert!(!actual.is_null());
            assert_eq!(CStr::from_ptr(actual), kind);
            flight_free_string(actual);
        }

        let plain = ffi_node_handle(base).unwrap();
        assert!(plain.node2d.is_none() && plain.node3d.is_none());
        let concrete =
            ffi_node_concrete::<flight_sdk::NodeFields>(plain).expect("published base node fields");
        let erased: flight_sdk::NodeRef = concrete;
        assert!(Arc::ptr_eq(&plain.node, &erased));
        assert!(flight_get_node_enabled(base));

        let two_d_handle = ffi_node_handle(two_d).unwrap();
        let two_d_family = flight_sdk::scene2d::contract::as_node2d_ref(&two_d_handle.node)
            .expect("published 2D node");
        assert!(Arc::ptr_eq(
            two_d_handle.node2d.as_ref().unwrap(),
            &two_d_family
        ));
        assert!(flight_set_node2d_x(two_d, 5.0));
        assert_eq!(flight_get_node2d_x(two_d), 5.0);

        let three_d_handle = ffi_node_handle(three_d).unwrap();
        let three_d_family = flight_sdk::scene3d::contract::as_node3d_ref(&three_d_handle.node)
            .expect("published 3D node");
        assert!(Arc::ptr_eq(
            three_d_handle.node3d.as_ref().unwrap(),
            &three_d_family
        ));
        assert_eq!(flight_get_node3d_alpha(three_d), 1.0);

        let invalid_utf8 = [0xff_u8, 0];
        assert!(flight_create_node(invalid_utf8.as_ptr().cast()).is_null());
        flight_free_node(three_d);
        flight_free_node(two_d);
        flight_free_node(base);
    }
}

fn aliased_borrow_watchdog<T: Send + 'static>(operation: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel();
    let worker = std::thread::spawn(move || sender.send(operation()).unwrap());
    let value = receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("generated FFI wrapper deadlocked while borrowing aliased handles");
    worker.join().unwrap();
    value
}

fn concurrent_borrow_watchdog(operations: Vec<Box<dyn FnOnce() + Send>>) {
    let operation_count = operations.len();
    let barrier = Arc::new(Barrier::new(operation_count + 1));
    let (sender, receiver) = mpsc::channel();
    let workers: Vec<_> = operations
        .into_iter()
        .map(|operation| {
            let barrier = barrier.clone();
            let sender = sender.clone();
            std::thread::spawn(move || {
                barrier.wait();
                operation();
                sender.send(()).unwrap();
            })
        })
        .collect();
    drop(sender);
    barrier.wait();
    for _ in 0..operation_count {
        receiver
            .recv_timeout(Duration::from_secs(10))
            .expect("generated FFI wrappers deadlocked under opposite-order concurrent borrowing");
    }
    for worker in workers {
        worker.join().unwrap();
    }
}

#[test]
fn scene2d_value_node_data_accessors_preserve_sdk_contracts() {
    unsafe {
        let html_view = flight_create_html_view();
        assert!(!html_view.is_null());
        assert_eq!(flight_get_html_view_width(html_view), 100.0);
        assert_eq!(flight_get_html_view_height(html_view), 100.0);
        assert!(flight_set_html_view_width(html_view, 320.0));
        assert!(flight_set_html_view_height(html_view, 240.0));
        assert_eq!(flight_get_html_view_width(html_view), 320.0);
        assert_eq!(flight_get_html_view_height(html_view), 240.0);

        let first_grid = flight_create_rectangle(1.0, 2.0, 3.0, 4.0);
        let scale9_sprite = flight_create_scale9_sprite(first_grid);
        let first_copy = flight_get_scale9_sprite_scale9_grid(scale9_sprite);
        assert_eq!(&*first_copy, &*first_grid);

        let second_grid = flight_create_rectangle(5.0, 6.0, 7.0, 8.0);
        assert!(flight_set_scale9_sprite_scale9_grid(
            scale9_sprite,
            second_grid
        ));
        let second_copy = flight_get_scale9_sprite_scale9_grid(scale9_sprite);
        assert_eq!(&*second_copy, &*second_grid);

        flight_free_rectangle(second_copy);
        flight_free_rectangle(second_grid);
        flight_free_rectangle(first_copy);
        flight_free_rectangle(first_grid);
        flight_free_node(scale9_sprite);
        flight_free_node(html_view);
    }
}

#[test]
fn gui_controller_specialization_operates_on_nodes_and_disposes_once() {
    extern "C" fn clear(context: *mut std::ffi::c_void) {
        *unsafe { &mut *context.cast::<usize>() } += 1;
    }

    unsafe {
        let runtime = flight_create_gui_controller_runtime();
        let controller = flight_create_gui_controller(runtime);
        let target = flight_create_display_object();
        let hit_area = flight_create_display_object();
        assert!(!controller.is_null());
        assert!(flight_create_gui_controller(std::ptr::null()).is_null());
        flight_configure_gui_hit_area(runtime, target, hit_area);
        let state = flight_sdk::enable_node_interaction_state(&(*target).node);
        assert!(state.read().unwrap().hit_area.is_some());

        let x = flight_sdk::GuiOrientation::Horizontal as u32;
        let y = flight_sdk::GuiOrientation::Vertical as u32;
        flight_set_gui_position(runtime, target, x, 30.0);
        flight_set_gui_scale(runtime, target, y, 2.0);
        flight_set_gui_visible(runtime, target, false);
        flight_set_gui_visual_property(
            runtime,
            target,
            flight_sdk::GuiTransitionProperty::Alpha as u32,
            0.5,
            true,
        );
        flight_set_gui_position(runtime, target, u32::MAX, 60.0);
        let target_2d = (*target).node2d.as_ref().unwrap();
        {
            let node = target_2d.read().unwrap();
            let fields = node.node2d_fields();
            assert_eq!(fields.x, 30.0);
            assert_eq!(fields.scale_y, 2.0);
            assert_eq!(fields.alpha, 0.5);
            assert!(!fields.visible);
        }

        let mut clears = 0_usize;
        let context = (&mut clears as *mut usize).cast();
        flight_dispose_gui_controller(controller, Some(clear), context);
        flight_dispose_gui_controller(controller, Some(clear), context);
        assert_eq!(clears, 1);
        assert!(state.read().unwrap().hit_area.is_none());
        flight_configure_gui_hit_area(runtime, target, hit_area);
        assert!(state.read().unwrap().hit_area.is_none());
        flight_set_gui_position(runtime, target, x, 60.0);
        assert_eq!(target_2d.read().unwrap().node2d_fields().x, 30.0);

        flight_free_gui_controller_runtime(runtime);
        flight_free_gui_controller(controller);
        flight_free_node(hit_area);
        flight_free_node(target);
    }
}

#[test]
fn gui_controller_specialization_releases_real_signal_contexts_on_disposal() {
    struct Probe {
        runtime: *const FfiGuiControllerRuntime,
        calls: usize,
        releases: usize,
        released_without_runtime_lock: bool,
    }

    extern "C" fn receive(context: *mut std::ffi::c_void) {
        let probe = unsafe { &mut *context.cast::<Probe>() };
        probe.calls += 1;
    }

    extern "C" fn receive_pointer(
        context: *mut std::ffi::c_void,
        event: *const flight_sdk::PointerEventData,
    ) {
        if !event.is_null() {
            receive(context);
        }
    }

    extern "C" fn release(context: *mut std::ffi::c_void) {
        let probe = unsafe { &mut *context.cast::<Probe>() };
        probe.releases += 1;
        probe.released_without_runtime_lock &= unsafe { &*probe.runtime }.try_write().is_ok();
    }

    unsafe {
        let runtime = flight_create_gui_controller_runtime();
        let controller = flight_create_gui_controller(runtime);
        let target = flight_create_display_object();
        let node2d = (*target).node2d.as_ref().unwrap();
        let button = flight_sdk::create_button_controller(
            &flight_sdk::create_button_controller_options(node2d.clone()),
        );
        let signals = flight_sdk::get_button_controller_signals(&button);
        let click = flight_get_button_controller_click_signal(&signals);
        let mut probe = Probe {
            runtime,
            calls: 0,
            releases: 0,
            released_without_runtime_lock: true,
        };
        let context = (&mut probe as *mut Probe).cast();
        let click_name = flight_sdk::InteractionSignalName::OnClick;
        assert!(!flight_connect_gui_pointer_interaction(
            runtime,
            target,
            flight_sdk::InteractionSignalName::OnFocusIn as u32,
            Some(receive_pointer),
            context,
            Some(release),
        ));
        assert!(flight_connect_gui_pointer_interaction(
            runtime,
            target,
            click_name as u32,
            Some(receive_pointer),
            context,
            Some(release),
        ));
        assert!(flight_connect_gui_signal(
            runtime,
            click,
            Some(receive),
            context,
            Some(release),
        ));
        flight_free_gui_unit_signal(click);

        flight_sdk::emit_gui_pointer(node2d, click_name, None);
        assert_eq!(probe.calls, 2);
        assert_eq!(probe.releases, 0);
        flight_dispose_gui_controller(controller, None, std::ptr::null_mut());
        assert_eq!(probe.releases, 2);
        assert!(probe.released_without_runtime_lock);
        flight_sdk::emit_gui_pointer(node2d, click_name, None);
        assert_eq!(probe.calls, 2);

        flight_sdk::dispose_button_controller(&button);
        flight_free_gui_controller(controller);
        flight_free_gui_controller_runtime(runtime);
        flight_free_node(target);
    }
}

#[test]
fn node_entity_bindings_keep_context_alive_and_release_outside_the_node_lock() {
    struct Probe {
        node: *const FlightNode,
        releases: usize,
        unlocked: bool,
    }

    extern "C" fn release(context: *mut std::ffi::c_void) {
        let probe = unsafe { &mut *context.cast::<Probe>() };
        probe.releases += 1;
        probe.unlocked &= unsafe { &*probe.node }.node.try_write().is_ok();
    }

    unsafe {
        let node = flight_create_display_object();
        let alias = Box::into_raw(Box::new(ffi_node_from_node_ref((*node).node.clone())));
        let mut probe = Probe {
            node,
            releases: 0,
            unlocked: true,
        };
        let context = (&mut probe as *mut Probe).cast();
        {
            let mut target = (*node).node.write().unwrap();
            flight_sdk::attach_entity_binding(&mut *target, Box::new(11_u32));
        }
        assert!(flight_has_entity_binding(alias));
        assert!(flight_get_entity_binding(alias).is_null());

        let binding = flight_create_entity_binding(context, Some(release));
        assert!(flight_attach_entity_binding(node, binding));
        flight_free_entity_binding(binding);
        let retained = flight_get_entity_binding(alias);
        assert!(!retained.is_null());
        assert_eq!(flight_get_entity_binding_context(retained), context);
        flight_detach_entity_binding(alias);
        assert!(!flight_has_entity_binding(node));
        assert_eq!(probe.releases, 0);
        flight_free_entity_binding(retained);
        assert_eq!(probe.releases, 1);

        let binding = flight_create_entity_binding(context, Some(release));
        assert!(flight_attach_entity_binding(alias, binding));
        flight_free_entity_binding(binding);
        flight_detach_entity_binding(node);
        assert_eq!(probe.releases, 2);
        assert!(probe.unlocked);
        flight_free_node(alias);
        flight_free_node(node);
    }
}

#[test]
fn node_carriers_preserve_identity_hierarchy_and_free_order() {
    unsafe {
        let parent = flight_create_display_object();
        let sprite = flight_create_sprite();
        let shape = flight_create_shape();
        let bitmap_text = flight_create_bitmap_text(std::ptr::null());
        let text_label = flight_create_text_label(std::ptr::null());
        assert!(!parent.is_null());
        assert!(!sprite.is_null());
        assert!(!shape.is_null());
        assert!(!bitmap_text.is_null());
        assert!(!text_label.is_null());

        let input = flight_node_array_create();
        for (index, node) in [sprite, shape, bitmap_text, text_label]
            .into_iter()
            .enumerate()
        {
            assert!(flight_node_array_push(input, node));
            assert_eq!(flight_node_array_len(input), index + 1);
        }
        flight_add_node_children(parent, input);
        flight_free_node_array(input);
        assert_eq!(flight_get_node_child_count(parent), 4);

        let output = flight_node_array_create();
        flight_get_node_children(output, parent);
        assert_eq!(flight_node_array_len(output), 4);
        let first = flight_node_array_get(output, 0);
        assert!(flight_node_equals(first, sprite));
        assert!(!flight_node_equals(first, shape));
        assert_eq!(
            std::sync::Arc::as_ptr(&(*first).node) as *const (),
            std::sync::Arc::as_ptr((*first).node2d.as_ref().unwrap()) as *const (),
        );
        assert!(flight_set_node2d_x(first, 3.5));
        assert_eq!(flight_get_node2d_x(sprite), 3.5);
        flight_free_node(first);

        let parent_view = flight_get_node_parent(sprite);
        assert!(flight_node_equals(parent_view, parent));
        assert_eq!(
            std::sync::Arc::as_ptr(&(*parent_view).node) as *const (),
            std::sync::Arc::as_ptr((*parent_view).node2d.as_ref().unwrap()) as *const (),
        );
        assert!(flight_set_node2d_x(parent_view, 8.25));
        assert_eq!(flight_get_node2d_x(parent), 8.25);
        flight_free_node(parent_view);

        let root_view = flight_get_node_root(text_label);
        assert!(flight_node_equals(root_view, parent));
        assert_eq!(
            std::sync::Arc::as_ptr(&(*root_view).node) as *const (),
            std::sync::Arc::as_ptr((*root_view).node2d.as_ref().unwrap()) as *const (),
        );
        assert_eq!(flight_get_node2d_x(root_view), 8.25);
        flight_free_node(root_view);

        let recovered_text_label = flight_node_array_get(output, 3);
        let recovered_text = CString::new("recovered-text").unwrap();
        flight_set_text_label_string(recovered_text_label, recovered_text.as_ptr());
        let recovered_text_copy = flight_get_text_label_string(recovered_text_label);
        assert!(!recovered_text_copy.is_null());
        assert_eq!(
            CStr::from_ptr(recovered_text_copy).to_bytes(),
            b"recovered-text"
        );
        flight_free_string(recovered_text_copy);
        flight_free_node(recovered_text_label);

        flight_set_node_child_index(parent, text_label, 0);
        flight_node_array_clear(output);
        flight_get_node_children(output, parent);
        let reordered = flight_node_array_get(output, 0);
        assert!(flight_node_equals(reordered, text_label));
        flight_free_node(reordered);

        let removed = flight_remove_node_child(parent, shape);
        assert!(flight_node_equals(removed, shape));
        assert_eq!(flight_get_node_child_count(parent), 3);
        flight_free_node(removed);

        flight_free_node_array(output);
        flight_free_node(parent);
        flight_free_node(sprite);
        flight_free_node(shape);
        flight_free_node(bitmap_text);
        flight_free_node(text_label);
        flight_free_node(std::ptr::null_mut());
        assert!(!flight_node_equals(std::ptr::null(), std::ptr::null()));
    }
}

#[test]
fn node_carriers_watchdog_aliased_ref_only_wrappers_finish_for_identical_cloned_and_distinct_handles()
 {
    unsafe {
        let body_a = flight_create_rigid_body2d();
        let body_b = flight_create_rigid_body2d();
        let same_allocation = Box::into_raw(Box::new(
            (&*body_a.cast::<flight_sdk::Ref<flight_sdk::RigidBody2D>>()).clone(),
        ))
        .cast::<std::ffi::c_void>();

        for (left, right) in [
            (body_a as usize, body_a as usize),
            (body_a as usize, same_allocation as usize),
            (body_a as usize, body_b as usize),
        ] {
            aliased_borrow_watchdog(move || {
                flight_apply_physics2d_impulse(
                    left as *mut std::ffi::c_void,
                    right as *mut std::ffi::c_void,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    1.0,
                    0.0,
                );
            });
            aliased_borrow_watchdog(move || {
                let left = left as *const std::ffi::c_void;
                let right = right as *const std::ffi::c_void;
                let point = flight_sdk::Physics2DContactPoint::default();
                let _ = flight_is_rigid_body2d_pair_awake(left, right);
                let _ = flight_relative_normal_velocity(left, right, &point, 1.0, 0.0);
                let _ = flight_is_physics2d_pair_ordered(left, right);
            });
        }

        let node_a = flight_create_sprite();
        let node_b = flight_create_sprite();
        let aliases = flight_node_array_create();
        assert!(flight_node_array_push(aliases, node_a));
        assert_eq!(flight_node_array_len(aliases), 1);
        let node_a_alias = flight_node_array_get(aliases, 0);
        for (parent, child) in [
            (node_a as usize, node_a as usize),
            (node_a as usize, node_a_alias as usize),
            (node_a as usize, node_b as usize),
        ] {
            aliased_borrow_watchdog(move || {
                let _ = flight_default_node_runtime_can_add_child(
                    parent as *const FlightNode,
                    child as *const FlightNode,
                );
            });
        }

        flight_free_node_array(aliases);
        flight_free_node(node_a_alias);
        flight_free_node(node_a);
        flight_free_node(node_b);
        flight_free_rigid_body2_d_ref(
            same_allocation.cast::<flight_sdk::Ref<flight_sdk::RigidBody2D>>(),
        );
        flight_free_rigid_body2_d_ref(body_a.cast());
        flight_free_rigid_body2_d_ref(body_b.cast());
    }
}

#[test]
fn physics3d_ref_wrappers_lock_handles_and_finish_for_aliased_bodies() {
    unsafe {
        let body_a = flight_create_rigid_body_3d();
        let body_b = flight_create_rigid_body_3d();
        assert!(!body_a.is_null());
        assert!(!body_b.is_null());

        let same_allocation = Box::into_raw(Box::new(
            (&*body_a.cast::<flight_sdk::Ref<flight_sdk::RigidBody3D>>()).clone(),
        ))
        .cast::<std::ffi::c_void>();

        assert_eq!(flight_set_rigid_body3_d_x(body_a, 3.5), 3.5);
        assert_eq!(flight_get_rigid_body3_d_x(body_a), 3.5);
        flight_update_rigid_body_3d_mass_data(body_a);

        for (left, right) in [
            (body_a as usize, body_a as usize),
            (body_a as usize, same_allocation as usize),
            (body_a as usize, body_b as usize),
        ] {
            aliased_borrow_watchdog(move || {
                flight_apply_physics_3d_joint_impulse(
                    left as *mut std::ffi::c_void,
                    right as *mut std::ffi::c_void,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                );
            });
            aliased_borrow_watchdog(move || {
                let _ = flight_is_rigid_body_3d_pair_awake(
                    left as *const std::ffi::c_void,
                    right as *const std::ffi::c_void,
                );
            });
        }

        drop(Box::from_raw(
            same_allocation.cast::<flight_sdk::Ref<flight_sdk::RigidBody3D>>(),
        ));
        drop(Box::from_raw(
            body_a.cast::<flight_sdk::Ref<flight_sdk::RigidBody3D>>(),
        ));
        drop(Box::from_raw(
            body_b.cast::<flight_sdk::Ref<flight_sdk::RigidBody3D>>(),
        ));
    }
}

#[test]
fn node_carriers_watchdog_concurrent_pairs_share_one_allocation_order() {
    const ITERATIONS: usize = 25_000;
    unsafe {
        let body_a = flight_create_rigid_body2d();
        let body_b = flight_create_rigid_body2d();
        let body_a_alias = Box::into_raw(Box::new(
            (&*body_a.cast::<flight_sdk::Ref<flight_sdk::RigidBody2D>>()).clone(),
        ))
        .cast::<std::ffi::c_void>();
        let (a, b, alias) = (body_a as usize, body_b as usize, body_a_alias as usize);

        // Opposite argument order must converge on the same allocation order for two writers.
        concurrent_borrow_watchdog(vec![
            Box::new(move || {
                for _ in 0..ITERATIONS {
                    flight_apply_physics2d_impulse(
                        a as *mut _,
                        b as *mut _,
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }),
            Box::new(move || {
                for _ in 0..ITERATIONS {
                    flight_apply_physics2d_impulse(
                        b as *mut _,
                        a as *mut _,
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }),
        ]);

        // A mutable pair and every shared pair run in opposite argument order. This is the
        // writer-preference deadlock that parameter-ordered shared locks used to permit.
        concurrent_borrow_watchdog(vec![
            Box::new(move || {
                for _ in 0..ITERATIONS {
                    flight_apply_physics2d_impulse(
                        a as *mut _,
                        b as *mut _,
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }),
            Box::new(move || {
                let point = flight_sdk::Physics2DContactPoint::default();
                for _ in 0..ITERATIONS {
                    let _ = flight_is_rigid_body2d_pair_awake(b as *const _, a as *const _);
                    let _ = flight_relative_normal_velocity(
                        b as *const _,
                        a as *const _,
                        &point,
                        1.0,
                        0.0,
                    );
                    let _ = flight_is_physics2d_pair_ordered(b as *const _, a as *const _);
                }
            }),
        ]);

        concurrent_borrow_watchdog(vec![
            Box::new(move || {
                let point = flight_sdk::Physics2DContactPoint::default();
                for _ in 0..ITERATIONS {
                    let _ = flight_is_rigid_body2d_pair_awake(a as *const _, b as *const _);
                    let _ = flight_relative_normal_velocity(
                        a as *const _,
                        b as *const _,
                        &point,
                        1.0,
                        0.0,
                    );
                    let _ = flight_is_physics2d_pair_ordered(a as *const _, b as *const _);
                }
            }),
            Box::new(move || {
                let point = flight_sdk::Physics2DContactPoint::default();
                for _ in 0..ITERATIONS {
                    let _ = flight_is_rigid_body2d_pair_awake(b as *const _, a as *const _);
                    let _ = flight_relative_normal_velocity(
                        b as *const _,
                        a as *const _,
                        &point,
                        1.0,
                        0.0,
                    );
                    let _ = flight_is_physics2d_pair_ordered(b as *const _, a as *const _);
                }
            }),
        ]);

        // Shared aliases must reuse the first guard. Several waiting writers make a second read of
        // the same writer-preferring RwLock deadlock deterministically if alias reuse regresses.
        let mut alias_operations: Vec<Box<dyn FnOnce() + Send>> = Vec::new();
        for writer_index in 0..3 {
            alias_operations.push(Box::new(move || {
                for _ in 0..ITERATIONS {
                    if writer_index % 2 == 0 {
                        flight_apply_physics2d_impulse(
                            a as *mut _,
                            b as *mut _,
                            0.0,
                            0.0,
                            0.0,
                            0.0,
                            1.0,
                            0.0,
                        );
                    } else {
                        flight_apply_physics2d_impulse(
                            b as *mut _,
                            a as *mut _,
                            0.0,
                            0.0,
                            0.0,
                            0.0,
                            1.0,
                            0.0,
                        );
                    }
                }
            }));
        }
        for reader_index in 0..3 {
            alias_operations.push(Box::new(move || {
                let point = flight_sdk::Physics2DContactPoint::default();
                let (left, right) = if reader_index % 2 == 0 {
                    (a, alias)
                } else {
                    (alias, a)
                };
                for _ in 0..ITERATIONS {
                    let _ = flight_is_rigid_body2d_pair_awake(left as *const _, right as *const _);
                    let _ = flight_relative_normal_velocity(
                        left as *const _,
                        right as *const _,
                        &point,
                        1.0,
                        0.0,
                    );
                    let _ = flight_is_physics2d_pair_ordered(left as *const _, right as *const _);
                }
            }));
        }
        concurrent_borrow_watchdog(alias_operations);

        let node_a = flight_create_sprite();
        let node_b = flight_create_sprite();
        let aliases = flight_node_array_create();
        assert!(flight_node_array_push(aliases, node_a));
        let node_a_alias = flight_node_array_get(aliases, 0);
        let (node_a_ptr, node_b_ptr, node_alias_ptr) =
            (node_a as usize, node_b as usize, node_a_alias as usize);
        let node_arc_a = (*node_a).node.clone();
        let node_arc_b = (*node_b).node.clone();
        concurrent_borrow_watchdog(vec![
            Box::new(move || {
                let a_before_b = (Arc::as_ptr(&node_arc_a) as *const () as usize)
                    < (Arc::as_ptr(&node_arc_b) as *const () as usize);
                for _ in 0..ITERATIONS {
                    if a_before_b {
                        let _first = node_arc_a
                            .write()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        let _second = node_arc_b
                            .write()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                    } else {
                        let _first = node_arc_b
                            .write()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        let _second = node_arc_a
                            .write()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                    }
                }
            }),
            Box::new(move || {
                for _ in 0..ITERATIONS {
                    let _ = flight_default_node_runtime_can_add_child(
                        node_b_ptr as *const FlightNode,
                        node_a_ptr as *const FlightNode,
                    );
                }
            }),
            Box::new(move || {
                for _ in 0..ITERATIONS {
                    let _ = flight_default_node_runtime_can_add_child(
                        node_a_ptr as *const FlightNode,
                        node_alias_ptr as *const FlightNode,
                    );
                }
            }),
        ]);

        flight_free_node_array(aliases);
        flight_free_node(node_a_alias);
        flight_free_node(node_a);
        flight_free_node(node_b);
        flight_free_rigid_body2_d_ref(
            body_a_alias.cast::<flight_sdk::Ref<flight_sdk::RigidBody2D>>(),
        );
        flight_free_rigid_body2_d_ref(body_a.cast());
        flight_free_rigid_body2_d_ref(body_b.cast());
    }
}

#[test]
fn node_field_access_recovers_from_a_poisoned_view_lock() {
    unsafe {
        let sprite = flight_create_sprite();
        let node2d = (*sprite).node2d.clone().unwrap();
        let poison = node2d.clone();
        assert!(
            std::thread::spawn(move || {
                let _guard = poison.write().unwrap();
                panic!("poison the node2d view lock");
            })
            .join()
            .is_err()
        );
        assert!(node2d.is_poisoned());
        assert!(flight_set_node2d_x(sprite, 41.0));
        assert_eq!(flight_get_node2d_x(sprite), 41.0);
        flight_free_node(sprite);
    }
}

#[test]
fn node_data_optional_ref_accessors_clone_handles_and_survive_each_owner_release() {
    unsafe {
        let sprite = flight_create_sprite();
        let shape = flight_create_shape();
        let texture = flight_create_texture(std::ptr::null());
        assert!(!sprite.is_null());
        assert!(!shape.is_null());
        assert!(!texture.is_null());
        assert!(flight_get_sprite_texture(sprite).is_null());
        assert!(flight_get_sprite_texture(shape).is_null());
        assert!(flight_get_sprite_texture(std::ptr::null()).is_null());
        assert!(!flight_set_sprite_texture(std::ptr::null_mut(), texture,));

        let texture_ref = &*texture.cast::<flight_sdk::Ref<flight_sdk::Texture>>();
        assert_eq!(Arc::strong_count(texture_ref), 1);
        assert!(!flight_set_sprite_texture(shape, texture));
        assert_eq!(Arc::strong_count(texture_ref), 1);
        assert!(flight_set_sprite_texture(sprite, texture));
        assert_eq!(Arc::strong_count(texture_ref), 2);

        let retained = flight_get_sprite_texture(sprite);
        assert!(!retained.is_null());
        let retained_ref = &*retained.cast::<flight_sdk::Ref<flight_sdk::Texture>>();
        assert!(Arc::ptr_eq(texture_ref, retained_ref));
        assert_eq!(Arc::strong_count(retained_ref), 3);
        flight_free_texture_ref(texture.cast());
        assert_eq!(Arc::strong_count(retained_ref), 2);

        assert!(flight_set_sprite_texture(sprite, std::ptr::null()));
        assert!(flight_get_sprite_texture(sprite).is_null());
        assert_eq!(Arc::strong_count(retained_ref), 1);
        assert!(flight_set_sprite_texture(sprite, retained));
        assert_eq!(Arc::strong_count(retained_ref), 2);
        flight_free_texture_ref(retained.cast());

        let graph_owned = flight_get_sprite_texture(sprite);
        assert!(!graph_owned.is_null());
        let graph_owned_ref = &*graph_owned.cast::<flight_sdk::Ref<flight_sdk::Texture>>();
        assert_eq!(Arc::strong_count(graph_owned_ref), 2);
        flight_free_node(sprite);
        assert_eq!(Arc::strong_count(graph_owned_ref), 1);
        flight_free_texture_ref(graph_owned.cast());
        flight_free_node(shape);
    }
}

#[test]
fn text_node_data_accessors_copy_text_and_retain_format_ownership() {
    unsafe {
        let label = flight_create_text_label(std::ptr::null());
        let shape = flight_create_shape();
        let text = CString::new("owned after node release").unwrap();
        assert!(flight_set_text_label_text(label, text.as_ptr()));
        assert!(!flight_set_text_label_text(shape, text.as_ptr()));
        assert!(!flight_set_text_label_text(label, std::ptr::null()));
        let owned_text = flight_get_text_label_text(label);
        assert!(!owned_text.is_null());
        flight_free_node(label);
        assert_eq!(
            CStr::from_ptr(owned_text).to_str().unwrap(),
            text.to_str().unwrap()
        );
        flight_free_string(owned_text);

        let label = flight_create_text_label(std::ptr::null());
        let format = flight_create_text_format();
        let format_ref = (&*ffi_resolve_text_format(format).unwrap()).clone();
        assert!(flight_set_text_label_text_format(label, format));
        assert!(!flight_set_text_label_text_format(shape, format));
        assert!(!flight_set_text_label_text_format(
            label,
            std::ptr::without_provenance(8),
        ));
        let retained = flight_get_text_label_text_format(label);
        assert!(!retained.is_null());
        let retained_ref = &*ffi_resolve_text_format(retained).unwrap();
        assert!(Arc::ptr_eq(&format_ref, retained_ref));
        flight_free_text_format_ref(format.cast());
        assert!(ffi_resolve_text_format(retained).is_some());
        flight_free_node(label);
        assert!(ffi_resolve_text_format(retained).is_some());
        flight_free_text_format_ref(retained.cast());

        let rich_text = flight_create_rich_text(std::ptr::null());
        let format = flight_create_text_format();
        let format_ref = (&*ffi_resolve_text_format(format).unwrap()).clone();
        let range = flight_create_text_format_range(format, 3, 9);
        let ranges = flight_vec_text_format_range_create();
        assert!(flight_vec_text_format_range_push(ranges, range));
        flight_free_text_format_range(range);
        assert!(flight_set_rich_text_text_format_ranges(rich_text, ranges));
        assert!(!flight_set_rich_text_text_format_ranges(shape, ranges));
        assert!(!flight_set_rich_text_text_format_ranges(
            rich_text,
            std::ptr::null(),
        ));
        let snapshot = flight_get_rich_text_text_format_ranges(rich_text);
        assert_eq!(flight_vec_text_format_range_len(snapshot), 1);
        flight_vec_text_format_range_free(ranges);
        flight_free_text_format_ref(format.cast());
        flight_free_node(rich_text);
        let retained_range = flight_vec_text_format_range_get(snapshot, 0);
        assert!(!retained_range.is_null());
        assert_eq!((*retained_range).start, 3);
        assert_eq!((*retained_range).end, 9);
        assert!(Arc::ptr_eq(&format_ref, &(*retained_range).format));
        flight_vec_text_format_range_free(snapshot);
        flight_free_node(shape);
    }
}

#[test]
fn particle_emitter_node_data_accessors_copy_lists_and_retain_atlas_ownership() {
    unsafe {
        let emitter2d = flight_create_particle_emitter_2d();
        let emitter3d = flight_create_particle_emitter_3d();
        let shape = flight_create_shape();

        let mut alphas = [0.25, 0.75];
        assert!(flight_set_particle_emitter2_d_alphas(
            emitter2d,
            alphas.as_ptr(),
            alphas.len(),
        ));
        alphas[0] = 1.0;
        assert!(!flight_set_particle_emitter2_d_alphas(
            shape,
            alphas.as_ptr(),
            alphas.len(),
        ));
        assert!(!flight_set_particle_emitter2_d_alphas(
            emitter2d,
            std::ptr::null(),
            1,
        ));
        let mut copied_alphas = [0.0; 2];
        let mut alpha_len = 0;
        assert!(flight_get_particle_emitter2_d_alphas(
            emitter2d,
            copied_alphas.as_mut_ptr(),
            copied_alphas.len(),
            &mut alpha_len,
        ));
        assert_eq!(alpha_len, 2);
        assert_eq!(copied_alphas, [0.25, 0.75]);
        assert!(!flight_get_particle_emitter2_d_alphas(
            shape,
            copied_alphas.as_mut_ptr(),
            copied_alphas.len(),
            &mut alpha_len,
        ));

        let ids = [3, 5, 8];
        assert!(flight_set_particle_emitter3_d_ids(
            emitter3d,
            ids.as_ptr(),
            ids.len(),
        ));
        let mut copied_ids = [0; 3];
        let mut id_len = 0;
        assert!(flight_get_particle_emitter3_d_ids(
            emitter3d,
            copied_ids.as_mut_ptr(),
            copied_ids.len(),
            &mut id_len,
        ));
        assert_eq!(id_len, ids.len());
        assert_eq!(copied_ids, ids);

        assert!(flight_set_particle_emitter2_d_particle_count(emitter2d, 2));
        assert_eq!(flight_get_particle_emitter2_d_particle_count(emitter2d), 2);
        assert!(flight_set_particle_emitter3_d_world_space(emitter3d, true));
        assert!(flight_get_particle_emitter3_d_world_space(emitter3d));
        assert!(!flight_set_particle_emitter3_d_world_space(shape, false));

        let atlas = flight_create_texture_atlas();
        let atlas_ref = &*atlas.cast::<flight_sdk::Ref<flight_sdk::TextureAtlas>>();
        assert_eq!(Arc::strong_count(atlas_ref), 1);
        assert!(flight_get_particle_emitter2_d_atlas(emitter2d).is_null());
        assert!(flight_set_particle_emitter2_d_atlas(emitter2d, atlas));
        assert_eq!(Arc::strong_count(atlas_ref), 2);
        assert!(!flight_set_particle_emitter2_d_atlas(shape, atlas));
        assert_eq!(Arc::strong_count(atlas_ref), 2);

        let retained = flight_get_particle_emitter2_d_atlas(emitter2d);
        assert!(!retained.is_null());
        let retained_ref = &*retained.cast::<flight_sdk::Ref<flight_sdk::TextureAtlas>>();
        assert!(Arc::ptr_eq(atlas_ref, retained_ref));
        assert_eq!(Arc::strong_count(retained_ref), 3);
        flight_free_texture_atlas_ref(atlas.cast());
        assert_eq!(Arc::strong_count(retained_ref), 2);
        assert!(flight_set_particle_emitter2_d_atlas(
            emitter2d,
            std::ptr::null(),
        ));
        assert_eq!(Arc::strong_count(retained_ref), 1);

        assert!(flight_set_particle_emitter3_d_atlas(emitter3d, retained));
        assert_eq!(Arc::strong_count(retained_ref), 2);
        flight_free_texture_atlas_ref(retained.cast());
        let graph_owned = flight_get_particle_emitter3_d_atlas(emitter3d);
        let graph_owned_ref = &*graph_owned.cast::<flight_sdk::Ref<flight_sdk::TextureAtlas>>();
        assert_eq!(Arc::strong_count(graph_owned_ref), 2);
        flight_free_node(emitter3d);
        assert_eq!(Arc::strong_count(graph_owned_ref), 1);
        flight_free_texture_atlas_ref(graph_owned.cast());

        flight_free_node(emitter2d);
        flight_free_node(shape);
    }
}

#[test]
fn shape_node_data_accessors_retain_supported_ref_ownership() {
    unsafe {
        let shape = flight_create_shape();
        let morph_seed: flight_sdk::Ref<flight_sdk::PathMorph> =
            Arc::new(std::sync::RwLock::new(flight_sdk::PathMorph::default()));
        let morph_shape = flight_create_morph_shape(std::ptr::from_ref(&morph_seed).cast());
        let grid = flight_sdk::ShapeScale9Grid::default();
        let scale9_shape = flight_create_scale9_shape(std::ptr::from_ref(&grid));
        let wrong_kind = flight_create_sprite();

        let state = flight_create_shape_bounds_state();
        let state_ref = &*state.cast::<flight_sdk::Ref<flight_sdk::ShapeBoundsState>>();
        assert_eq!(Arc::strong_count(state_ref), 1);
        assert!(flight_set_shape_bounds_state(shape, state));
        assert!(flight_set_morph_shape_bounds_state(morph_shape, state));
        assert!(flight_set_scale9_shape_bounds_state(scale9_shape, state));
        assert_eq!(Arc::strong_count(state_ref), 4);
        assert!(!flight_set_shape_bounds_state(wrong_kind, state));
        assert!(!flight_set_shape_bounds_state(shape, std::ptr::null()));
        assert_eq!(Arc::strong_count(state_ref), 4);

        let retained_state = flight_get_morph_shape_bounds_state(morph_shape);
        let retained_state_ref =
            &*retained_state.cast::<flight_sdk::Ref<flight_sdk::ShapeBoundsState>>();
        assert!(Arc::ptr_eq(state_ref, retained_state_ref));
        assert_eq!(Arc::strong_count(retained_state_ref), 5);
        flight_free_shape_bounds_state_ref(state.cast());
        assert_eq!(Arc::strong_count(retained_state_ref), 4);

        let path = flight_create_path(-1);
        let path_ref = &*path.cast::<flight_sdk::Ref<flight_sdk::Path>>();
        assert_eq!(Arc::strong_count(path_ref), 1);
        assert!(flight_set_morph_shape_path(morph_shape, path));
        assert!(!flight_set_morph_shape_path(wrong_kind, path));
        assert_eq!(Arc::strong_count(path_ref), 2);
        let retained_path = flight_get_morph_shape_path(morph_shape);
        let retained_path_ref = &*retained_path.cast::<flight_sdk::Ref<flight_sdk::Path>>();
        assert!(Arc::ptr_eq(path_ref, retained_path_ref));
        assert_eq!(Arc::strong_count(retained_path_ref), 3);
        flight_free_path_ref(path.cast());
        assert_eq!(Arc::strong_count(retained_path_ref), 2);

        flight_set_morph_shape_progress(morph_shape, 0.625);
        assert_eq!(flight_get_morph_shape_progress(morph_shape), 0.625);
        assert_eq!(flight_get_morph_shape_progress(wrong_kind), 0.0);

        flight_free_node(shape);
        assert_eq!(Arc::strong_count(retained_state_ref), 3);
        flight_free_node(scale9_shape);
        assert_eq!(Arc::strong_count(retained_state_ref), 2);
        flight_free_node(morph_shape);
        assert_eq!(Arc::strong_count(retained_state_ref), 1);
        assert_eq!(Arc::strong_count(retained_path_ref), 1);
        flight_free_shape_bounds_state_ref(retained_state.cast());
        flight_free_path_ref(retained_path.cast());
        flight_free_node(wrong_kind);
    }
}

#[test]
fn bitmap_text_node_data_getters_match_sdk_setters_and_retain_glyph_source() {
    unsafe {
        let bitmap_text = flight_create_bitmap_text(std::ptr::null());
        let wrong_kind = flight_create_shape();

        flight_set_bitmap_text_align(bitmap_text, flight_sdk::BitmapTextAlign::Right as u32);
        assert_eq!(
            flight_get_bitmap_text_align(bitmap_text),
            flight_sdk::BitmapTextAlign::Right as u32
        );
        assert_eq!(flight_get_bitmap_text_align(wrong_kind), 0);

        let ellipsis = CString::new("...").unwrap();
        let text = CString::new("bitmap text").unwrap();
        flight_set_bitmap_text_ellipsis(bitmap_text, ellipsis.as_ptr());
        flight_set_bitmap_text_text(bitmap_text, text.as_ptr());
        let owned_ellipsis = flight_get_bitmap_text_ellipsis(bitmap_text);
        let owned_text = flight_get_bitmap_text_text(bitmap_text);
        assert_eq!(CStr::from_ptr(owned_ellipsis).to_bytes(), b"...");
        assert_eq!(CStr::from_ptr(owned_text).to_bytes(), b"bitmap text");
        flight_free_string(owned_ellipsis);
        flight_free_string(owned_text);

        flight_set_bitmap_text_letter_spacing(bitmap_text, 1.25);
        flight_set_bitmap_text_line_height(bitmap_text, 18.5);
        assert_eq!(flight_get_bitmap_text_letter_spacing(bitmap_text), 1.25);
        assert_eq!(flight_get_bitmap_text_line_height(bitmap_text), 18.5);

        flight_set_bitmap_text_max_lines(bitmap_text, 4);
        assert_eq!(flight_get_bitmap_text_max_lines(bitmap_text), 4);
        flight_set_bitmap_text_max_lines(bitmap_text, -1);
        assert_eq!(flight_get_bitmap_text_max_lines(bitmap_text), -1);
        assert_eq!(flight_get_bitmap_text_max_lines(wrong_kind), -1);

        flight_set_bitmap_text_wrap_width(bitmap_text, 320.0);
        assert_eq!(flight_get_bitmap_text_wrap_width(bitmap_text), 320.0);
        flight_set_bitmap_text_wrap_width(bitmap_text, f32::NAN);
        assert!(flight_get_bitmap_text_wrap_width(bitmap_text).is_nan());
        assert!(flight_get_bitmap_text_wrap_width(wrong_kind).is_nan());

        let glyph_source: flight_sdk::Ref<flight_sdk::GlyphSource> =
            Arc::new(std::sync::RwLock::new(flight_sdk::GlyphSource::default()));
        let glyph_source = Box::into_raw(Box::new(glyph_source));
        let glyph_source_ref = &*glyph_source;
        assert_eq!(Arc::strong_count(glyph_source_ref), 1);
        flight_set_bitmap_text_glyph_source(bitmap_text, glyph_source.cast());
        assert_eq!(Arc::strong_count(glyph_source_ref), 2);
        assert!(flight_get_bitmap_text_glyph_source(wrong_kind).is_null());

        let retained = flight_get_bitmap_text_glyph_source(bitmap_text);
        assert!(!retained.is_null());
        let retained_ref = &*retained.cast::<flight_sdk::Ref<flight_sdk::GlyphSource>>();
        assert!(Arc::ptr_eq(glyph_source_ref, retained_ref));
        assert_eq!(Arc::strong_count(retained_ref), 3);
        flight_free_glyph_source_ref(glyph_source);
        assert_eq!(Arc::strong_count(retained_ref), 2);
        flight_set_bitmap_text_glyph_source(bitmap_text, std::ptr::null());
        assert_eq!(Arc::strong_count(retained_ref), 1);

        flight_free_node(bitmap_text);
        assert_eq!(Arc::strong_count(retained_ref), 1);
        flight_free_glyph_source_ref(retained.cast());
        flight_free_node(wrong_kind);
    }
}

#[test]
fn tilemap_node_data_accessors_copy_values_and_retain_atlas_ownership() {
    unsafe {
        let tilemap = flight_create_tilemap();
        let wrong_kind = flight_create_shape();

        assert!(flight_set_tilemap_tile_width(tilemap, 16.0));
        assert!(flight_set_tilemap_tile_height(tilemap, 24.0));
        assert!(flight_set_tilemap_columns(tilemap, 7));
        assert!(flight_set_tilemap_rows(tilemap, 5));
        assert_eq!(flight_get_tilemap_columns(tilemap), 7);
        assert_eq!(flight_get_tilemap_rows(tilemap), 5);
        assert_eq!(flight_get_tilemap_tile_width(tilemap), 16.0);
        assert_eq!(flight_get_tilemap_tile_height(tilemap), 24.0);
        assert!(!flight_set_tilemap_columns(wrong_kind, 9));
        assert!(!flight_set_tilemap_rows(tilemap, -1));
        assert_eq!(flight_get_tilemap_columns(wrong_kind), 0);

        flight_resize_tilemap(tilemap, 2, 2);
        let mut tiles = [1_i16, 3, 5, 7];
        flight_set_tilemap_tiles(tilemap, tiles.as_ptr(), tiles.len(), 0, 0, 2, 2);
        tiles[0] = 9;
        flight_set_tilemap_tiles(wrong_kind, tiles.as_ptr(), tiles.len(), 0, 0, 2, 2);
        let mut copied = [0_i16; 4];
        let mut len = 0;
        assert!(flight_get_tilemap_tiles(
            tilemap,
            copied.as_mut_ptr(),
            copied.len(),
            &mut len,
        ));
        assert_eq!(len, 4);
        assert_eq!(copied, [1, 3, 5, 7]);

        let atlas = flight_create_texture_atlas();
        let atlas_ref = &*atlas.cast::<flight_sdk::Ref<flight_sdk::TextureAtlas>>();
        assert_eq!(Arc::strong_count(atlas_ref), 1);
        assert!(flight_get_tilemap_atlas(tilemap).is_null());
        assert!(flight_set_tilemap_atlas(tilemap, atlas));
        assert_eq!(Arc::strong_count(atlas_ref), 2);
        assert!(!flight_set_tilemap_atlas(wrong_kind, atlas));

        let retained = flight_get_tilemap_atlas(tilemap);
        assert!(!retained.is_null());
        let retained_ref = &*retained.cast::<flight_sdk::Ref<flight_sdk::TextureAtlas>>();
        assert!(Arc::ptr_eq(atlas_ref, retained_ref));
        assert_eq!(Arc::strong_count(retained_ref), 3);
        flight_free_texture_atlas_ref(atlas.cast());
        assert_eq!(Arc::strong_count(retained_ref), 2);
        assert!(flight_set_tilemap_atlas(tilemap, std::ptr::null()));
        assert_eq!(Arc::strong_count(retained_ref), 1);

        flight_free_node(tilemap);
        flight_free_texture_atlas_ref(retained.cast());
        flight_free_node(wrong_kind);
    }
}

#[test]
fn quad_batch_node_data_accessors_copy_values_and_retain_atlas_ownership() {
    unsafe {
        let batch = flight_create_quad_batch();
        let wrong_kind = flight_create_shape();

        assert_eq!(flight_append_quad_batch_instance(batch, 11, 1.0, 2.0), 0);
        assert_eq!(flight_append_quad_batch_instance(batch, 13, 3.0, 4.0), 1);
        assert_eq!(flight_get_quad_batch_instance_count(batch), 2);
        assert!(flight_set_quad_batch_instance_count(batch, 1));
        assert_eq!(flight_get_quad_batch_instance_count(batch), 1);
        assert!(flight_set_quad_batch_instance_count(batch, 2));
        assert_eq!(flight_get_quad_batch_instance_count(batch), 2);
        assert!(!flight_set_quad_batch_instance_count(wrong_kind, 3));

        flight_set_quad_batch_transform_type(
            batch,
            flight_sdk::QuadTransformType::Matrix3x2 as u32,
        );
        assert_eq!(
            flight_get_quad_batch_transform_type(batch),
            flight_sdk::QuadTransformType::Matrix3x2 as u32
        );

        let atlas = flight_create_texture_atlas();
        let atlas_ref = &*atlas.cast::<flight_sdk::Ref<flight_sdk::TextureAtlas>>();
        assert_eq!(Arc::strong_count(atlas_ref), 1);
        assert!(flight_get_quad_batch_atlas(batch).is_null());
        assert!(flight_set_quad_batch_atlas(batch, atlas));
        assert_eq!(Arc::strong_count(atlas_ref), 2);
        assert!(!flight_set_quad_batch_atlas(wrong_kind, atlas));

        let retained = flight_get_quad_batch_atlas(batch);
        assert!(!retained.is_null());
        let retained_ref = &*retained.cast::<flight_sdk::Ref<flight_sdk::TextureAtlas>>();
        assert!(Arc::ptr_eq(atlas_ref, retained_ref));
        assert_eq!(Arc::strong_count(retained_ref), 3);
        flight_free_texture_atlas_ref(atlas.cast());
        assert_eq!(Arc::strong_count(retained_ref), 2);
        assert!(flight_set_quad_batch_atlas(batch, std::ptr::null()));
        assert_eq!(Arc::strong_count(retained_ref), 1);

        flight_free_node(batch);
        flight_free_texture_atlas_ref(retained.cast());
        flight_free_node(wrong_kind);
    }
}

#[test]
fn quad_batch_buffer_and_material_snapshots_round_trip_without_resizing() {
    unsafe {
        let batch = flight_create_quad_batch();
        let tilemap = flight_create_tilemap();
        flight_resize_tilemap(tilemap, 2, 1);
        flight_append_quad_batch_instance(batch, 11, 1.0, 2.0);
        flight_append_quad_batch_instance(batch, 13, 3.0, 4.0);
        let mut id_len = 0;
        let mut transform_len = 0;
        assert!(flight_get_quad_batch_ids(
            batch,
            std::ptr::null_mut(),
            0,
            &mut id_len,
        ));
        assert!(flight_get_quad_batch_transforms(
            batch,
            std::ptr::null_mut(),
            0,
            &mut transform_len,
        ));
        assert!(id_len >= 2 && transform_len >= 4);
        let ids = vec![17; id_len];
        let transforms = vec![7.0; transform_len];
        let revision = flight_get_node_local_bounds_revision(batch);
        assert!(!flight_set_quad_batch_ids(batch, ids.as_ptr(), id_len - 1));
        assert!(!flight_set_quad_batch_transforms(
            tilemap,
            transforms.as_ptr(),
            transform_len,
        ));
        assert_eq!(flight_get_node_local_bounds_revision(batch), revision);
        assert!(flight_set_quad_batch_ids(batch, ids.as_ptr(), id_len));
        assert!(flight_set_quad_batch_transforms(
            batch,
            transforms.as_ptr(),
            transform_len,
        ));
        assert_eq!(
            flight_get_node_local_bounds_revision(batch),
            revision.wrapping_add(2)
        );
        assert_eq!(flight_get_quad_batch_instance_count(batch), 2);
        let mut read_ids = vec![0; id_len];
        let mut read_transforms = vec![0.0; transform_len];
        assert!(flight_get_quad_batch_ids(
            batch,
            read_ids.as_mut_ptr(),
            id_len,
            std::ptr::null_mut(),
        ));
        assert!(flight_get_quad_batch_transforms(
            batch,
            read_transforms.as_mut_ptr(),
            transform_len,
            std::ptr::null_mut(),
        ));
        assert_eq!(read_ids, ids);
        assert_eq!(read_transforms, transforms);

        assert!(flight_get_quad_batch_material_data(batch).is_null());
        flight_set_quad_batch_instance_tint(batch, 1, 0x11223344);
        let snapshot = flight_get_quad_batch_material_data(batch);
        assert_eq!(flight_get_node_material_data_list_len(snapshot), 2);
        assert!(flight_get_node_material_data_list_at(snapshot, 0).is_null());
        let tint = flight_get_node_material_data_list_at(snapshot, 1);
        assert!(!tint.is_null());
        let list = flight_create_node_material_data_list();
        assert!(flight_push_node_material_data_list(list, tint));
        assert!(flight_push_node_material_data_list(list, std::ptr::null()));
        assert!(flight_set_tilemap_material_data(tilemap, list));
        assert!(flight_set_quad_batch_material_data(batch, list));
        flight_free_node_material_data_list(list);
        flight_free_node_material_data_list(snapshot);
        flight_free_node(batch);

        let tile_snapshot = flight_get_tilemap_material_data(tilemap);
        assert_eq!(flight_get_node_material_data_list_len(tile_snapshot), 2);
        let retained_tint = flight_get_node_material_data_list_at(tile_snapshot, 0);
        assert!(Arc::ptr_eq(&*tint, &*retained_tint));
        assert!(flight_get_node_material_data_list_at(tile_snapshot, 1).is_null());
        assert!(flight_set_tilemap_material_data(tilemap, std::ptr::null()));
        assert!(flight_get_tilemap_material_data(tilemap).is_null());
        flight_free_node(tilemap);
        flight_free_node_material_data_list(tile_snapshot);
        flight_free_material_data_ref(tint);
        flight_free_material_data_ref(retained_tint);
    }
}

#[test]
fn node_field_mutation_is_locked_explicit_and_kind_safe() {
    unsafe {
        let sprite = flight_create_sprite();
        let before = [
            flight_get_node_appearance_revision(sprite),
            flight_get_node_local_bounds_revision(sprite),
            flight_get_node_local_content_revision(sprite),
            flight_get_node_local_transform_revision(sprite),
            flight_get_node_parent_reference_revision(sprite),
        ];
        assert!(flight_set_node_enabled(sprite, false));
        assert!(!flight_get_node_enabled(sprite));
        assert_eq!(
            [
                flight_get_node_appearance_revision(sprite),
                flight_get_node_local_bounds_revision(sprite),
                flight_get_node_local_content_revision(sprite),
                flight_get_node_local_transform_revision(sprite),
                flight_get_node_parent_reference_revision(sprite),
            ],
            before.map(|revision| revision.wrapping_add(1)),
            "the canonical SDK setter invalidates every node revision lane"
        );
        let after_sdk_enabled = [
            flight_get_node_appearance_revision(sprite),
            flight_get_node_local_bounds_revision(sprite),
            flight_get_node_local_content_revision(sprite),
            flight_get_node_local_transform_revision(sprite),
            flight_get_node_parent_reference_revision(sprite),
        ];
        assert!(flight_set_node_enabled_field(sprite, true));
        assert!(flight_get_node_enabled(sprite));
        assert_eq!(
            [
                flight_get_node_appearance_revision(sprite),
                flight_get_node_local_bounds_revision(sprite),
                flight_get_node_local_content_revision(sprite),
                flight_get_node_local_transform_revision(sprite),
                flight_get_node_parent_reference_revision(sprite),
            ],
            after_sdk_enabled,
            "the collision-only raw field setter does not invalidate"
        );
        assert!(flight_set_node2d_x(sprite, 12.5));
        assert_eq!(flight_get_node2d_x(sprite), 12.5);
        assert_eq!(
            flight_get_node_local_transform_revision(sprite),
            after_sdk_enabled[3]
        );
        flight_invalidate_node_local_transform(sprite);
        assert_eq!(
            flight_get_node_local_transform_revision(sprite),
            after_sdk_enabled[3].wrapping_add(1)
        );

        let name = CString::new("sprite-name").unwrap();
        assert!(flight_set_node_name(sprite, name.as_ptr()));
        let copied_name = flight_get_node_name(sprite);
        assert!(!copied_name.is_null());
        assert_eq!(CStr::from_ptr(copied_name).to_bytes(), b"sprite-name");
        flight_free_string(copied_name);
        assert!(flight_set_node_name(sprite, std::ptr::null()));
        assert!(flight_get_node_name(sprite).is_null());
        let invalid_utf8 = CString::from_vec_with_nul_unchecked(vec![0xff, 0]);
        assert!(!flight_set_node_name(sprite, invalid_utf8.as_ptr()));
        (*sprite)
            .node
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .node_fields_mut()
            .name = Some("interior\0nul".to_string());
        assert!(flight_get_node_name(sprite).is_null());
        assert!(flight_set_node_name(sprite, std::ptr::null()));

        let kind = CString::new("ffi-test-kind").unwrap();
        assert!(flight_set_node_kind(sprite, kind.as_ptr()));
        let copied_kind = flight_get_node_kind(sprite);
        assert_eq!(CStr::from_ptr(copied_kind).to_bytes(), b"ffi-test-kind");
        flight_free_string(copied_kind);

        assert!(!flight_has_node2d_blend_mode(sprite));
        assert_eq!(flight_get_node2d_blend_mode(sprite), -1);
        assert!(flight_set_node2d_blend_mode(sprite, 5, true));
        assert!(flight_has_node2d_blend_mode(sprite));
        assert_eq!(flight_get_node2d_blend_mode(sprite), 5);
        assert!(!flight_set_node2d_blend_mode(sprite, 99, true));
        assert_eq!(flight_get_node2d_blend_mode(sprite), 5);
        assert!(flight_set_node2d_blend_mode(sprite, 99, false));
        assert!(!flight_has_node2d_blend_mode(sprite));

        assert!(flight_get_text_label_string(sprite).is_null());
        assert_eq!(flight_get_node3d_position_x(sprite), 0.0);
        assert!(!flight_set_node3d_position_x(sprite, 7.0));
        assert_eq!(flight_get_node2d_x(sprite), 12.5);

        let node3d = flight_create_particle_emitter_3d();
        assert!(flight_set_node3d_position_x(node3d, 7.0));
        assert_eq!(flight_get_node3d_position_x(node3d), 7.0);
        let node3d_appearance = flight_get_node_appearance_revision(node3d);
        assert!(flight_set_node3d_alpha(node3d, 0.5));
        assert_eq!(flight_get_node3d_alpha(node3d), 0.5);
        assert_eq!(
            flight_get_node_appearance_revision(node3d),
            node3d_appearance.wrapping_add(1)
        );
        assert!(flight_set_node3d_alpha_field(node3d, 0.25));
        assert_eq!(flight_get_node3d_alpha(node3d), 0.25);
        assert_eq!(
            flight_get_node_appearance_revision(node3d),
            node3d_appearance.wrapping_add(1),
            "the node3d alpha field lane does not invalidate"
        );
        assert!(!flight_set_node3d_alpha(sprite, 0.5));
        assert!(!flight_set_node3d_alpha_field(sprite, 0.5));
        assert_eq!(flight_get_node2d_x(node3d), 0.0);
        assert!(!flight_set_node2d_x(node3d, 3.0));
        assert!(!flight_set_node2d_clip(node3d, std::ptr::null()));
        let clip_appearance = flight_get_node_appearance_revision(sprite);
        assert!(flight_set_node2d_clip(sprite, std::ptr::null()));
        assert_eq!(
            flight_get_node_appearance_revision(sprite),
            clip_appearance.wrapping_add(1),
            "the SDK clip setter invalidates appearance"
        );

        flight_free_node(node3d);
        flight_free_node(sprite);
    }
}

#[test]
fn node_field_optional_node2d_slice_preserves_null_elements_and_rejects_malformed_inputs() {
    unsafe {
        let sprite = flight_create_sprite();
        let node3d = flight_create_particle_emitter_3d();
        let artboard = flight_sdk::RiveArtboardGraph::default();
        let rebuilds: std::collections::HashMap<usize, flight_sdk::RiveRebuild> =
            Default::default();
        let range = flight_sdk::RiveObjectRange { end: 0, start: 0 };
        let call = |ptr: *const *const FlightNode, len: usize| {
            flight_create_rive_animation_clips(
                std::ptr::null(),
                0,
                &range,
                ptr,
                len,
                &artboard,
                (&rebuilds as *const std::collections::HashMap<usize, flight_sdk::RiveRebuild>)
                    .cast(),
                std::ptr::null(),
                std::ptr::null_mut(),
            )
        };

        let nodes = [
            std::ptr::null(),
            sprite as *const FlightNode,
            std::ptr::null(),
        ];
        let result = call(nodes.as_ptr(), nodes.len());
        assert!(!result.is_null(), "NULL elements lower to None");
        assert_eq!(flight_create_rive_animation_clips_result_len(result), 0);
        flight_create_rive_animation_clips_result_free(result.cast());

        let empty = call(std::ptr::null(), 0);
        assert!(!empty.is_null(), "NULL with zero length is an empty slice");
        flight_create_rive_animation_clips_result_free(empty.cast());
        assert!(
            call(std::ptr::null(), 2).is_null(),
            "NULL with non-zero length is rejected"
        );
        let wrong_kind = [sprite as *const FlightNode, node3d as *const FlightNode];
        assert!(
            call(wrong_kind.as_ptr(), wrong_kind.len()).is_null(),
            "a non-2D element is rejected before the SDK call"
        );

        flight_free_node(node3d);
        flight_free_node(sprite);
    }
}

#[test]
fn ref_only_struct_accessors_borrow_the_ref_handle() {
    unsafe {
        let clock = flight_create_clock();
        assert!(!clock.is_null());
        assert_eq!(flight_set_clock_elapsed(clock, 4.25), 4.25);
        assert_eq!(flight_get_clock_elapsed(clock), 4.25);
        assert!(flight_get_clock_parent(clock).is_null());
        flight_free_clock_ref(clock.cast::<flight_sdk::Ref<flight_sdk::Clock>>());
    }
}

#[test]
fn wrong_handle_and_null_ref_only_inputs_return_their_typed_sentinels() {
    unsafe {
        let sprite = flight_create_sprite();
        let mut page_count = usize::MAX;
        assert!(flight_get_bitmap_text_pages(sprite, &mut page_count).is_null());
        assert_eq!(page_count, usize::MAX);

        let mut first = i32::MAX;
        let mut second = i32::MAX;
        assert!(!flight_get_index_range_for_cluster(
            std::ptr::null(),
            0,
            0,
            &mut first,
            &mut second,
        ));
        assert_eq!((first, second), (i32::MAX, i32::MAX));
        flight_free_node(sprite);
    }
}

#[test]
fn material_data_color_scale_bias_readback_refuses_another_material_type() {
    unsafe {
        let tint: flight_sdk::Ref<dyn flight_sdk::MaterialData> = Arc::new(std::sync::RwLock::new(
            flight_sdk::TintMaterialData::default(),
        ));
        assert!(flight_get_material_data_color_scale_bias(&tint).is_null());

        let authored = flight_create_color_scale_bias();
        (*authored).red_scale = 0.5;
        let handle = flight_color_scale_bias_into_material_data_ref(authored);
        let read = flight_get_material_data_color_scale_bias(handle);
        assert!(!read.is_null());
        assert_eq!((*read).red_scale, 0.5);
        flight_free_color_scale_bias(read);
        flight_free_material_data_ref(handle);
    }
}
