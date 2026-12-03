use super::*;

// The x of the gizmo's handle root in the overlay scene: the screen position update_gizmo projects
// through the gizmo's camera.
unsafe fn get_gizmo_handle_root_x(scene: *const std::ffi::c_void) -> f64 {
    let scene = unsafe { &*(scene as *const flight_sdk::Ref<flight_sdk::Scene2D>) };
    let root: flight_sdk::NodeRef = scene.read().unwrap().root.clone();
    let gizmo_root = flight_sdk::get_node_child_by_name(&root, "GizmoRoot").unwrap();
    let handle_root = flight_sdk::get_node_child_by_name(&gizmo_root, "GizmoHandleRoot").unwrap();
    let handle_root = flight_sdk::as_node2d_ref(&handle_root).unwrap();
    let handle_root = handle_root.read().unwrap();
    return flight_sdk::Node2D::node2d_fields(&*handle_root).x;
}

#[test]
fn gizmo_options_share_the_callers_camera_scene_and_selection_handles() {
    unsafe {
        let camera = flight_create_camera_2d();
        let scene = flight_create_scene2d();
        let selection = flight_create_selection_state();
        let features = flight_create_node2d_gizmo_features();
        let options =
            flight_create_gizmo_create_options(camera, features, scene, selection, 600.0, 800.0);
        assert!(!options.is_null());

        let options_value = &*options;
        assert!(std::sync::Arc::ptr_eq(
            &options_value.camera,
            &*(camera as *const flight_sdk::Ref<flight_sdk::Camera2D>)
        ));
        assert!(std::sync::Arc::ptr_eq(
            &options_value.overlay_scene,
            &*(scene as *const flight_sdk::Ref<flight_sdk::Scene2D>)
        ));
        assert!(std::sync::Arc::ptr_eq(
            &options_value.selection,
            &*(selection as *const flight_sdk::Ref<flight_sdk::SelectionState>)
        ));

        flight_free_gizmo_create_options(options);
        flight_free_gizmo_node2_dfeatures(features);
        flight_free_selection_state(selection as *mut _);
        flight_free_scene2_d_ref(scene as *mut _);
        flight_free_camera2_d(camera as *mut _);
    }
}

#[test]
fn gizmo_follows_the_callers_camera_after_the_caller_releases_its_handles() {
    unsafe {
        let camera = flight_create_camera_2d();
        let scene = flight_create_scene2d();
        let selection = flight_create_selection_state();
        let features = flight_create_node2d_gizmo_features();
        let node = flight_create_display_object();
        flight_add_node_to_selection(selection, node);
        let options =
            flight_create_gizmo_create_options(camera, features, scene, selection, 600.0, 800.0);
        let gizmo = flight_create_gizmo_state(options);
        assert!(!gizmo.is_null());

        flight_update_gizmo(gizmo);
        let before = get_gizmo_handle_root_x(scene);
        assert_eq!(flight_get_camera2_d_zoom(camera), 1.0);
        assert_eq!(flight_set_camera2_d_x(camera, 50.0), 50.0);
        flight_update_gizmo(gizmo);
        // The gizmo projects through the caller's camera itself, not a copy of it.
        assert_eq!(get_gizmo_handle_root_x(scene), before - 50.0);

        // The caller releases its handles first; the gizmo keeps the shared values alive.
        flight_free_gizmo_create_options(options);
        flight_free_selection_state(selection as *mut _);
        flight_free_camera2_d(camera as *mut _);
        flight_update_gizmo(gizmo);
        assert_eq!(get_gizmo_handle_root_x(scene), before - 50.0);

        flight_dispose_gizmo_state(gizmo);
        flight_free_gizmo_state(gizmo);
        flight_free_gizmo_node2_dfeatures(features);
        flight_free_node(node);
        flight_free_scene2_d_ref(scene as *mut _);
    }
}
