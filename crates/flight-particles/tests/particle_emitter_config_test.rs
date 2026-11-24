//! flight-compiler: target-native

use flight_particles::*;

mod create_particle_emitter_config {
    use super::*;

    #[test]
    fn returns_defaults_when_called_with_no_arguments() {
        let config = create_particle_emitter_config(None);
        assert_eq!(config.alpha_end, 0.0);
        assert_eq!(config.alpha_start, 1.0);
        assert_eq!(config.burst_count, 0.0);
        assert_eq!(config.burst_interval, 0.0);
        assert_eq!(config.duration, 0.0);
        assert_eq!(config.looping, true);
        assert_eq!(config.color_end_r, 1.0);
        assert_eq!(config.color_end_g, 1.0);
        assert_eq!(config.color_end_b, 1.0);
        assert_eq!(config.color_start_r, 1.0);
        assert_eq!(config.color_start_g, 1.0);
        assert_eq!(config.color_start_b, 1.0);
        assert_eq!(config.direction_x, 0.0);
        assert_eq!(config.direction_y, -1.0);
        assert_eq!(config.emitter_shape, EmitterShape::Point);
        assert_eq!(config.emitter_radius, 0.0);
        assert_eq!(config.emitter_width, 0.0);
        assert_eq!(config.emitter_height, 0.0);
        assert_eq!(config.frame_count, 1.0);
        assert_eq!(config.frame_rate, 12.0);
        assert_eq!(config.direction_z, 0.0);
        assert_eq!(config.emitter_cone_angle, 0.0);
        assert_eq!(config.emitter_depth, 0.0);
        assert_eq!(config.gravity_x, 0.0);
        assert_eq!(config.gravity_y, 0.0);
        assert_eq!(config.gravity_z, 0.0);
        assert_eq!(config.lifetime_max, 1.0);
        assert_eq!(config.lifetime_min, 0.5);
        assert_eq!(config.max_particles, 1000.0);
        assert_eq!(config.region_id_max, 1.0);
        assert_eq!(config.region_id_min, 0.0);
        assert_eq!(config.rotation_speed_min, 0.0);
        assert_eq!(config.rotation_speed_max, 0.0);
        assert_eq!(config.scale_end, 1.0);
        assert_eq!(config.velocity_inheritance, 0.0);
        assert_eq!(config.world_space, false);
        assert!(config.blend_mode.is_none());
        assert_eq!(config.color_start_variance_r, 0.0);
        assert_eq!(config.color_start_variance_g, 0.0);
        assert_eq!(config.color_start_variance_b, 0.0);
        assert_eq!(config.color_end_variance_r, 0.0);
        assert_eq!(config.color_end_variance_g, 0.0);
        assert_eq!(config.color_end_variance_b, 0.0);
        assert_eq!(config.scale_max, 1.0);
        assert_eq!(config.scale_min, 1.0);
        assert_eq!(config.speed_max, 100.0);
        assert_eq!(config.speed_min, 50.0);
        assert_eq!(config.spawn_rate, 10.0);
        assert_eq!(config.spread, std::f32::consts::PI);
    }

    #[test]
    fn overrides_individual_fields() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            spawn_rate: Some(60.0),
            max_particles: Some(500.0),
            ..create_particle_emitter_config_options()
        }));
        assert_eq!(config.spawn_rate, 60.0);
        assert_eq!(config.max_particles, 500.0);
        assert_eq!(config.alpha_end, 0.0); // other fields still default
    }

    #[test]
    fn returns_a_new_object_each_call() {
        let a = create_particle_emitter_config(None);
        let b = create_particle_emitter_config(None);
        // They are equal by value but are distinct allocations.
        assert_eq!(a.spawn_rate, b.spawn_rate);
    }
}

mod create_particle_emitter_config_options {
    use super::*;

    #[test]
    fn returns_all_none_fields() {
        let opts = create_particle_emitter_config_options();
        assert!(opts.spawn_rate.is_none());
        assert!(opts.max_particles.is_none());
        assert!(opts.alpha_start.is_none());
        assert!(opts.blend_mode.is_none());
        assert!(opts.emitter_shape.is_none());
    }
}

mod get_particle_emitter_config_alpha_end {
    use super::*;

