//! flight-compiler: target-native

use flight_particles_formats::{libgdx_particle_format_kind, particles_requirement_key_namespace};

mod libgdx_particle_format_kind {
    use super::*;

    #[test]
    fn returns_the_libgdx_particle_format_kind() {
        assert_eq!(libgdx_particle_format_kind(), "Libgdx");
    }
}

mod particle_designer_format_kind {
    use flight_particles_formats::particle_designer_format_kind;

    #[test]
    fn returns_the_particle_designer_format_kind() {
        assert_eq!(particle_designer_format_kind(), "ParticleDesigner");
    }
}

mod particles_requirement_key_namespace {
    use super::*;

    #[test]
    fn returns_the_particle_requirement_key_namespace() {
        assert_eq!(particles_requirement_key_namespace(), "particles");
    }
}

mod pixi_particle_format_kind {
    use flight_particles_formats::pixi_particle_format_kind;

    #[test]
    fn returns_the_pixi_particle_format_kind() {
        assert_eq!(pixi_particle_format_kind(), "Pixi");
    }
}

mod spine_particle_format_kind {
    use flight_particles_formats::spine_particle_format_kind;

    #[test]
    fn returns_the_spine_particle_format_kind() {
        assert_eq!(spine_particle_format_kind(), "Spine");
    }
}

mod starling_pex_format_kind {
    use flight_particles_formats::starling_pex_format_kind;

    #[test]
    fn returns_the_starling_pex_format_kind() {
        assert_eq!(starling_pex_format_kind(), "StarlingPex");
    }
}

mod unity_particle_format_kind {
    use flight_particles_formats::unity_particle_format_kind;

    #[test]
    fn returns_the_unity_particle_format_kind() {
        assert_eq!(unity_particle_format_kind(), "Unity");
    }
}
