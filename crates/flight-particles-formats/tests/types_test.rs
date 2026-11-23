//! flight-compiler: target-native

use flight_particles_formats::particles_requirement_key_namespace;

mod particles_requirement_key_namespace {
    use super::*;

    #[test]
    fn returns_the_particle_requirement_key_namespace() {
        assert_eq!(particles_requirement_key_namespace(), "particles");
    }
}