    #[test]
    fn copies_the_fractional_end_alpha() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            alpha_end: Some(0.1875),
            alpha_start: Some(0.8125),
            ..create_particle_emitter_config_options()
        }));
        let alpha_end: f32 = get_particle_emitter_config_alpha_end(&config);
        drop(config);
        assert_eq!(alpha_end, 0.1875);
    }
}

mod get_particle_emitter_config_alpha_start {
    use super::*;

    #[test]
    fn copies_the_fractional_start_alpha() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            alpha_end: Some(0.1875),
            alpha_start: Some(0.8125),
            ..create_particle_emitter_config_options()
        }));
        let alpha_start: f32 = get_particle_emitter_config_alpha_start(&config);
        drop(config);
        assert_eq!(alpha_start, 0.8125);
    }
}

mod get_particle_emitter_config_burst_count {
    use super::*;

    #[test]
    fn copies_the_fractional_burst_count() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            burst_count: Some(7.375),
            ..create_particle_emitter_config_options()
        }));
        let burst_count: f32 = get_particle_emitter_config_burst_count(&config);
        drop(config);
        assert_eq!(burst_count, 7.375);
    }
}

mod get_particle_emitter_config_burst_interval {
    use super::*;

    #[test]
    fn copies_the_fractional_burst_interval() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            burst_interval: Some(0.625),
            ..create_particle_emitter_config_options()
        }));
        let burst_interval: f32 = get_particle_emitter_config_burst_interval(&config);
        drop(config);
        assert_eq!(burst_interval, 0.625);
    }
}

mod get_particle_emitter_config_color_end_b {
    use super::*;

    #[test]
    fn copies_the_fractional_end_color_blue() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_end_b: Some(0.1875),
            color_end_g: Some(0.4375),
            color_end_r: Some(0.8125),
            ..create_particle_emitter_config_options()
        }));
        let blue: f32 = get_particle_emitter_config_color_end_b(&config);
        drop(config);
        assert_eq!(blue, 0.1875);
    }
}

mod get_particle_emitter_config_color_end_g {
    use super::*;

    #[test]
    fn copies_the_fractional_end_color_green() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_end_b: Some(0.1875),
            color_end_g: Some(0.4375),
            color_end_r: Some(0.8125),
            ..create_particle_emitter_config_options()
        }));
        let green: f32 = get_particle_emitter_config_color_end_g(&config);
        drop(config);
        assert_eq!(green, 0.4375);
    }
}

mod get_particle_emitter_config_color_end_r {
    use super::*;

    #[test]
    fn copies_the_fractional_end_color_red() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_end_b: Some(0.1875),
            color_end_g: Some(0.4375),
            color_end_r: Some(0.8125),
            ..create_particle_emitter_config_options()
        }));
        let red: f32 = get_particle_emitter_config_color_end_r(&config);
        drop(config);
        assert_eq!(red, 0.8125);
    }
}

mod get_particle_emitter_config_color_end_variance_b {
    use super::*;

    #[test]
    fn copies_the_fractional_end_color_blue_variance() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_end_variance_b: Some(0.0625),
            color_end_variance_g: Some(0.15625),
            color_end_variance_r: Some(0.28125),
            ..create_particle_emitter_config_options()
        }));
        let blue_variance: f32 = get_particle_emitter_config_color_end_variance_b(&config);
        drop(config);
        assert_eq!(blue_variance, 0.0625);
    }
}

mod get_particle_emitter_config_color_end_variance_g {
    use super::*;

    #[test]
    fn copies_the_fractional_end_color_green_variance() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_end_variance_b: Some(0.0625),
            color_end_variance_g: Some(0.15625),
            color_end_variance_r: Some(0.28125),
            ..create_particle_emitter_config_options()
        }));
        let green_variance: f32 = get_particle_emitter_config_color_end_variance_g(&config);
        drop(config);
        assert_eq!(green_variance, 0.15625);
    }
}

mod get_particle_emitter_config_color_end_variance_r {
    use super::*;

    #[test]
    fn copies_the_fractional_end_color_red_variance() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_end_variance_b: Some(0.0625),
            color_end_variance_g: Some(0.15625),
            color_end_variance_r: Some(0.28125),
            ..create_particle_emitter_config_options()
        }));
        let red_variance: f32 = get_particle_emitter_config_color_end_variance_r(&config);
        drop(config);
        assert_eq!(red_variance, 0.28125);
    }
}

