//! flight-compiler: rust-only

use flight_tilemap_formats::*;

mod tilemap_requirement_key_namespace {
    use super::*;

    #[test]
    fn returns_the_tilemap_requirement_key_namespace() {
        assert_eq!(tilemap_requirement_key_namespace(), "tilemap");
        assert_eq!(
            tilemap_requirement_key_namespace(),
            TILEMAP_REQUIREMENT_KEY_NAMESPACE
        );
    }
}
