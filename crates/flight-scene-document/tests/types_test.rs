//! flight-compiler: rust-only
//! Checks Rust schema registry map initialization.

use flight_scene_document::contract::*;

mod create_flight_document_schema_registry {
    use super::*;

    #[test]
    fn creates_empty_schema_maps() {
        let schemas = create_flight_document_schema_registry();
        assert!(
            schemas
                .interactive_state_extension_schemas
                .entries
                .is_empty()
        );
        assert!(
            schemas
                .interactive_state_transition_schemas
                .entries
                .is_empty()
        );
        assert!(schemas.node_schemas.entries.is_empty());
        assert!(schemas.resource_schemas.entries.is_empty());
        assert!(schemas.shape_command_schemas.entries.is_empty());
    }
}
