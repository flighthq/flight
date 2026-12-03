use super::*;

#[test]
fn gltf_draco_registry_reaches_non_host_registry_consumers() {
    unsafe {
        let registry = flight_create_gltf_draco_registry();
        assert!(!registry.is_null());
        assert!(!flight_has_gltf_draco_decoder(registry));
        assert!(flight_get_gltf_draco_decoder(registry).is_null());

        flight_unregister_gltf_draco_decoder(registry);
        assert!(!flight_has_gltf_draco_decoder(registry));

        flight_free_gltf_draco_registry(registry);
    }
}

#[test]
fn obj_material_library_exposes_borrowed_material_consumers() {
    unsafe {
        let source = std::ffi::CString::new("newmtl Matte\nKd 1 0 0\n").unwrap();
        let library = flight_parse_obj_material_library(source.as_ptr(), std::ptr::null_mut());
        assert!(!library.is_null());
        assert_eq!(flight_get_obj_material_library_length(library), 1);

        let material = flight_get_obj_material_library_material(library, 0);
        assert!(!material.is_null());
        assert!(flight_get_obj_material_library_material(library, 1).is_null());
        assert!(!flight_has_obj_pbr_directives(material));

        let name = flight_get_obj_material_name(material);
        assert!(!name.is_null());
        assert_eq!(std::ffi::CStr::from_ptr(name).to_bytes(), b"Matte");
        flight_free_string(name);
        flight_free_obj_material_library(library);
    }
}

#[test]
fn byte_backed_array_buffer_view_reaches_glb_consumers() {
    unsafe {
        let view = flight_create_array_buffer_view_from_bytes(std::ptr::null(), 0);
        assert!(!view.is_null());
        assert_eq!(flight_get_array_buffer_view_byte_offset(view), 0);
        assert_eq!(flight_get_array_buffer_view_byte_length(view), 0);

        let document = flight_parse_glb(view, std::ptr::null(), std::ptr::null());
        let scene = flight_create_scene3d_from_glb(view, std::ptr::null(), std::ptr::null());
        let scenes = flight_create_scene3ds_from_glb(view, std::ptr::null(), std::ptr::null());
        assert!(!document.is_null());
        assert!(!scene.is_null());
        assert!(!scenes.is_null());

        flight_create_scene3ds_from_glb_result_free(scenes.cast());
        flight_free_scene3_d(scene);
        flight_free_scene3_ddocument_ref(document.cast());
        flight_free_array_buffer_view(view);
    }
}

#[test]
fn uint8_array_ref_reaches_awd2_rehydration() {
    unsafe {
        let source = flight_create_uint8_array_ref(std::ptr::null(), 0);
        assert!(!source.is_null());
        assert!(
            flight_rehydrate_awd2_body(
                source,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
            )
            .is_null()
        );
        flight_free_uint8_array_ref(source.cast());
    }
}

#[test]
fn awd2_options_reach_parse_scene_and_merge_consumers() {
    unsafe {
        let source = flight_create_uint8_array_ref(std::ptr::null(), 0);
        let options = flight_create_awd2_parse_options_with_all_handlers();
        let fragment = flight_create_empty_awd2_parse_options_fragment();
        assert!(!source.is_null());
        assert!(!options.is_null());
        assert!(!fragment.is_null());

        let document = flight_parse_awd2(source, options, std::ptr::null());
        let scene = flight_create_scene3d_from_awd2(source, options, std::ptr::null());
        assert!(!document.is_null());
        assert!(!scene.is_null());
        flight_merge_awd2_parse_options(options, fragment, 1);

        flight_free_scene3_d(scene);
        flight_free_scene3_ddocument_ref(document.cast());
        flight_free_awd2_parse_options_fragment(fragment);
        flight_free_awd2_parse_options(options);
        flight_free_uint8_array_ref(source.cast());
    }
}
