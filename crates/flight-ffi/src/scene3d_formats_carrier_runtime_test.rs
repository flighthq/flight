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