mod get_particle_emitter_config_color_start_b {
    use super::*;

    #[test]
    fn copies_the_fractional_start_color_blue() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_start_b: Some(0.6875),
            color_start_g: Some(0.3125),
            color_start_r: Some(0.875),
            ..create_particle_emitter_config_options()
        }));
        let blue: f32 = get_particle_emitter_config_color_start_b(&config);
        drop(config);
        assert_eq!(blue, 0.6875);
    }
}

mod get_particle_emitter_config_color_start_g {
    use super::*;

    #[test]
    fn copies_the_fractional_start_color_green() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_start_b: Some(0.6875),
            color_start_g: Some(0.3125),
            color_start_r: Some(0.875),
            ..create_particle_emitter_config_options()
        }));
        let green: f32 = get_particle_emitter_config_color_start_g(&config);
        drop(config);
        assert_eq!(green, 0.3125);
    }
}

mod get_particle_emitter_config_color_start_r {
    use super::*;

    #[test]
    fn copies_the_fractional_start_color_red() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_start_b: Some(0.6875),
            color_start_g: Some(0.3125),
            color_start_r: Some(0.875),
            ..create_particle_emitter_config_options()
        }));
        let red: f32 = get_particle_emitter_config_color_start_r(&config);
        drop(config);
        assert_eq!(red, 0.875);
    }
}

mod get_particle_emitter_config_color_start_variance_b {
    use super::*;

    #[test]
    fn copies_the_fractional_start_color_blue_variance() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_start_variance_b: Some(0.09375),
            color_start_variance_g: Some(0.21875),
            color_start_variance_r: Some(0.34375),
            ..create_particle_emitter_config_options()
        }));
        let blue_variance: f32 = get_particle_emitter_config_color_start_variance_b(&config);
        drop(config);
        assert_eq!(blue_variance, 0.09375);
    }
}

mod get_particle_emitter_config_color_start_variance_g {
    use super::*;

    #[test]
    fn copies_the_fractional_start_color_green_variance() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_start_variance_b: Some(0.09375),
            color_start_variance_g: Some(0.21875),
            color_start_variance_r: Some(0.34375),
            ..create_particle_emitter_config_options()
        }));
        let green_variance: f32 = get_particle_emitter_config_color_start_variance_g(&config);
        drop(config);
        assert_eq!(green_variance, 0.21875);
    }
}

mod get_particle_emitter_config_color_start_variance_r {
    use super::*;

    #[test]
    fn copies_the_fractional_start_color_red_variance() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            color_start_variance_b: Some(0.09375),
            color_start_variance_g: Some(0.21875),
            color_start_variance_r: Some(0.34375),
            ..create_particle_emitter_config_options()
        }));
        let red_variance: f32 = get_particle_emitter_config_color_start_variance_r(&config);
        drop(config);
        assert_eq!(red_variance, 0.34375);
    }
}

mod get_particle_emitter_config_direction_x {
    use super::*;

    #[test]
    fn copies_the_fractional_direction_x() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            direction_x: Some(0.375),
            direction_y: Some(0.625),
            ..create_particle_emitter_config_options()
        }));
        let direction_x: f32 = get_particle_emitter_config_direction_x(&config);
        drop(config);
        assert_eq!(direction_x, 0.375);
    }
}

mod get_particle_emitter_config_direction_y {
    use super::*;

    #[test]
    fn copies_the_fractional_direction_y() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            direction_x: Some(0.375),
            direction_y: Some(0.625),
            ..create_particle_emitter_config_options()
        }));
        let direction_y: f32 = get_particle_emitter_config_direction_y(&config);
        drop(config);
        assert_eq!(direction_y, 0.625);
    }
}

mod get_particle_emitter_config_direction_z {
    use super::*;

    #[test]
    fn copies_the_fractional_direction_z() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            direction_x: Some(0.375),
            direction_y: Some(0.625),
            direction_z: Some(-0.4375),
            ..create_particle_emitter_config_options()
        }));
        let direction_z: f32 = get_particle_emitter_config_direction_z(&config);
        drop(config);
        assert_eq!(direction_z, -0.4375);
    }
}

