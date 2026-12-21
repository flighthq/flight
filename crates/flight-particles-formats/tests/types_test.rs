//! flight-compiler: rust-only
//! Rust accessors expose format constants and optional result fields.

use flight_particles_formats::{libgdx_particle_format_kind, particles_requirement_key_namespace};

mod get_particle_config_parse_result_format {
    use flight_particles_formats::{
        create_particle_format_registry, get_particle_config_parse_result_format,
        parse_particle_config_document, register_built_in_particle_formats,
    };

    #[test]
    fn returns_the_format_recorded_by_the_parser() {
        let mut registry = create_particle_format_registry();
        register_built_in_particle_formats(&mut registry);

        let known = parse_particle_config_document(&registry, "Particle Effect\n", None);
        assert_eq!(
            get_particle_config_parse_result_format(&known),
            Some("Libgdx")
        );

        let unknown = parse_particle_config_document(&registry, "unrecognized", None);
        assert_eq!(get_particle_config_parse_result_format(&unknown), None);
    }
}

mod get_particle_serialize_result_text {
    use flight_particles_formats::{
        get_particle_serialize_result_text, parse_pixi_particle, serialize_spine_particle_document,
    };

    #[test]
    fn returns_text_for_present_results_including_empty_text() {
        let config = parse_pixi_particle("{}");
        let mut result = serialize_spine_particle_document(&config, None);
        assert!(!result.text.is_empty());
        assert_eq!(
            get_particle_serialize_result_text(Some(&result)),
            Some(result.text.as_str())
        );

        result.text.clear();
        assert_eq!(get_particle_serialize_result_text(Some(&result)), Some(""));
        assert_eq!(get_particle_serialize_result_text(None), None);
    }
}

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
