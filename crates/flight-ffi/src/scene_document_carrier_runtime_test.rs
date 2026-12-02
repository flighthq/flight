use super::*;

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