mod get_particle_emitter_config_duration {
    use super::*;

    #[test]
    fn copies_fractional_duration_before_releasing_the_config() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            duration: Some(3.625),
            ..create_particle_emitter_config_options()
        }));
        let duration: f32 = get_particle_emitter_config_duration(&config);
        drop(config);
        assert_eq!(duration, 3.625);
    }
}

mod get_particle_emitter_config_emitter_cone_angle {
    use super::*;

    #[test]
    fn copies_the_fractional_emitter_cone_angle() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            emitter_cone_angle: Some(0.375),
            emitter_shape: Some(EmitterShape::Cone3D),
            ..create_particle_emitter_config_options()
        }));
        let angle: f32 = get_particle_emitter_config_emitter_cone_angle(&config);
        drop(config);
        assert_eq!(angle, 0.375);
    }
}

mod get_particle_emitter_config_emitter_depth {
    use super::*;

    #[test]
    fn copies_the_fractional_emitter_depth() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            emitter_depth: Some(3.875),
            emitter_shape: Some(EmitterShape::Box),
            ..create_particle_emitter_config_options()
        }));
        let depth: f32 = get_particle_emitter_config_emitter_depth(&config);
        drop(config);
        assert_eq!(depth, 3.875);
    }
}

mod get_particle_emitter_config_emitter_height {
    use super::*;

    #[test]
    fn copies_the_fractional_emitter_height() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            emitter_height: Some(7.375),
            emitter_shape: Some(EmitterShape::Rect),
            emitter_width: Some(12.625),
            ..create_particle_emitter_config_options()
        }));
        let height: f32 = get_particle_emitter_config_emitter_height(&config);
        drop(config);
        assert_eq!(height, 7.375);
    }
}

mod get_particle_emitter_config_emitter_radius {
    use super::*;

    #[test]
    fn copies_the_fractional_emitter_radius() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            emitter_radius: Some(6.375),
            emitter_shape: Some(EmitterShape::Circle),
            ..create_particle_emitter_config_options()
        }));
        let radius: f32 = get_particle_emitter_config_emitter_radius(&config);
        drop(config);
        assert_eq!(radius, 6.375);
    }
}

mod get_particle_emitter_config_emitter_shape {
    use super::*;

    #[test]
    fn copies_the_configured_emitter_shape_discriminant() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            emitter_shape: Some(EmitterShape::Rect),
            ..create_particle_emitter_config_options()
        }));
        let shape: u32 = get_particle_emitter_config_emitter_shape(&config);
        drop(config);
        assert_eq!(shape, 3);
    }
}

mod get_particle_emitter_config_emitter_width {
    use super::*;

    #[test]
    fn copies_the_fractional_emitter_width() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            emitter_height: Some(7.375),
            emitter_shape: Some(EmitterShape::Rect),
            emitter_width: Some(12.625),
            ..create_particle_emitter_config_options()
        }));
        let width: f32 = get_particle_emitter_config_emitter_width(&config);
        drop(config);
        assert_eq!(width, 12.625);
    }
}

mod get_particle_emitter_config_frame_count {
    use super::*;

    #[test]
    fn copies_the_fractional_frame_count() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            frame_count: Some(4.625),
            ..create_particle_emitter_config_options()
        }));
        let frame_count: f32 = get_particle_emitter_config_frame_count(&config);
        drop(config);
        assert_eq!(frame_count, 4.625);
    }
}

mod get_particle_emitter_config_frame_rate {
    use super::*;

    #[test]
    fn copies_the_fractional_frame_rate() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            frame_rate: Some(23.625),
            ..create_particle_emitter_config_options()
        }));
        let frame_rate: f32 = get_particle_emitter_config_frame_rate(&config);
        drop(config);
        assert_eq!(frame_rate, 23.625);
    }
}

mod get_particle_emitter_config_gravity_x {
    use super::*;

    #[test]
    fn copies_the_fractional_gravity_x() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            gravity_x: Some(-9.625),
            gravity_y: Some(3.125),
            ..create_particle_emitter_config_options()
        }));
        let gravity_x: f32 = get_particle_emitter_config_gravity_x(&config);
        drop(config);
        assert_eq!(gravity_x, -9.625);
    }
}

