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
