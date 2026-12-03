use super::*;

#[test]
fn scene3d_document_records_reach_generated_accessors() {
    unsafe {
        let camera = flight_create_scene3d_document_camera();
        assert!(!camera.is_null());
        assert_eq!(flight_get_scene3_ddocument_camera_far(camera), 1000.0);
        assert_eq!(flight_get_scene3_ddocument_camera_near(camera), 0.1);
        assert!(!flight_has_scene3_ddocument_camera_name(camera));
        assert!(!flight_has_scene3_ddocument_camera_node(camera));

        let light = flight_create_scene3d_document_light();
        assert!(!light.is_null());
        assert!(!flight_has_scene3_ddocument_light_name(light));
        assert!(!flight_has_scene3_ddocument_light_node(light));

        flight_free_scene3d_document_light(light);
        flight_free_scene3d_document_camera(camera);
    }
}

#[test]
fn empty_layout_carriers_reach_layout_consumers() {
    unsafe {
        let descriptor = flight_create_empty_flight_document_layout_descriptor();
        let document_node = flight_create_flight_document_node();
        let materialized_nodes = flight_create_empty_flight_document_materialized_nodes();
        assert!(!descriptor.is_null());
        assert!(!document_node.is_null());
        assert!(!materialized_nodes.is_null());

        let refusal = flight_check_flight_document_layout_targets(descriptor, 1, document_node, 0);
        assert!(!refusal.is_null());
        let bindings = flight_create_flight_document_layout_bindings(
            descriptor,
            1,
            document_node,
            materialized_nodes,
        );
        assert!(!bindings.is_null());
        assert_eq!(
            flight_create_flight_document_layout_bindings_result_len(bindings),
            1
        );

        let live_root = flight_create_sprite();
        let binding = flight_create_empty_flight_document_layout_binding();
        let written_nodes = flight_create_empty_flight_document_written_nodes();
        assert!(!live_root.is_null());
        assert!(!binding.is_null());
        assert!(!written_nodes.is_null());
        let written = flight_write_flight_document_layout_bindings(
            std::ptr::null(),
            0,
            live_root,
            written_nodes,
        );
        assert!(!written.is_null());
        assert_eq!(
            flight_write_flight_document_layout_bindings_result_len(written),
            0
        );

        flight_write_flight_document_layout_bindings_result_free(written.cast());
        flight_free_flight_document_written_nodes(written_nodes);
        flight_free_flight_document_layout_binding(binding);
        flight_free_node(live_root);
        flight_create_flight_document_layout_bindings_result_free(bindings.cast());
        flight_free_flight_document_refusal_explanation(refusal);
        flight_free_flight_document_materialized_nodes(materialized_nodes);
        flight_free_flight_document_node(document_node);
        flight_free_flight_document_layout_descriptor(descriptor);
    }
}

#[test]
fn interactive_state_binding_reaches_metadata_consumers() {
    unsafe {
        let node = flight_create_sprite();
        assert!(!node.is_null());
        let binding = flight_create_flight_document_interactive_state_binding(node);
        assert!(!binding.is_null());

        let lookup = flight_create_interactive_state_binding_lookup(binding, 1);
        let used_bindings = flight_create_flight_document_binding_key_set();
        let schemas = flight_create_flight_document_schema_registry();
        assert!(!lookup.is_null());
        assert!(!used_bindings.is_null());
        assert!(!schemas.is_null());

        let metadata = flight_read_interactive_state_binding_metadata(
            node,
            lookup,
            used_bindings.cast(),
            schemas,
        );
        assert!(!metadata.is_null());
        let used_bindings_ref = &*used_bindings;
        assert_eq!(used_bindings_ref.len(), 1);
        flight_assert_all_interactive_state_bindings_used(lookup, used_bindings.cast());

        flight_free_flight_document_interactive_state_metadata(metadata);
        flight_free_flight_document_schema_registry(schemas);
        flight_free_flight_document_binding_key_set(used_bindings);
        flight_free_flight_document_interactive_state_binding_lookup(lookup);
        flight_free_flight_document_interactive_state_binding(binding);
        flight_free_node(node);
    }
}

#[test]
fn synthetic_flight_document_reaches_text_consumer() {
    unsafe {
        let document = flight_create_synthetic_flight_document();
        assert!(!document.is_null());
        assert_eq!(flight_get_flight_document_default_scene(document), 0);
        assert_eq!(flight_get_flight_document_version(document), 1.0);

        let text = flight_format_flight_document_text(document);
        assert!(!text.is_null());
        let text_ref = &*text;
        assert!(text_ref.contains("kind: Scene2D"));
        assert!(text_ref.contains("kind: DisplayObject"));

        flight_free_flight_document_text(text);
        flight_free_flight_document(document);
    }
}