mod get_particle_emitter_config_gravity_y {
    use super::*;

    #[test]
    fn copies_the_fractional_gravity_y() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            gravity_x: Some(-9.625),
            gravity_y: Some(3.125),
            ..create_particle_emitter_config_options()
        }));
        let gravity_y: f32 = get_particle_emitter_config_gravity_y(&config);
        drop(config);
        assert_eq!(gravity_y, 3.125);
    }
}

mod get_particle_emitter_config_gravity_z {
    use super::*;

    #[test]
    fn copies_the_fractional_gravity_z() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            gravity_x: Some(-9.625),
            gravity_y: Some(3.125),
            gravity_z: Some(-1.4375),
            ..create_particle_emitter_config_options()
        }));
        let gravity_z: f32 = get_particle_emitter_config_gravity_z(&config);
        drop(config);
        assert_eq!(gravity_z, -1.4375);
    }
}

mod get_particle_emitter_config_lifetime_max {
    use super::*;

    #[test]
    fn copies_the_fractional_maximum_lifetime() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            lifetime_max: Some(2.625),
            lifetime_min: Some(0.375),
            ..create_particle_emitter_config_options()
        }));
        let lifetime_max: f32 = get_particle_emitter_config_lifetime_max(&config);
        drop(config);
        assert_eq!(lifetime_max, 2.625);
    }
}

mod get_particle_emitter_config_lifetime_min {
    use super::*;

    #[test]
    fn copies_the_fractional_minimum_lifetime() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            lifetime_max: Some(2.625),
            lifetime_min: Some(0.375),
            ..create_particle_emitter_config_options()
        }));
        let lifetime_min: f32 = get_particle_emitter_config_lifetime_min(&config);
        drop(config);
        assert_eq!(lifetime_min, 0.375);
    }
}

mod get_particle_emitter_config_loop {
    use super::*;

    #[test]
    fn copies_default_and_explicit_loop_flags() {
        let default = create_particle_emitter_config(None);
        let once = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            looping: Some(false),
            ..create_particle_emitter_config_options()
        }));
        let default_loop = get_particle_emitter_config_loop(&default);
        let once_loop = get_particle_emitter_config_loop(&once);
        drop(default);
        drop(once);
        assert!(default_loop);
        assert!(!once_loop);
    }
}

mod get_particle_emitter_config_max_particles {
    use super::*;

    #[test]
    fn copies_the_fractional_max_particles_value() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            max_particles: Some(64.625),
            ..create_particle_emitter_config_options()
        }));
        let max_particles: f32 = get_particle_emitter_config_max_particles(&config);
        drop(config);
        assert_eq!(max_particles, 64.625);
    }
}

mod get_particle_emitter_config_region_id_max {
    use super::*;

    #[test]
    fn copies_the_fractional_maximum_region_id() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            region_id_max: Some(9.625),
            region_id_min: Some(4.125),
            ..create_particle_emitter_config_options()
        }));
        let region_id_max: f32 = get_particle_emitter_config_region_id_max(&config);
        drop(config);
        assert_eq!(region_id_max, 9.625);
    }
}

mod get_particle_emitter_config_region_id_min {
    use super::*;

    #[test]
    fn copies_the_fractional_minimum_region_id() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            region_id_max: Some(9.625),
            region_id_min: Some(4.125),
            ..create_particle_emitter_config_options()
        }));
        let region_id_min: f32 = get_particle_emitter_config_region_id_min(&config);
        drop(config);
        assert_eq!(region_id_min, 4.125);
    }
}

mod get_particle_emitter_config_rotation_speed_max {
    use super::*;

    #[test]
    fn copies_the_fractional_maximum_rotation_speed() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            rotation_speed_max: Some(0.875),
            rotation_speed_min: Some(0.125),
            ..create_particle_emitter_config_options()
        }));
        let rotation_speed_max: f32 = get_particle_emitter_config_rotation_speed_max(&config);
        drop(config);
        assert_eq!(rotation_speed_max, 0.875);
    }
}

mod get_particle_emitter_config_rotation_speed_min {
    use super::*;

    #[test]
    fn copies_the_fractional_minimum_rotation_speed() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            rotation_speed_max: Some(0.875),
            rotation_speed_min: Some(0.125),
            ..create_particle_emitter_config_options()
        }));
        let rotation_speed_min: f32 = get_particle_emitter_config_rotation_speed_min(&config);
        drop(config);
        assert_eq!(rotation_speed_min, 0.125);
    }
}

mod get_particle_emitter_config_scale_end {
    use super::*;

    #[test]
    fn copies_the_fractional_end_scale_multiplier() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            scale_end: Some(0.25),
            scale_max: Some(2.5),
            scale_min: Some(0.625),
            ..create_particle_emitter_config_options()
        }));
        let scale_end: f32 = get_particle_emitter_config_scale_end(&config);
        drop(config);
        assert_eq!(scale_end, 0.25);
    }
}

mod get_particle_emitter_config_scale_max {
    use super::*;

    #[test]
    fn copies_the_fractional_maximum_scale() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            scale_max: Some(1.625),
            scale_min: Some(0.375),
            ..create_particle_emitter_config_options()
        }));
        let scale_max: f32 = get_particle_emitter_config_scale_max(&config);
        drop(config);
        assert_eq!(scale_max, 1.625);
    }
}

mod get_particle_emitter_config_scale_min {
    use super::*;

    #[test]
    fn copies_the_fractional_minimum_scale() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            scale_max: Some(1.625),
            scale_min: Some(0.375),
            ..create_particle_emitter_config_options()
        }));
        let scale_min: f32 = get_particle_emitter_config_scale_min(&config);
        drop(config);
        assert_eq!(scale_min, 0.375);
    }
}

mod get_particle_emitter_config_spawn_rate {
    use super::*;

    #[test]
    fn copies_the_fractional_spawn_rate() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            spawn_rate: Some(0.5),
            ..create_particle_emitter_config_options()
        }));
        let spawn_rate: f32 = get_particle_emitter_config_spawn_rate(&config);
        drop(config);
        assert_eq!(spawn_rate, 0.5);
    }
}

mod get_particle_emitter_config_speed_max {
    use super::*;

    #[test]
    fn copies_the_fractional_maximum_speed() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            speed_max: Some(84.625),
            speed_min: Some(12.375),
            ..create_particle_emitter_config_options()
        }));
        let speed_max: f32 = get_particle_emitter_config_speed_max(&config);
        drop(config);
        assert_eq!(speed_max, 84.625);
    }
}

mod get_particle_emitter_config_speed_min {
    use super::*;

    #[test]
    fn copies_the_fractional_minimum_speed() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            speed_max: Some(84.625),
            speed_min: Some(12.375),
            ..create_particle_emitter_config_options()
        }));
        let speed_min: f32 = get_particle_emitter_config_speed_min(&config);
        drop(config);
        assert_eq!(speed_min, 12.375);
    }
}

mod get_particle_emitter_config_spread {
    use super::*;

    #[test]
    fn copies_the_fractional_angular_spread() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            spread: Some(std::f32::consts::FRAC_PI_4),
            ..create_particle_emitter_config_options()
        }));
        let spread: f32 = get_particle_emitter_config_spread(&config);
        drop(config);
        assert_eq!(spread, std::f32::consts::FRAC_PI_4);
    }
}

mod get_particle_emitter_config_velocity_inheritance {
    use super::*;

    #[test]
    fn copies_the_fractional_velocity_inheritance() {
        let config = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            velocity_inheritance: Some(0.6875),
            ..create_particle_emitter_config_options()
        }));
        let velocity_inheritance: f32 = get_particle_emitter_config_velocity_inheritance(&config);
        drop(config);
        assert_eq!(velocity_inheritance, 0.6875);
    }
}

mod get_particle_emitter_config_world_space {
    use super::*;

    #[test]
    fn copies_default_and_explicit_world_space_flags() {
        let default = create_particle_emitter_config(None);
        let world = create_particle_emitter_config(Some(&ParticleEmitterConfigOptions {
            world_space: Some(true),
            ..create_particle_emitter_config_options()
        }));
        let default_world_space = get_particle_emitter_config_world_space(&default);
        let world_space = get_particle_emitter_config_world_space(&world);
        drop(default);
        drop(world);
        assert!(!default_world_space);
        assert!(world_space);
    }
}
